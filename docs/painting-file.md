# The painting file

A painting is an SVG (D9). Attributes in the namespace
`urn:bottega:painting:1`, written here with the prefix `b:`, say how it was
painted. The engine reads those, `viewBox` and the path data. Everything else
is for plain SVG viewers, which show a flat preview. The light is not in the file:
it belongs to the viewing, not the painting (D46).

[one-stroke.svg](../examples/one-stroke.svg) is a complete example.

## Header

On the root `<svg>`, all required but `b:performer`.

| Attribute | Holds |
|---|---|
| `viewBox` | `0 0 width height`, in meters. Path coordinates are therefore meters from the top left corner. |
| `b:engine` | Version of the engine the painting was made with |
| `b:performer` | What performs the marks (D114). Left out for `material`, which performs physical media and is the only one so far. |
| `b:support` | Name of one of the performer's surface configs |
| `b:medium` | Name of one of the performer's medium configs |
| `b:seed` | Whole number from 0 up |
| `b:constraints` | `on` or `off` (D42) |
| `b:cell` | Side of one simulation cell, in meters |

## Marks

An optional `<rect>` comes first: the ground of the flat preview. After it,
each mark is a `<path>` with one unbroken line, in layer order (D27). A dab is
a line of no length: `M 0.03 0.02 h 0`.

| Attribute | Holds |
|---|---|
| `b:tool` | Name of a tool config: a brush, or a pencil such as `hb`. A pencil has no `b:pigments` and a `b:load` of 0. |
| `b:pigments` | Pigment configs and their parts by volume: `ultramarine 1, titanium-white 3`. `linseed-oil` is one of them, and thins the paint: `ultramarine 1, linseed-oil 4`. Left out if the tool was not loaded. |
| `b:load` | Volume of paint on the tool at contact, in cubic meters. `1e-7` is 0.1 ml. `0` if it was not loaded, and is used with what is on it. |
| `b:blends` | Only with constraints off, where nothing dries: `on` if the mark lifts paint from beneath as if it were wet. Without it the mark covers. |
| `b:pressure` | Position along the path and pressure, both 0 to 1: `0 0.5, 0.2 1, 1 0.2`. Straight between stops, flat outside them. |
| `b:tilt` | Optional, with `b:lean`: how far the handle leans from upright, as stops like those of `b:pressure`, in degrees from 0 to 80. Without the two it stands upright. The more it leans, the longer the contact the way it leans, and the narrower across that. Pencils cannot lean yet, and a mark that asks for it is refused (D119). |
| `b:lean` | Which way the handle leans, and not its tip, as stops in degrees on the canvas: 0 to the right, 90 down, as SVG turns. It does not follow the path, as a hand does not. It may go past a full turn, so that `0 350, 1 370` is a short one. |
| `b:angle` | Optional, for flat brushes: the way the edge lies, as stops in degrees on the canvas. 0 is level and 90 upright. Held still, a flat goes thick and thin along a curve. Without it the edge stays across the path (D120). |
| `b:ruled` | Optional: `on` if the hand follows a ruler. Without it a pencil line wanders a little (D116). It changes nothing for a brush. |
| `b:start` | When the mark starts on the paint clock, in seconds (D39) |

`stroke`, `stroke-width` and the other drawing attributes only shape the
preview. They repeat what the tool and pigments already say, so the engine
ignores them. The studio works them out when it appends a mark: the color of a
thick layer of the mixture, and the width of the tool's track at the mark's
mean pressure. The studio's own preview follows the pressure along the mark
instead, so it can show a tapering mark's true edges. The validator does not compare them, because it does not read
configs.

## Marbling

Set `b:medium="marbling"` on a brush score or pass `--medium marbling`
to `render` to try it without changing the file. The override keeps the
sheet dimensions, cell size, seed and marks. Coordinates are on the finished
sheet, with the bath extending past its edges. Marks act in file order even
at the same time. Pencils cannot work the bath.

| Mark | What happens in the bath |
|---|---|
| Loaded dab | A circular spot spreads at the point. The volume released from the brush sets its area. A second dab at the same point makes the first into a ring. |
| Loaded path | Drops fall along the path with seeded spacing and scatter. Then the tip draws through the ink. |
| Empty path | A stylus pulls nearby ink in its direction. A short or turning stroke also displaces ink to the sides. |
| Empty flat brush, edge to edge | A row of fine teeth follows the path. The supplied comb has five teeth per inch. |
| Empty soft blender at least 30 mm wide, edge to edge | A coarse rake follows the path. The supplied pegs are 50.8 mm apart. |

For either full sweep, draw the path of one tooth from one edge to the
opposite edge or beyond. It can wave while advancing along its chord.
Reversing direction within the same path makes it a single stylus.
Pressure controls the pull. Zero pressure throughout leaves the bath
untouched. A numbered brush may still have ink in it. Clean it before
combing. The [example](../examples/nonpareil.svg) labels the three stages.

The [bath config](../configs/media/marbling.toml) sets the paper, inks,
spreading thickness, tool speed, kinematic viscosity and tooth dimensions.
Within a brush, pigment shares mix by optical density. Liquid in the mix
concentrates the color toward the center of each drop. Separate drops keep
distinct edges. The final print catches the grain of the paper.

Marbling runs on the CPU. `preview` shows a print of the draft, `look`
accepts a region and light, and `probe` gives mean color under the standard
light. The bath stays still between passes and ignores `b:blends`. See the
[physical model and limits](../research/paper-marbling.md).

## Brushes that stay dirty

Two optional additions, since engine 0.5.1. Files without them stay valid and look
the same. The studio writes them when constraints are on; the design is in
[PLAN.md](../PLAN.md), under "a kit, a palette and dirty brushes".

A mark may say which brush made it, out of several of one kind:

| Attribute | Holds |
|---|---|
| `b:brush` | Whole number from 1 up. With `b:tool` it names one brush: `b:tool="flat-hog" b:brush="2"`. |

Cleaning is an element of its own, between the marks. Plain SVG viewers skip it.

```xml
<b:clean b:brushes="flat-hog 2, small-round-hog 1" b:start="0"/>
```

| Attribute | Holds |
|---|---|
| `b:brushes` | The brushes cleaned, each as a tool config and a number |
| `b:start` | When the cleaning starts on the paint clock, in seconds |

The engine keeps what is on each numbered brush and works out the tint of every
load. `b:pigments` therefore holds what the painter mixed, not what reached the
canvas, and `b:load` the whole load, old paint included. `stroke` shows the
tinted color at the start of the mark. A mark without `b:brush` is made with a clean brush.

Either every mark has a `b:brush` or none does, and with `b:constraints="off"` none
may. Times may not run backwards across marks and cleanings together.

## What is checked

`bottega validate <file>` refuses a file that is not well-formed, misses an
attribute, has one it does not know, holds a value out of range, uses
`transform`, or lets time run backwards (D40). Whether a named tool or pigment
exists is checked when the painting is performed.

`bottega validate <file> --since <earlier file>` also checks that nothing in
the earlier file changed and marks were only added at the end, as Studio mode
requires (D10). It compares two files because a painting file does not record
its mode (D41).
