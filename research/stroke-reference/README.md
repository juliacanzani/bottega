# What to change first in Bottega’s oil strokes

**Use the existing flat brush for broad marks, make short-stroke release continuous, then vary the reach and load of groups of bristles.** For passages that cross wet paint, the largest missing capability is picking up color and carrying it forward. That work needs access to the mobile pigment in the top layer. I would start it alongside the contact work and leave general fluid flow for later.

The [comparison notes](readings.csv) describe 17 single passes from four oil demonstrations. The [source list](sources.csv) and [crop times](events.csv) identify the observations. The [measurement table](summary.csv) and [protocol](METHODS.md) let you check the numbers without needing the photographs.

I compared the original round brush (0.4.0), the flat and hairline tools (0.4.1), and the clumped grooves and numbered brushes in 0.5.1 at `9472715`. The 2,472 paired captures include isolated experiments with release, contact and pigment transfer. The videos do not establish brush load, pressure or a physical length scale.

| Priority | Change | Evidence and decision |
|---|---|---|
| First, small | Use the flat and hairline tools available since 0.4.1. Repair release at very short distances. | The flat gets the press proportions close. The tested round and flat brushes lose most of a dab’s paint as soon as its path has any length. |
| First visual experiment | Allow neighboring bristle groups to have different reach, contact and remaining paint. | A small isolated change moved edge variation into the range of two filmed presses. It still leaves a regular comb. |
| Highest priority for layered work | Retain mobile pigment and exchange it locally with the brush. | All three engines give identical downstream pixels after swapping the underlying color. An isolated transfer test produces a visible trail while balancing volume. |
| Next | Give the brush independent tilt and direction, plus a bent state that relaxes on lift. Evaluate pressure and exit shape together. | A full-width flat barely narrows at low pressure. The thin highlight and a tapered brush drag exercise different problems. |
| Later | Tune leveling, wet gloss and substrate response with controlled lighting and time. | A lighting change alone moved one apparent edge statistic by more than a factor of ten. These videos do not establish film height, gloss or drying rate. |

## Try one change

Run these commands at the root of a clone with the main branch history. The first needs Git and Python 3.12 or newer. The second also needs the repository’s Rust toolchain and a working rendering device.

```sh
python research/stroke-reference/run_probes.py --check
python research/stroke-reference/run_probes.py --demo budget051
```

The first command checks every patch variant against its pinned revision. The second builds two temporary copies and prints the paint deposited by a stationary dab, a 0.15 mm nudge and a 3 mm drag. Look for the nudge to go from about 0.18 to 3.57 µL as the dab stays near 3.56 µL. Compare the PNGs under `out/demo-budget051/renders/`. Neither command changes the engine in your checkout.

Replace `budget051` with one of the other demos below. Each experiment starts from its own baseline. The patches are independent diagnostic trials. Several need the example probe to activate the change, and the 0.4.0 release trial needs a different contact length expression. The [launcher](run_probes.py) handles both details.

| Demo | Base | Patch | What to compare |
|---|---|---|---|
| `budget051` | 0.5.1 | [Release](release-051.patch) | Volume at and just above zero travel |
| `tip051-36` | 0.5.1 | [Tuft reach](tip-reach.patch) | Irregular flat ends and an unchanged round control |
| `skim02` | 0.5.1 | [Skimming](skim.patch) | A highlight on raised and nearly level paint, also under diffuse light |
| `wet25` | 0.4.1 | [Pickup](wet-transfer.patch) | Color past the end of a blue or earth stripe |
| `gaps55` | 0.4.1 | [Groove cutoff](gaps.patch) | A long split pull and a short pull that should stay solid |

The demos use original SVG scores and require no footage. Paths to figures below refer to the optional local gallery under `out/stroke-reference/`. The photographs and rendered files stay outside Git. For image-only review, open `index.html` or inspect `cards/22-06.png` before revealing `comparisons/22-06.png`.

## First make the endpoints predictable

See `evidence/release.png` for the release trials. At full pressure, with 180 µL in a 12 mm brush, the median volume added across six runs was

| Travel | Round, 0.4.0 | Flat, 0.4.1 and 0.5.1 |
|---|---:|---:|
| Stationary | 13.839 µL | 3.564 µL |
| 0.001 mm | 0.0012 µL | 0.0012 µL |
| 0.15 mm | 0.180 µL | 0.180 µL |
| 3 mm | 3.564 µL | 3.564 µL |

The [placement loop](../../crates/engine/src/perform.rs#L196) substitutes one contact length only when the path has exactly zero length. In 0.5.1 the same iterator also supplies `left_on_tool`. A one-cell motion on the standard grid reduces deposit by **77× for the round and 20× for the flat**. A small coordinate change in an SVG can therefore turn a loaded touch into a translucent spot. This is the clearest engineering fix. No video provides a target volume.

Give initial contact a finite, pressure-dependent release budget. Spend it only once per contact, include its cost in the brush load and converge to the long-drag law. For a full-pressure test, let `D` be the contact length and `L` the travel. One continuous candidate is `L + max(2D − L, 0)² / (4D)`. It equals `D` at rest and `L` beyond two contact lengths. I distributed the extra dose along the path in [0.4.1](release.patch), its adapted 0.4.0 counterpart and [the shared 0.5.1 iterator](release-051.patch). At 0.15 mm the trial put down 13.840 µL with the round and 3.566 µL with the flat. The stationary tests and all 36 mm controls kept their original RGB and thickness fields exactly. The [analytic check](summarize.py) matched the recorded volumes to within 0.000001 µL for all nine travel distances.

There is a tradeoff. At 3 mm, the round rises from 3.564 to 14.047 µL and the flat from 3.564 to 4.444 µL. Treat the transition length as an open calibration question. Try a smaller initial release if measured dabs support it. A production version should spend a finite budget per uninterrupted contact, account for pressure-zero intervals, and give the same answer when a straight path is subdivided. The trial knows the full length and was tested for isolated constant-pressure contacts.

## Give the contact an irregular outline

[Two early broad presses](https://www.youtube.com/watch?v=t1i5eipu4dk&t=4s) in Dan Willcox’s demonstration make unusually clean before/after pairs. The white coating’s formulation is unknown. These are footprint examples. Their long edges have peaks, gaps and unequal tips. See `evidence/press.png` for the normalized changes.

| Press or tool | Width / depth | Short-scale edge deviation, % of width |
|---|---:|---:|
| 22-02 (`cards/22-02.png`) | 2.12 | 1.89 |
| 22-03 (`cards/22-03.png`) | 2.11 | 1.28 |
| Round, 0.4.0 | 1.18 | 0.53 |
| Flat, 0.4.1 | 2.11 | 0.20 |
| Flat with clumped grooves, 0.5.1 | 2.10 | 0.15 |
| Flat with ±20% reach variation | 2.05 | 0.83 |
| Flat with ±36% reach variation | 1.99 | 1.44 |
| Flat with ±60% reach variation | 1.89 | 2.44 |
| 0.5.1 flat with ±36% reach variation | 1.97 | 1.38 |

Each simulated row uses the same 240 µL load, 3.3 mm downward path and mid-gray ground. Values are medians across three seeds and two grid sizes. A separate 2.4 mm, 240 µL round control produced identical pictures and thickness fields in 0.4.0 and 0.4.1. The [isolated reach experiment](tip-reach.patch) changes the front and back of the flat footprint using coherent variation in brush coordinates. The percentage bounds the change in half the contact length. It leaves the release law alone. Across 336 comparisons the largest deposited-volume difference from each matching baseline was below 0.000001 µL.

**Interpret the 36% setting as a useful test case.** On 0.5.1, it improves the edge measure while losing about 6% of the aspect ratio. The existing clumps change the spacing and depth of grooves inside a uniform envelope. They do little to change the outline. Both real examples came from one session. They guided the experiment and cannot independently validate a universal parameter. The actual tips lean together and gather in uneven groups. The experimental ones are still spaced too evenly. Try clusters with unequal widths, a common lean that lags turns, and distinct wet and dry ends. Preserve the mean envelope when varying reach.

Two controls change the conclusion one could draw from a single image.

- On 0.4.1 at low load on gray, 15 µL with a 4.2 mm pull gives the unmodified flat a 2.06 aspect ratio and 1.17% edge deviation. Parameter choice alone can explain some appearances.
- In 0.4.1 on pale gray with the directional light disabled, the loaded flat moves from 0.32% to 1.48% with the experimental reach. On bare canvas the original flat reads 3.62% under standard light and 0.32% without directional lighting. The [shader](../../crates/engine/src/render.wgsl) lights relief. Always inspect the rendered image, diffuse-only color and deposited thickness together.

## Separate the bristles only where the mark calls for it

Seven measured pulls (`evidence/tracks.png`) come from Chuck Black’s toned panel. A split here means two or more regions of visible darkening across a stroke, persisting for at least three adjacent columns. It does not prove bare support between individual hairs.

- In [21-22 at 1m54s](https://www.youtube.com/watch?v=h4XZRaoSzg8&t=114s), the real and simulated strokes both have a median width of 7.5% of the measured span. The real pull shows split tracks over **12.4%** of its central length, then 9.9% in the check frame. The virtual pull stays connected. The outermost right end of this crop is excluded from the assessment.
- [21-23 at 1m13s](https://www.youtube.com/watch?v=h4XZRaoSzg8&t=73s) also has a split, 6.2% in both frames. Two later-selected examples reused existing templates. This one is narrower than the template, so the shape match is weaker. Its companion, 21-24, stays continuous.
- The largest apparent split, 21-03 (`comparisons/21-03.png`), is misleading. Of 30.4 percentage points, 28.6 coincide with earlier dark paint. A fresh stroke can cross existing pigment without showing much visible change. Use this example to test overpainting.
- Four of seven observations stay connected at the central threshold, including the fine 21-02 whose split score changes at other thresholds. All seven gesture comparisons score zero in all three versions across three thresholds. The broader small-round sweep at five loads, from 0.3 to 48 µL, also gives zero at 35% contrast on both bare and toned grounds.

The [contact function](../../crates/engine/src/contact.rs) modulates paint share under a smooth footprint. On the tested tools it keeps a positive share inside the edge. Give groups of hairs individual contact and depletion states. Nearby hairs should spread together, retain their position through a turn and cease depositing independently on the way out. Keep a dense loaded pull as the negative control for excessive breakup. Recheck the [loaded arc](https://www.youtube.com/watch?v=Y8yjOpDajVo&t=1257s) and the [fine highlight](https://www.youtube.com/watch?v=h4XZRaoSzg8&t=10336s).

At 1% pressure the tested 12 mm round still deposits across about 3.7 mm, and the flat across 9.0 mm. At zero both stop. These widths count all cells with added film. A flat can legitimately remain broad under light pressure. Let tilt select a corner or edge independently of pressure and heading. Use the existing hairline when the intended mark is genuinely a line. [Baxter and Govindaraju’s brush model](https://research.google/pubs/simple-data-driven-modeling-of-brushes/) is a useful starting point for interpolating brush response.

### Verify both the gaps and the marks that should stay solid

The split-track test (`evidence/gaps.png`) shows why I would avoid globally increasing groove depth. In the [trial](gaps.patch), low remaining load progressively cuts off deposition in the deepest grooves. Every before image and film field is identical to its 0.4.1 control. Loaded 48 µL pulls on both grounds also keep their original after images. The two 3 µL cases below share a pressure envelope but have different travel distances.

| Split length at 35% contrast | Longer pull, 21-22 | Shorter pull, 21-21 |
|---|---:|---:|
| Camera, visible center | 12.4% | 0% |
| All three original engines | 0% | 0% |
| Cutoff range 0.35 | 27.3% | 58.4% |
| Cutoff range 0.55 | 11.5% | 36.0% |
| Cutoff range 0.75 | 57.8% | 80.1% |

The 0.55 trial nearly matches the aggregate on 21-22. Look at the location of the gap. In the displayed seed it opens on the thick left side, whereas the real stroke separates into wisps on the right. Its six runs range from 0 to 26.1%. It also breaks up the body of 21-21. The filmed short stroke does have fine points at the very end, outside the measurement. **Score the location of thinning and the dense part separately.** In the next test, let each group leave the surface and run short of paint at different points. Require a coherent center on the short stroke and a split near release on the longer one.

### Preserve channels over earlier paint

[Andrew Tischler’s curved highlight](https://www.youtube.com/watch?v=Y8yjOpDajVo&t=1257s) is an independent example of how much structure survives within a broad mark. The brush passes over ridges. At the central cutoff **58.1%** of the space between the outer tracks visibly brightens in a typical cross-section. The check frame gives 58.3%. The simulated gray stroke (`evidence/arc.png`) has similar outer depth, about 36% of its span versus 39% in the photo. Its typical cross-section brightens all the way across.

I tested final loads of 1.5, 9, 36 and 165 µL over two underpaintings with different relief. Across those settings and the three original engines, the smallest six-run median was 93.2% at the central cutoff. After correcting for camera movement, leaving it alone or perturbing alignment by a pixel, the photo result stays between 56% and 61%. Even changing the cutoff from 25% to 45% leaves the photo and corresponding simulated medians separated.

This measures lightening. A shaded ridge, wet reflection and exposed earlier paint can each create a dark channel. The photo cannot separate them. The [existing deposition code](../../crates/engine/src/force.rs#L32) directs more of the dose into valleys. I tested the reverse tendency in [a separate 0.5.1 trial](skim.patch). It favors high points of the surface measured at touchdown and keeps the amount of released paint constant.

Look at the same deposited film under two lights (`evidence/skim.png`). A sharp contact transition over 2 µm at 36 µL reduced median visible fill to 81.3%, or 85.0% under diffuse light. With 165 µL it appeared to reach 55.6%, close to the photographed 58.1%. Disabling directional light and reflections brought that same heavy stroke back to 91.0%. At 1.5 µL the results were 64.9% under both lights, at much lower contrast. The rule can also imprint long, regular stripes from the ground. A single percentage can reward the wrong effect.

Try a skimming mode limited by pressure, brush tilt, local height and bristle stiffness. Let a deeply pressed brush reach farther into valleys. Compare directional continuity, contrast, thickness and diffuse color. Keep smooth and ridged surfaces in the test. The camera cannot tell us which load or contact scale to set.

### Use the hairline, then check where it fades

Two narrow strokes (`evidence/details.png`) show why tool selection belongs in the baseline. Compare the weakest and strongest parts along each line by taking the 10th and 90th percentiles of peak contrast in the central 80%. A ratio near one indicates an even line.

| Mark | Camera | 0.4.0 small round | 0.5.1 hairline |
|---|---:|---:|---:|
| 21-12, light curve (`cards/21-12.png`) | 0.59 | 0.88 | 0.52 |
| 24-02, portrait diagonal (`cards/24-02.png`) | 0.28 | 0.94 | 0.57 |

The hairline makes the thin highlight plausible. In the diagonal, Ben Lustenhouwer’s mark nearly disappears and comes back. The virtual one tapers steadily. The difference remains under all nine tested blur and cutoff choices, though the pressure path is unknown. First try varying pressure and angle within the path. If that cannot recover the pale section, evaluate bristle contact against the grain. This example alone cannot distinguish those causes.

## Let the top layer travel with the brush

In [22-06 at 18m49s](https://www.youtube.com/watch?v=t1i5eipu4dk&t=1129s), the right edge of a dark band advances **101–119 source pixels**, depending on the dark threshold. It advances 111 pixels at the middle threshold, and the later frame yields the same three measurements. A second pass (`cards/22-21.png`) widens the band. The artist’s brush could already hold dark paint. The photos establish the visible result, with no way to infer what fraction came from pickup.

The controlled crossing (`evidence/transfer.png`) tests the missing mechanism. Hold the path, seed and final brush load fixed. Change only the earlier stripe from ultramarine to burnt sienna. On all three revisions, the stripe changes visibly but **no downstream RGB channel changes by even one code** in any of 18 paired controls for either final load. Waiting a week instead of a second changes zero image pixels and zero thickness cells. Explicitly preloading blue gives a positive signal of 197–200 codes at its maximum. A painter can imitate a trail by preloading it. The current engine cannot make it depend on the wet color it encounters.

The 0.5.1 numbered brush test (`evidence/history.png`) separates two mechanisms. A flat makes an isolated blue or earth swatch. A different tool lays the stripe. Use 65 µL white on the original flat for the crossing and changing the swatch changes the downstream color by 24.0 codes on average. Choose a fresh flat instead and that effect vanishes. Keep the original brush history fixed and swap the stripe color, and the effect is zero again. The engine remembers the last mixture loaded onto the tool. It has no path for collecting a pigment that it encounters only on the surface.

[The transfer experiment](wet-transfer.patch) removes a fraction of the previous exposed film once per newly touched cell, stores its pigments in one brush reservoir and releases them over an 8 mm decay length. It assumes the old surface is mobile and uses no drying law. The fractions and length are deliberate sensitivity tests. The table gives mean absolute RGB channel difference over the downstream strip, on a 0–255 scale, then the median of six runs.

| 0.4.1 flat brush | Nearly empty, 0.001 µL | White, 65 µL |
|---|---:|---:|
| Original | 0.0 | 0.0 |
| 10% lift | 45.7 | 20.4 |
| 25% lift | 50.3 | 27.8 |
| 50% lift | 47.7 | 32.7 |

At 25%, the nearly empty pass through blue lifts a median 3.12 µL and retains 0.053 µL. Across all 126 experimental passes the absolute volume discrepancy was below 0.00000004 µL. The difference measures sensitivity to the stripe color. The experimental trail (`comparisons/22-06.png`) fades, but its end stays square and the color is distributed across the full brush. A single common reservoir destroys lateral color separation.

For a production version, preserve a pigment-resolved mobile layer over set paint. [Canvas::lay](../../crates/engine/src/canvas.rs#L72) currently collapses prior paint to color and height. [Deposit](../../crates/engine/src/force.rs#L32) adds paint and cannot lift or move the prior film. Separate the brush’s carried pigment from fresh tube load. Keep it in small spatial bins, take from a pre-contact snapshot and cap exchange by available volume and mobility. A [resolution-matched pickup map](https://www.microsoft.com/en-us/research/publication/detail-preserving-paint-modeling-for-3d-brushes/) is one precedent. This is separate from remembering a dirty brush between SVG paths.

Allow a brush with zero starting paint in the eventual API. The current score requires positive load. Require three checks before tuning the look further.

1. A mobile red/blue split stripe leaves two distinguishable trails. A brush that misses the stripe and one crossing a set stripe produce no carried color.
2. Brush plus canvas conserve each pigment volume, accounting for any paint leaving the boundary. Changing the stepping distance should not increase uptake.
3. The same curved pass on mobile, tacky and set films shows progressively less transport. Test time and load independently. Confirm old ridges can lose height where the brush picks up paint.

## Limits and the next recording

This is a targeted benchmark for finding visible failures. It cannot estimate their frequency in paintings. Of 75 events from 13 sources, 17 are single passes from oil demonstrations. Thirteen of these support quantitative image tests across four demonstrations. The two white presses are from one session and the seven pulls from another. Some marks are on panel or board. None of the cameras measures force, viscosity, exact brush load, film thickness, light direction or the age of the underlying paint. Edited playback makes hand speed uncertain. The 28 oil returns and sequences and the other 30 examples are visual stress cases. No watercolor spread, knife ridge or ink taper contributes to the oil numbers.

The most valuable next recording would show a clean, weighed flat brush crossing adjacent blue and earth stripes on the same primed linen as the simulator, once fresh and once set. Record a pale empty control alongside it. Lock the camera, light and exposure, include a ruler and color target, and weigh the brush after lift. Then repeat a stationary press, a submillimeter drag and a long pull with the same starting load. A diffuse view and a low side light after each stroke would separate pigment coverage from ridge shading. Keep an additional brush and session out of parameter selection.
