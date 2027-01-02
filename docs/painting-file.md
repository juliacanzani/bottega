# The painting file

A painting is an SVG (D9). Attributes in the namespace
`urn:bottega:painting:1`, written here with the prefix `b:`, say how it was
painted. The engine reads those, `viewBox` and the path data. Everything else
is for plain SVG viewers, which show a flat preview. The light is not in the file:
it belongs to the viewing, not the painting (D46).

[one-stroke.svg](../examples/one-stroke.svg) is a complete example.

## Header

On the root `<svg>`, all required.

| Attribute | Holds |
|---|---|
| `viewBox` | `0 0 width height`, in meters. Path coordinates are therefore meters from the top left corner. |
| `b:engine` | Version of the engine the painting was made with |
| `b:support` | Name of a surface config |
| `b:medium` | Name of a medium config |
| `b:seed` | Whole number from 0 up |
| `b:constraints` | `on` or `off` (D42) |
| `b:cell` | Side of one simulation cell, in meters |

## Marks

An optional `<rect>` comes first: the ground of the flat preview. After it,
each mark is a `<path>` with one unbroken line, in layer order (D27). A dab is
a line of no length: `M 0.03 0.02 h 0`.

| Attribute | Holds |
|---|---|
| `b:tool` | Name of a tool config |
| `b:pigments` | Pigment configs and their parts by volume: `ultramarine 1, titanium-white 3`. `linseed-oil` is one of them, and thins the paint: `ultramarine 1, linseed-oil 4`. Left out if the tool was not loaded. |
| `b:load` | Volume of paint on the tool at contact, in cubic meters. `1e-7` is 0.1 ml. `0` if it was not loaded, and is used with what is on it. |
| `b:blends` | Only with constraints off, where nothing dries: `on` if the mark lifts paint from beneath as if it were wet. Without it the mark covers. |
| `b:pressure` | Position along the path and pressure, both 0 to 1: `0 0.5, 0.2 1, 1 0.2`. Straight between stops, flat outside them. |
| `b:start` | When the mark starts on the paint clock, in seconds (D39) |

`stroke`, `stroke-width` and the other drawing attributes only shape the
preview. They repeat what the tool and pigments already say, so the engine
ignores them. The studio works them out when it appends a mark: the color of a
thick layer of the mixture, and the width of the tool's track at the mark's
mean pressure. The studio's own preview follows the pressure along the mark
instead, so it can show a tapering mark's true edges. The validator does not compare them, because it does not read
configs.

## Plasma

Set `b:medium="plasma"` to make this the default performance of a score, or
use `bottega render file.svg --medium plasma` for just one viewing.
The same file can be performed with `--medium oil`. The
[example](../examples/crosscurrents.svg) needs no extra SVG attributes.

| Score | What Plasma does with it |
|---|---|
| Path and tool | The tangent drives a current. The tool width sets its reach. A dab makes a vortex. A clean empty brush redirects nearby particles without emitting any. |
| Pressure | A firmer touch widens the current and drives brighter particles farther. Zero lifts the brush. |
| Pigments | Each particle gets one pigment's emission color, chosen in proportion to the parts. Light adds where their trails cross. Linseed oil emits no light and dilutes the other colors. A pigment absent from the emission table uses its masstone. |
| Load and brush number | A larger charge produces more light. A numbered brush can keep some charge between marks. Cleaning it removes that charge. |
| Start | Each minute on the paint clock delays a mark's stream by a quarter cycle. The delay repeats every four minutes. |
| Seed | Chooses the eddies and the individual particles. The same score and phase repeat the same frame. |
| Support and cell | The support must exist. The score's physical dimensions and cell size set the pixel grid. Plasma supplies its own background. |

All strokes act on one field, so even a late stroke can change the flight of
an earlier particle. Oil's drying, covering, `b:blends` and gallery lights play
no part. The studio's Plasma preview traces the whole draft at phase zero.
`look` accepts a `phase` from 0 to 1. It never advances the paint clock.

The renderer traces up to 140,000 particles once per score, then samples the
trails at any phase. `--frames N` writes N evenly spaced frames as a looping
PNG. One cycle takes four seconds of playback. Phase 1 is phase 0 again, so
the last frame stops one interval short of it. A smaller `--longest` keeps
animated files manageable.

## Diffraction

Set `b:medium="diffraction"` or use `bottega render file.svg --medium diffraction`.
The [Transit score](../examples/transit.svg) needs only three ordinary marks.
Each loaded stroke opens two narrow slits along its edges. The light from
every slit spreads over the same screen. Where two waves arrive in step,
the screen gets brighter. Where they arrive half a turn apart, they can
leave a dark gap.

| Score | What Diffraction does with it |
|---|---|
| Path and tool | The two edges follow the width of the brush in contact. A single point opens one pinhole. |
| Pressure | Higher pressure increases brightness and separates the slits. Zero lifts the brush. A clean empty brush delays the waves from earlier marks by up to half a turn where it touches them. |
| Pigments | Their proportions set the energy in three bands of light. Each has a slightly different wavelength. Linseed oil emits nothing. A pigment absent from the emission table uses its masstone. |
| Load and brush number | More charge gives more light, up to four full brush loads. A numbered brush retains some charge until cleaned. |
| Start | Each minute on the paint clock delays the mark by a quarter turn, repeating after four minutes. |
| Seed | Sets the direction and phase of the incoming light. |
| Support and cell | The support must exist. Dimensions and cell size set the output grid. The medium supplies the background. |

Try making the same dab twice with the same charge. At the same time the
two dabs reinforce each other. Wait two minutes between them and they
cancel. Changing `--phase` moves the crests of the whole field, so that
cancellation holds for the entire four-second loop. In the studio, `preview`
shows the full draft at phase zero and `look` accepts any phase from 0 to 1.
As in Plasma, `--frames N` samples a complete loop without duplicating the
first frame. Oil blending, drying and gallery lights have no effect.

The [medium config](../configs/media/diffraction.toml) sets wavelengths,
screen distance and the reach of a wave in meters. These are artistic
scales. The engine adds complex amplitudes before measuring intensity.
It uses a padded two-dimensional convolution so waves from just outside
the view can enter without reappearing at the opposite edge. Each score
needs one such calculation per band. A frame then emphasizes the passing
crests against a little steady light. Exposure stays fixed through the loop.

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
