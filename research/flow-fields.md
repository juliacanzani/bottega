# Flow fields: strokes that follow a direction field

Compiled 2027-01-01 from two sources suggested by Gabriel. A neutral
collection of what the sources say; no plan and no recommendations.

## How to read these notes

- `[read]`: seen in the source's own text or code.
- `[read, extracted]`: from a machine-extracted view of the page; wording is
  summarized unless quoted.
- No figures were viewed in either source.

## 1. Hobbs 2020: "Flow Fields"

Tyler Hobbs, essay dated 2020-02-03. https://www.tylerxhobbs.com/words/flow-fields

Read: text in full, through an extracted view. All figures are images and
were not seen. No license or reuse statement was found on the page.
Everything below is `[read, extracted]`.

**The field.** A two-dimensional array of angles covering the canvas.
- Spacing: "I usually use around 0.5% of the image width for my resolution."
  The pseudocode uses 1% of the width. Spacing is kept a whole number.
- The grid is made larger than the frame, "sometimes much larger", so curves
  that leave the image can return. The example runs from −50% to 150% of the
  width and height.

**Curves.** From a starting point: record the point, read the angle of the
grid cell it falls in, step a fixed length in that direction, repeat for a
fixed number of steps.
- Step length: "usually around 0.1% to 0.5% of the image width", small enough
  that no corners show.

**Starting points.** A regular grid "can feel overly stiff". Uniform random is
looser but clumps. Circle packing is "a nice balance". The differences are
slight for long lines of one color and "super obvious" for short lines.

**Length and color.**
- Short curves read as fur or texture; long curves are fluid and give "much
  more visible long lines that lead the eye".
- Short curves keep color regions separate. Long curves carry one color into
  another's area. With much color variation he uses "a short to medium length
  curve"; with near-identical colors long curves "can work just fine".

**Where the angles come from.**
- "About 90% of the time, people use Perlin noise." The noise coordinates are
  the column and row scaled by about 0.005, with the 0-to-1 result mapped to 0
  to 2π.
- "When you use continuous distortion, your curves will not cross each other,
  and they'll be smooth and organic."
- Non-continuous fields: angles rounded to multiples of π/10 give "sculpted,
  rocky forms"; at π/4 "things get crazy". A random angle per row or per cell
  is also shown.
- "Don't just use Perlin noise and call it a day."

**Spacing and other variations.**
- A minimum distance: at each step a curve checks the others and stops if one
  is too close.
- For evenly spaced lines he points to a paper by Jobard (not read; see
  below).
- Re-distorting the grid between rounds of drawing; interpolating between
  neighboring curves to make polygon outlines; objects that bend the field
  around them, which he says approximates flow around an obstacle.

## 2. Esperança: "Flow fields" notebook

Claudio Esperança, Observable notebook, version 546.
https://observablehq.com/@esperanc/flow-fields

Read: the notebook's source code in full, from Observable's public API. The
rendered page was not reached. No license statement is in the source. It
describes itself as "An attempt to reproduce some of the techniques described
in Tyler Hobbs' Flow Fields post". Everything below is `[read]`.

- **Field.** A grid of angles with 20-pixel cells and a default angle of π/4.
  Unlike the essay's nearest-cell lookup, a lookup blends the four surrounding
  cells, taking the shorter way around the circle between angles.
- **Curves.** Traced forward for half the steps and backward for the other
  half from the starting point, with a fixed step (2 pixels in the examples)
  and a step count from 5 to 200 (default 50). No spacing or collision test.
- **Starting points.** Grid, uniform random, or Poisson-disc sampling (the
  `poisson-disk-sampling` package, minimum distance 0.8 and maximum 1.6 times
  the grid spacing for the same count, 15 tries). Default: Poisson.
- **Noise field.** Perlin noise summed over 1 to 6 octaves (default 2), with a
  noise scale (default 1), an offset (default 0) and an angle scale (default
  4); the angle is (offset + noise) × π × 0.7 × angle scale.
- **Color.** "The idea here is to set the color of each flow curve to the
  color picked from a 'seed' image." The seed image in the notebook is a
  gradient through a harmonic palette with randomly placed colored circles
  (default 50, radius 30 to 40 pixels).
- **Drawing.** Plain canvas lines with a width (default 1) and an opacity
  (default 0.8). No brush or paint model.
- Imports: the author's 2D geometry, color-harmony and color-input notebooks,
  and Mike Bostock's Perlin noise notebook.

## Comparison

| | Hobbs essay | Esperança notebook |
|---|---|---|
| Field lookup | Nearest cell | Blend of four cells |
| Tracing | One direction, fixed step | Both directions, fixed step |
| Starting points | Grid, random, circle packing | Grid, random, Poisson disc |
| Spacing between curves | Minimum-distance stop, described | None |
| Angle source | Perlin noise, rounded noise, random | Perlin noise with octaves |
| Color | Discussed by curve length | Sampled from a seed image |

## Not read

- The Jobard paper on evenly spaced streamlines that the essay points to.
- Hobbs's own continuous distortion method, which the essay does not describe.
- Earlier painterly-rendering work that orients strokes by a field derived
  from an image; [agent-loop.md](agent-loop.md) covers stroke planning but
  not this.
