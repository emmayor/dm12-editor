# Settings, data and troubleshooting

## Settings page

The top part changes this app only. The rest are the synth's global settings, read from the synth:
MIDI, USB and Wi-Fi channels and thru switches, keyboard behaviour, pedals, poly chain and VCA mode.
Only settings whose meaning was checked on hardware are shown.

## Updates

The app looks for a newer release on GitHub each time it starts; untick **Check when the app starts**
to stop that, and use **Check now** whenever you like. Only the public list of releases is requested.

When there is a newer version, a button for it appears at the top of the window. An installed Windows
copy offers **Download and install**: the download is checked against the hash GitHub lists, then the
app closes, updates and opens again. Otherwise **Release page** takes you to the download.

## Where your data is

| System | Folder |
|---|---|
| Windows | %APPDATA%\DM12 Editor |
| macOS | ~/Library/Application Support/DM12 Editor |
| Linux | ~/.local/share/DM12 Editor |

**dm12-editor.json** holds the preset copy, local banks and favorites. **dm12-prefs.json** holds the
app's settings. Updating or uninstalling leaves them alone; copy the folder to back up or move.

## If something is wrong

| Symptom | Try |
|---|---|
| Not connecting | Check the USB cable, then close other programs using the synth |
| Preset does not change on the synth | Set program change to RX or RX-TX |
| Knobs turned on the synth do not show | Set USB control to NRPN |
| Presets are out of date | Press Rescan |
| Reading stops partway | Press Rescan; avoid playing or saving on the synth meanwhile |
| A controller does not open | Close the program that is using it |
| No sound in Monitor | Check the input and channels, and the output device |
