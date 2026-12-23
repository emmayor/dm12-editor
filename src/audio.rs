//! Plays an audio input through an output, so the synth can be heard through this computer.

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{Device, DeviceId, FromSample, Host, HostId, SampleFormat, SizedSample, Stream, StreamConfig};
use ringbuf::traits::{Consumer, Producer, Split};
use ringbuf::HeapRb;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

pub struct DeviceEntry {
    pub id: String,
    pub name: String,
    pub channels: u16,
}

#[derive(Default)]
pub struct Devices {
    pub inputs: Vec<DeviceEntry>,
    pub outputs: Vec<DeviceEntry>,
}

/// Whether a saved device id belongs to an ASIO driver.
pub fn is_asio(id: &str) -> bool {
    id.parse::<DeviceId>().is_ok_and(|id| asio_host(id.host()))
}

#[cfg(windows)]
fn asio_host(host: HostId) -> bool {
    host == HostId::Asio
}

#[cfg(not(windows))]
fn asio_host(_: HostId) -> bool {
    false
}

fn entry(device: &Device, input: bool) -> Option<DeviceEntry> {
    let config = if input { device.default_input_config() } else { device.default_output_config() };
    let config = config.ok().filter(|c| c.channels() > 0)?;
    let id = device.id().ok()?;
    let mut name = device.description().ok()?.name().to_string();
    if asio_host(id.host()) {
        name.push_str(" (ASIO)");
    }
    Some(DeviceEntry { id: id.to_string(), name, channels: config.channels() })
}

fn add_devices(host: &Host, found: &mut Devices) {
    // One pass: listing an ASIO driver means loading it.
    let Ok(devices) = host.devices() else { return };
    for device in devices {
        found.inputs.extend(entry(&device, true));
        found.outputs.extend(entry(&device, false));
    }
}

/// The system's devices, then on Windows the ASIO drivers whose hardware answers. While an ASIO stream is running,
/// only its own driver can be listed, so stop it first.
pub fn devices() -> Devices {
    let mut found = Devices::default();
    add_devices(&cpal::default_host(), &mut found);
    #[cfg(windows)]
    if let Ok(host) = cpal::host_from_id(HostId::Asio) {
        add_devices(&host, &mut found);
    }
    found
}

fn find(id: &str) -> Option<Device> {
    let id: DeviceId = id.parse().ok()?;
    cpal::host_from_id(id.host()).ok()?.device_by_id(&id)
}
/// Values the audio callbacks share with the UI.
#[derive(Default)]
pub struct Shared {
    volume: AtomicU32,
    peak: [AtomicU32; 2],
    /// Frames in the input's latest block.
    block: AtomicUsize,
    failure: Mutex<Option<String>>,
}

impl Shared {
    pub fn set_volume(&self, volume: f32) {
        self.volume.store(volume.to_bits(), Ordering::Relaxed);
    }

    /// Loudest input sample of each side since the last call, before the volume control.
    pub fn take_peaks(&self) -> [f32; 2] {
        [0, 1].map(|side| f32::from_bits(self.peak[side].swap(0, Ordering::Relaxed)))
    }

    pub fn failure(&self) -> Option<String> {
        self.failure.lock().ok()?.clone()
    }

    fn fail(&self, error: cpal::Error) {
        use cpal::ErrorKind::{DeviceChanged, RealtimeDenied, Xrun};
        if matches!(error.kind(), DeviceChanged | Xrun | RealtimeDenied) {
            return;
        }
        if let Ok(mut failure) = self.failure.lock() {
            *failure = Some(error.to_string());
        }
    }
}

/// Dropping this stops the audio.
pub struct Monitor {
    _input: Stream,
    _output: Stream,
    pub shared: Arc<Shared>,
    pub description: String,
}

/// Matches the output's pace to the input's: converts the sample rate and nudges the speed to
/// keep about `target` frames queued, since two devices never run at exactly the same rate.
struct Resampler {
    ratio: f64,
    target: usize,
    position: f64,
    from: [f32; 2],
    to: [f32; 2],
    playing: bool,
}

impl Resampler {
    fn new(input_rate: u32, output_rate: u32, target: usize) -> Self {
        let ratio = input_rate as f64 / output_rate as f64;
        Self { ratio, target, position: 1.0, from: [0.0; 2], to: [0.0; 2], playing: false }
    }

    /// Fills `out` with stereo frames taken from the queue.
    fn fill(&mut self, queue: &mut impl Consumer<Item = [f32; 2]>, out: &mut [[f32; 2]]) {
        // Far behind (the output stalled): drop the backlog rather than lag forever.
        if queue.occupied_len() > self.target * 4 {
            queue.skip(queue.occupied_len() - self.target);
        }
        if !self.playing && queue.occupied_len() < self.target {
            out.fill([0.0; 2]);
            return;
        }
        self.playing = true;
        let error = (queue.occupied_len() as f64 - self.target as f64) / self.target.max(1) as f64;
        let step = self.ratio * (1.0 + 0.004 * error.clamp(-1.0, 1.0));
        for frame in out {
            while self.position >= 1.0 {
                let Some(next) = queue.try_pop() else {
                    // Ran dry: wait until the queue has refilled.
                    self.playing = false;
                    *frame = [0.0; 2];
                    return;
                };
                self.from = self.to;
                self.to = next;
                self.position -= 1.0;
            }
            let t = self.position as f32;
            *frame = [0, 1].map(|c| self.from[c] + (self.to[c] - self.from[c]) * t);
            self.position += step;
        }
    }
}

fn input_stream<T>(
    device: &Device,
    config: StreamConfig,
    (left, right): (usize, usize),
    mut queue: impl Producer<Item = [f32; 2]> + Send + 'static,
    shared: Arc<Shared>,
) -> Result<Stream, cpal::Error>
where
    T: SizedSample,
    f32: FromSample<T>,
{
    let channels = config.channels as usize;
    let (left, right) = (left.min(channels - 1), right.min(channels - 1));
    let errors = shared.clone();
    device.build_input_stream(
        config,
        move |data: &[T], _| {
            shared.block.store(data.len() / channels, Ordering::Relaxed);
            let mut peak = [0.0f32; 2];
            for frame in data.chunks_exact(channels) {
                let pair = [frame[left], frame[right]].map(|s| <f32 as FromSample<T>>::from_sample_(s));
                peak = [peak[0].max(pair[0].abs()), peak[1].max(pair[1].abs())];
                // A full queue means the output stalled; it catches up by itself.
                let _ = queue.try_push(pair);
            }
            // Positive floats order the same way as their bit patterns.
            for (held, peak) in shared.peak.iter().zip(peak) {
                held.fetch_max(peak.to_bits(), Ordering::Relaxed);
            }
        },
        move |e| errors.fail(e),
        None,
    )
}

fn output_stream<T>(
    device: &Device,
    config: StreamConfig,
    mut resampler: Resampler,
    // Input and output run off one driver's clock, so little needs to be queued.
    duplex: bool,
    mut queue: impl Consumer<Item = [f32; 2]> + Send + 'static,
    shared: Arc<Shared>,
) -> Result<Stream, cpal::Error>
where
    T: SizedSample + FromSample<f32>,
{
    let channels = config.channels as usize;
    let errors = shared.clone();
    let mut frames = Vec::new();
    device.build_output_stream(
        config,
        move |data: &mut [T], _| {
            frames.resize(data.len() / channels, [0.0; 2]);
            if duplex {
                resampler.target = shared.block.load(Ordering::Relaxed) + 32;
            }
            resampler.fill(&mut queue, &mut frames);
            let volume = f32::from_bits(shared.volume.load(Ordering::Relaxed));
            for (out, [l, r]) in data.chunks_exact_mut(channels).zip(&frames) {
                for (i, sample) in out.iter_mut().enumerate() {
                    let value = match (channels, i) {
                        (1, _) => (l + r) * 0.5,
                        (_, 0) => *l,
                        (_, 1) => *r,
                        _ => 0.0,
                    };
                    *sample = T::from_sample_((value * volume).clamp(-1.0, 1.0));
                }
            }
        },
        move |e| errors.fail(e),
        None,
    )
}

macro_rules! for_format {
    ($format:expr, $function:ident, $($arg:expr),*) => {
        match $format {
            SampleFormat::F32 => $function::<f32>($($arg),*),
            SampleFormat::I16 => $function::<i16>($($arg),*),
            SampleFormat::I24 => $function::<cpal::I24>($($arg),*),
            SampleFormat::I32 => $function::<i32>($($arg),*),
            SampleFormat::U16 => $function::<u16>($($arg),*),
            other => return Err(format!("Unsupported audio format {other}")),
        }
    };
}

/// `output` of `None` means the system's default device. `channels` picks which input channels
/// become left and right.
pub fn start(input: &str, output: Option<&str>, channels: (u16, u16), volume: f32) -> Result<Monitor, String> {
    let input_id = input;
    let input = find(input_id).ok_or("The audio input is not connected.")?;
    // Using one ASIO driver both ways needs the two streams to share a device.
    let duplex = is_asio(input_id) && output == Some(input_id);
    let output = match output {
        Some(_) if duplex => input.clone(),
        Some(id) if is_asio(input_id) && is_asio(id) => {
            return Err("Only one ASIO driver can run at a time.".into());
        }
        Some(id) => find(id).ok_or("The audio output is not connected.")?,
        None => cpal::default_host().default_output_device().ok_or("There is no audio output.")?,
    };
    let text = |e: cpal::Error| e.to_string();
    let in_config = input.default_input_config().map_err(text)?;
    let out_config = output.default_output_config().map_err(text)?;
    let (in_rate, out_rate) = (in_config.sample_rate(), out_config.sample_rate());

    // About 20 ms of slack between the two devices.
    let target = in_rate as usize / 50;
    let (producer, consumer) = HeapRb::<[f32; 2]>::new(in_rate as usize / 2).split();
    let shared = Arc::new(Shared::default());
    shared.set_volume(volume);

    let channels = (channels.0 as usize, channels.1 as usize);
    let in_stream = for_format!(
        in_config.sample_format(),
        input_stream,
        &input,
        in_config.clone().into(),
        channels,
        producer,
        shared.clone()
    )
    .map_err(text)?;
    let out_stream = for_format!(
        out_config.sample_format(),
        output_stream,
        &output,
        out_config.clone().into(),
        Resampler::new(in_rate, out_rate, target),
        duplex,
        consumer,
        shared.clone()
    )
    .map_err(text)?;
    in_stream.play().map_err(text)?;
    out_stream.play().map_err(text)?;
    Ok(Monitor {
        _input: in_stream,
        _output: out_stream,
        shared,
        description: format!("{:.1} kHz in, {:.1} kHz out", in_rate as f32 / 1000.0, out_rate as f32 / 1000.0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(input_rate: u32, output_rate: u32) -> Vec<f32> {
        let (mut producer, mut consumer) = HeapRb::<[f32; 2]>::new(48_000).split();
        let mut resampler = Resampler::new(input_rate, output_rate, 960);
        let (mut n, mut out) = (0u32, Vec::new());
        for _ in 0..200 {
            // 10 ms of a ramp in, 10 ms out.
            for _ in 0..input_rate / 100 {
                let v = n as f32 * 1e-6;
                assert!(producer.try_push([v, v]).is_ok(), "queue overflowed");
                n += 1;
            }
            let mut block = vec![[0.0; 2]; output_rate as usize / 100];
            resampler.fill(&mut consumer, &mut block);
            out.extend(block.iter().map(|f| f[0]));
        }
        out
    }

    #[test]
    fn keeps_the_signal_continuous_across_sample_rates() {
        for (input, output) in [(48_000, 48_000), (44_100, 48_000), (96_000, 44_100)] {
            let out = run(input, output);
            let started = out.iter().position(|&v| v > 0.0).unwrap();
            assert!(out[started..].windows(2).all(|w| w[1] >= w[0]), "{input} to {output}");
        }
    }
}
