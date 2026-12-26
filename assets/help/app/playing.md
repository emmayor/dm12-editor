# Keyboard, controllers and audio

## On-screen keyboard

The strip at the bottom plays the synth with the mouse and has pitch and mod wheels. A wide window
shows every note; in a narrow one the arrows move by an octave. The keyboard icon at the right of
the status bar hides it or brings it back.

| Color | Meaning |
|---|---|
| Orange | Your own playing: mouse and controllers |
| Blue | Notes the synth sends |
| Green | Notes of the chord memory |

The 12 lights at the top right show which voices are sounding.

## Other controllers

On **Play**, tick any number of MIDI controllers. What they send is moved to the channel the synth
listens on, so their own channel does not matter. **Input channel** narrows this to one channel.
System messages such as SysEx and clock are not passed on.

![controllers] Controllers reach the synth through the app, so keep it open while playing.

## Hearing the synth on the computer

- Choose the input the synth is plugged into, an output and two input channels, then tick
  **Monitor**. A stereo meter shows the level.
- On Windows, devices marked **(ASIO)** use the maker's driver: more channels and less delay. Use
  the same driver for input and output. Only one ASIO driver runs at a time.
- If only one channel is offered, set the recording device to 2 channels in Windows sound
  settings, or use ASIO.

The synth's USB port carries MIDI only: for audio, connect its outputs to an audio interface.
