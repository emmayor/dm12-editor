# Global: connectivity

Press **GLOBAL**. The four pages are Connectivity, Pedal, Panel and System; press GLOBAL again to
cycle. A message at the bottom says which page comes next.

**DEVICE ID** (1 to 16) identifies the instrument for system exclusive messages when several are
connected.

## MIDI, USB and Wi-Fi

Each of the three ports has its own settings menu. Select its line and press **+/YES**.

| Setting | Options |
|---|---|
| CTRL (MIDI-CTRL, USB-CTRL, WIFI-CTRL) | Off, CC (continuous controllers), NRPN. What the panel **sends**; both kinds are always received |
| PROG-CHANGE | RX (receive), TX (transmit), RX-TX, NONE |
| RX-CHANNEL | ALL or 1 to 16 |
| TX CHANNEL | 1 to 16, or RxCh (the same as receive) |
| Thru switches | On or Off, to pass input on to the other ports |

PROG-CHANGE and SOFT-THRU are not available while **POLY CHAIN** is on.

## Network

Network MIDI uses the RTP protocol. The mode is **Off** (default), **Client** or **Access Point**,
and persists across power cycles.

+++ Client mode: join your network
| Line | Meaning |
|---|---|
| ENABLE | Disconnected, Connecting, Connected or Disconnecting. +/YES connects, -/NO cancels. The connection drops after each power cycle |
| SSID, Password | Those of the network to join |
| IP | The address given by the access point's DHCP server |
+++

+++ Access Point mode: the synth makes the network
| Line | Meaning |
|---|---|
| ENABLE | Disabled, Enabling, Enabled, Disabling, Connecting, Connected or Disconnecting. +/YES enables, -/NO disables, or rejects a connected client |
| SSID, Password | Those the synth uses to create the network |
| IP | The synth's address |
| Channel | The wireless channel used |
+++

Text fields open a keyboard dialog with CANCEL, DELETE, CAPS LOCK and INSERT. They cannot be edited
while ENABLE reads Connected.

## SysEx export (backup)

Use a MIDI utility on the computer, such as SysEx Librarian (macOS) or MIDI-OX (Windows).

| Line | Meaning |
|---|---|
| DESTINATION | MIDI, USB or WiFi |
| DUMP TYPE | What to send: see below |
| DUMP BANK | Bank A to H |
| SOURCE | Which program or pattern |
| SysEx DUMP | +/YES sends it |

+++ Dump types
| Type | Contents |
|---|---|
| Prog | One program |
| Bank | A bank of 128 programs |
| EditProg | The program in the edit buffer |
| Glob | Global settings |
| UserPat | One of the 32 user arpeggiator patterns |
| EditPat | The pattern of the current program, from the edit buffer |
| AllPat | All user patterns |
| All | All banks, programs, patterns and global settings |
| CalData | Calibration data |
| Chord | The chord memory |
| P-Chord A | The poly chords of the current bank. To export another, hold POLY EDIT and change bank |
| Favorites | The list of favorite programs |
+++

1. Connect by USB or MIDI and start the utility.
2. Choose DESTINATION and DUMP TYPE on the synth, and go to **SysEx DUMP** without pressing yet.
3. Arm the utility to receive (Record One, or Receive Manual Dump).
4. Press **+/YES** on the synth, then save the captured data.
