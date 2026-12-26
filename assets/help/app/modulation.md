# Modulation in the app

The synth has **8 routings** (buses). Each takes a source, a destination and a depth. The app gives
you three ways to edit them; they all show the same eight.

![matrix] A routing: the source moves the destination, by as much as the depth says.

## Patch board

- Drag sources and destinations out of the toolboxes on either side.
- Drag from one block's dot to another to wire them.
- Drag the knob on a wire to set its depth. Thick wires are deeper; dashed ones are negative.
- The crosses remove a wire or a block. **Tidy up** arranges everything again.
- The number above a knob is the routing's number (1 to 8): it is what the **Mod N Depth**
  destinations act on.

## Table

Under the board the eight routings are listed as rows of source, destination and depth.

## Right-click

Right-click any control the synth can modulate to route a source to it, set the depth or remove the
routing. A modulated control is outlined in the routing's color, with bars or arcs showing how far
it can move.

> **Example: aftertouch opens the filter**
> 1. On the Synth page, right-click the VCF frequency fader.
> 2. Choose the source **Pressure**.
> 3. Set a positive depth. Press harder on a key and the sound brightens.

> **Note:** the drawn range assumes full depth covers the whole control. That has not been measured
> on the synth.

Block positions on the board are not saved, because the synth has nowhere to keep them.
