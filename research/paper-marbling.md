# Paper marbling

A useful test for Bottega is whether the same pool of ink can become a stone
pattern, long bands and then scallops, just by changing which tools have
passed through it. The [Nonpareil score](../examples/nonpareil.svg) makes
the three stages reproducible. The [bath settings](../configs/media/marbling.toml)
and [transport code](../crates/engine/src/marbling/flow.rs) are separate
from the score.

## From the tray to the sheet

[Sun, Bush, Spagnolie and Rycroft, *Hydrodynamics of marbling art* (2024)](https://people.math.wisc.edu/~spagnolie/Papers/sbsr24.pdf)
show the sequence in figures 2 and 3. In their experiment, diluted acrylic
paint floats on water thickened with carrageenan. The marbler manipulates
the floating layer and lays alum-treated paper on it to take a print.
There are two different physical questions.

* **How far does a drop spread?** The air, paint and bath meet at three
  interfaces. Wetting agents change their tensions. Differences in surface
  tension can drive flow along the surface. [Pamela Smith's workshop notes
  for the Guild of Book Workers](https://guildofbookworkers.org/sites/default/files/standards/2012_PamelaSmith.pdf)
  describe how marblers balance the colors and change their spread.
* **What happens once the paint is afloat?** In a thick bath, motion near
  a slowly moving tip can be dominated by viscosity. The paint can stretch
  into fine threads well before diffusion blurs the boundaries. In a thinner
  bath a wake can develop. The [experimental film](https://doi.org/10.1103/APS.DFD.2023.GFM.V0002)
  shows the difference.

The renderer treats the print as a window into a larger bath, in the
low-inertia regime. It estimates the final footprint of each drop and
computes the motion of the floating film. It does not solve for changing
surface tensions, sinking, the transient spreading front, recirculation
at the tray walls, wake formation or motion of the sheet during transfer.

## A bookbinder's sequence

[Roberts and Etherington's nonpareil entry](https://cool.culturalheritage.org/don/dt/dt2336.html)
describes a red ground, several contrasting colors, a coarse rake and
a fine comb crossing the earlier pass. [The standard comb instructions](https://marbleart.us/StandardCombInfo.htm)
explain why the preparatory back-and-forth strokes matter. They stretch
isolated patches into bands that the next pass can turn into rows of
scallops. [MarbleArt's tool specifications](https://marbleart.us/MarblingSupplies.htm)
give five teeth per inch for the standard comb and two inches between rake
pegs. These give pitches of 5.08 and 50.8 mm.

In the example, render the first 141 marks for the red ground and twenty
groups of seven drops. Four alternating rake passes make the bands.
Mark 146 draws the fine comb across them. The arrangement, color recipes,
slight drift of the hand and pressures are new choices for this score.
The brush names select the tools as described in the
[painting file guide](../docs/painting-file.md#marbling).

The small pale spots in the separate speckled study are individual dabs.
Historical [Stormont marbling](https://cool.culturalheritage.org/don/dt/dt3351.html)
gets its broken color from the behavior of a dispersant. The study uses
the visible structure as a reference. It does not model the chemistry.

## Transport

[Lu, Jaffer, Jin, Zhao and Mao, *Mathematical Marbling* (2012)](https://doi.org/10.1109/MCG.2011.51)
describe composing maps of the surface. Bottega follows each final sample
backward through the operations, newest first. It stops when it reaches
the drop that supplied the ink. This avoids repeatedly interpolating an
image as a line gets thinner. Only the final print averages coverage over
a pixel. Strands finer than the sampling grid may still disappear.

**Drops.** The shared brush model supplies the volume `V` actually released.
A dab places it at one point. A moving loaded mark groups the release into
seeded taps, then pulls a tip through them. The last convention lets a
single existing stroke describe both gestures. Assuming an effective wet
thickness `h`, the disk has area `V/h` and squared radius `R² = V/(πh)`.
[Jaffer's drop construction](https://people.csail.mit.edu/jaffer/Marbling/Dropping-Paint)
moves an old radius `r` out to `sqrt(r² + R²)`. The difference of squared
radii of any two old circles stays constant. In reverse, points inside
the disk receive its ink and points outside move to `sqrt(r² − R²)`.

**Rakes and combs.** A tooth moving along a straight line pulls in the
direction of travel by `S exp(−|d|/L)`, where `d` is perpendicular distance.
The idealized reach `L = D² U / ν` follows
[Jaffer's *Oseen Flow in Paint Marbling*, section 3](https://arxiv.org/pdf/1702.02106).
Here `U` is speed, `ν` is kinematic viscosity and `D` is an effective
hydrodynamic size. In the score, `S` is the length of the chord times the
mean pressure. At spacing `P` the pulls of a periodic row sum to

```text
S [exp(−d/L) + exp(−(P−d)/L)] / [1 − exp(−P/L)]     for 0 ≤ d < P
```

Bottega integrates this expression over the wetted width of one tooth
and divides by that width. This rounds the tip of the scallop. For a
[waving comb](https://people.csail.mit.edu/jaffer/Marbling/Wavy-Lines),
subtract the path's transverse offset, apply the straight pull, then add
the offset at the new position. Each of the three shears preserves area.
This approximation requires a path that progresses along its chord.

**A single tip.** For a short or curling path the return flow matters.
Bottega rotates equation 6 of [Jaffer's paper](https://arxiv.org/pdf/1702.02106#page=4)
into the direction of each tool step `v`. For displacement `q` from the tip
and `t = |q|/L`, the induced motion per step is

```text
exp(−t) [(1 − t)v + t q (q · v)/|q|²]
```

The limit at the center is `v`. The engine integrates backward with
fourth-order Runge–Kutta, normally stepping 0.6 reaches at a time. A
half-cell lower bound limits work for a very narrow tip. The exponential
tail is cut off beyond 11 reaches plus the step length. The velocity field
is divergence-free. Its numerical integration has a small area error.

**Color and transfer.** Separate drops retain their identity. Pigments
mixed on the brush combine by optical density. Section 6 of
[Jaffer's *Pigment Transport in Paint Marbling*](https://people.csail.mit.edu/jaffer/Marbling/transfer.pdf#page=7)
describes a pigment profile that thins toward the edge. With squared
fractional radius `u`, the normalized density is
`k exp(−ku) / (1 − exp(−k))`. Its mean across the disk is one. Here
`k = 0.2 + 8 × liquid fraction` is an artistic fit. The finished sheet
adds grain, uneven pickup and a response to the chosen light. These stay
fixed to the paper while the pigment profile travels with the ink.

## Evidence and calibration

The pitches come from tool specifications. The other defaults are
estimates. None of the supplied book photographs has a measured recipe,
tool speed or before-and-after drop positions.

| Quantity | Default | What to measure |
|---|---|---|
| Effective film thickness | 22 µm | Dispense known volumes on the same size, photograph after spreading, fit area against volume and invert the slope. Repeat per color and in different orders. |
| Bath and speed | 400 mm²/s and 35 mm/s | Measure viscosity at working temperature and time a pass over a known distance. |
| Effective sizes | 4 mm for comb, 11 mm for rake | Track small spots at known distances from a single straight pass. Fit the slope of log displacement against distance to get `−1/L`. Then infer `D = sqrt(Lν/U)`. |
| Wetted contact | 0.70 mm for comb, 4.76 mm for rake | Measure the contact width at the liquid surface. It is distinct from the effective size in the reach law. |
| Ink and pickup | Palette and grain chosen by eye | Photograph an isolated drop before transfer and scan the print with a scale and neutral patch. Compare radial density and loss at the edges. |

The defaults imply reaches of 1.40 and 10.59 mm and nominal Reynolds
numbers `UD/ν` of 0.35 and 0.96. The peg is near the upper end of the
intended regime. For a useful controlled comparison, render the same
Nonpareil file with `viscosity` set to 0.0004, 0.0006 and 0.0008 in copies
of the config directory. The space between teeth stays fixed and the
distance the ink moves between them falls.

Run `cargo test -p bottega-engine --lib marbling -- --nocapture` to check
[the numerical tests](../crates/engine/src/marbling/tests.rs). These cover
brush volume, ring area, pigment mass, tool pitch, reversal and the local
area change under a finite stroke. For physical validation, reserve a
different pass and a different drop sequence from the data used in fitting.
Compare boundary positions in millimeters, scallop spacing and spot areas
on those held-out prints. That comparison still needs a measured bath.
