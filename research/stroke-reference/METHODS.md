# How to use and reproduce the brushstroke study

## Run without photographs

For one small comparison, run `python research/stroke-reference/run_probes.py --demo budget051` from the repository root. To check patch application alone, use `--check`. See the findings for the five demo names. Each demo compares one variant with its pinned baseline using seed 1 and a 75 µm grid. The demos write into their own folders under `out/` and do not overwrite the full study. The full set of controls repeats most scores at three seeds and two resolutions.

## Use the optional local images

Open `out/stroke-reference/index.html` or extract the compact review ZIP and open its `index.html`. It works offline. **Four frames** shows the observation without the written answer. **Wipe** compares two native crops. **Compare** shows the photographic pair and simulated gestures, each at its own scale. Under the sheet, expand the notes for a description, limitations and the SVGs. The gallery starts on the first broad white press. The original videos are optional.

For an image-only model, read one line from `observe.jsonl` and give it just the listed PNG and question. Then use `compare.jsonl` for the 17 comparisons. Keep `dataset.jsonl` for review afterward. Each record includes the source, artist, times, crop, caveats, motion check and, for comparison cases, the score paths and rendered examples. `readings.csv` holds the paired observations and a suggested next test for every single oil pass. Paths are relative to the gallery. The four PNGs in `pairs/<id>/` preserve the original crop pixels. The 1280 px cards fit them to a common page without stretching. There are no video or audio files in the set. These are local references for inspection. No model was trained.

## Sampling and scope

The source numbers follow the supplied list. `sources.csv` covers 34 items and `channels.csv` records 11 discovery links. The review column distinguishes 18 preview-only sources, 15 inspected at selected full frames and one listed subscription course, number 34. Sampling was selective. The title, nominal format and timing information in the list do not establish real playback speed.

I looked for a visible surface before contact, an identifiable tool during the pass, a clear view once it had left that part of the image, and a later check. The 155 candidate windows included alternative framings of similar marks. I retained 75 cases from 13 sources. Two inspected sources had moving paper or no clear endpoints in the sampled window. The set favors visible, interpretable changes over representative frequencies.

| Group | Count | Appropriate use |
|---|---:|---|
| Single passes in oil demonstrations | 17 | Compare one local before/after change with a simulated gesture. Thirteen also have image measurements. |
| Returns in oil demonstrations | 4 | Inspect the result of a reversal. |
| Oil sequences | 24 | Stress tests of repeated touches and overpainting. |
| Other media, unconfirmed paint and knives | 30 | Separate visual examples of spreading, taper, texture and scraping. |

A single pass means one visible traverse of this region between the two frames. It need not include both ends of the mark or guarantee one uninterrupted physical contact outside the crop. White ground in an oil demonstration may be a different formulation. Each `caveat` in `events.csv` states local limits. Repeated views of the same painter, tool or region are related. Edited clips, return passes, knives and non-oil materials never provide oil rate constants.

Times in `events.csv` are presentation times in seconds relative to the start of the video stream. `frame_w` and `frame_h` specify the decoded frame grid. The rectangle `x, y, w, h` is in pixels from the upper left. All four images use the same rectangle. `clips.csv` lists the windows. YouTube links seek to the whole second at or just before the named instant. Stock links open the source page. Use the printed times for finer positioning.

**Before** and **After** supply the measurement. **Contact** identifies brush direction and occlusion. **Check** is a later look, sometimes only one frame later. A matching check is useful against shadows or compression but provides no independent replication or drying time.

## Simulation controls

The measurements use three pinned Git snapshots. Scripts unpack copies into temporary folders. No experiment changes the production engine.

| ID | Engine | Git snapshot | Original SVG scores |
|---|---|---|---:|
| 040 | 0.4.0 | `bf8aba70088307927fc686ffd906a8312f528b94` | 412 |
| 041 | 0.4.1 | `4e8b6d55399c06c72568a2df83d72a48bd70a4c1` | 418 |
| 051 | 0.5.1 | `947271580f6bc5fdb1ff03d07d2d8834474ef2a6` | 478 |

The original controls use three seeds (1, 17, 73) and two cell widths (75 and 150 µm) on a 60 × 24 mm primed canvas. Ten extra illustrative gesture families per engine use only seed 1 at 75 µm. Each illustrated engine row uses this setting. The simulated gestures approximate direction, extent, pressure envelope, underpainting and tool class. Their inputs are manual estimates. No camera pixels enter the scores and there is no conversion from source pixels to millimeters. The later-selected 21-23 and 21-24 reuse existing templates.

The CLI example performs the prefix, captures it, adds the final mark and captures again. Every case has two standard images, two diffuse-only images (ambient set to 1), two little-endian row-major float32 thickness fields in meters and a `sample.json` with tool, load, dimensions, volume, seed, engine and device. Thickness fields omit substrate relief. The probe expects a score of marks only. The study's numbered brush tests contain no cleaning instructions. No photographic reflectance or mass is inferred.

The 1,308 distinct score files yield 2,472 paired captures with the experiments included. A new variant reuses the specified scores. Each patch runs independently.

| Experiment | Repeats | What changes |
|---|---:|---|
| `tip20`, `tip36`, `tip60`, `tip051-36` | 4 × 84 | Independently vary each end of the flat footprint with smooth noise tied to the brush. Nominal spacing is half a groove, 0.3 mm at full spread. The last run uses 0.5.1. |
| `budget040`, `budget041`, `budget051` | 3 × 84 | Continuous release trials for single contacts. Add a smoothly decreasing correction to travel and distribute it proportionally along the path. |
| `gaps35`, `gaps55`, `gaps75` | 3 × 90 | Change only the final 0.4.1 mark. A low remaining volume relative to width × release length × hiding thickness cuts contact in deep grooves. The number controls the cutoff range. It is not a target gap percentage. |
| `skim02`, `skim08`, `skim20` | 3 × 60 | Apply a logistic multiplier favoring high points on the last 0.5.1 pass. It uses the old surface height relative to a local mean and transition scales of 2, 8 and 20 µm. Normalize shares so the released volume stays fixed. |
| `wet10`, `wet25`, `wet50` | 3 × 42 | On 0.4.1, transfer a pressure-scaled fraction of exposed pigment into one brush reservoir and release it over 8 mm. All top paint is assumed mobile. |

The crossing brush travels from x = 17 to 51 mm. A round brush laid a stripe centered at x = 18 mm, ending at 24 mm. Compare all rows of the final image between x = 30 and 45 mm. Swap ultramarine for burnt sienna, keeping the rest of each score fixed. The final white load is 65 µL or 0.001 µL, since a zero load is rejected. A blue-loaded pass tests whether the metric can respond. The time control delays a loaded pass from 1 to 604,800 s and compares the whole image and height field. On 0.5.1, a separate 65 µL swatch first conditions a numbered flat. Vary its color, the stripe color or which flat makes the final pass. A different tool lays the stripe.

For the wet trials, the balance error equals final canvas volume plus the two remaining brush volumes minus the initial canvas volume and fresh load. Only the final brush movement must be contained. This checks total volume for these cases. It cannot establish pigment-by-pigment conservation in general.

## What the numbers measure

All photo measurements use the saved native crops. The signed change is the mean of the three sRGB code differences after minus before, with the global median removed. These are camera code values, without linearizing, color matching, sharpening or estimating opacity. The pull and dark diagonal tests reverse the sign. The displayed **absolute change** uses a different rule. It subtracts each channel's median shift, takes the largest absolute channel and maps the 99.5th percentile to white with a minimum ceiling of 8 codes. Never compare brightness across the change maps.

For shape tests, smooth at σ = 0.7 native pixel, divide by the 99.5th percentile of the signed response and use 35% of that value as the central cutoff. Repeat at 25% and 45%. Use the 0.5th to 99.5th percentile extent of selected pixels for span. Resample with uniform scale, then smooth again at σ = 0.7 output pixel. Each later check is measured against the original before frame.

- **Press.** Align the largest connected bright body to its principal axis at 35%, normalizing its long span to 120 pixels. Recalculate width and depth at each cutoff. Interpolate the two long edges to subpixel precision. Remove a centered 17-column mean, then take the root mean square of both residuals across the central 72 columns and divide by 120. The 8 columns on either side support the moving average. This measures short-scale deviation from smooth curvature. The two white presses have bland starting surfaces. Estimated after-to-check horizontal shifts are about −6.1 and +2.1 pixels. Their shapes are oriented separately.
- **Pull.** These seven dark marks are nearly horizontal. At 35%, keep components with at least five pixels and at least 0.5% of the initial mask when setting the span. Normalize it to 200 pixels, preserving all internal gaps. Count two or more bright runs of change on each of the central 161 vertical slices. Open this binary sequence with a three-column window to suppress isolated noise. Report the fraction of slices split, the median outer width as a percentage of span, and how often a gap coincides with sufficiently dark prior paint. The latter uses the before image relative to its median, on the same contrast scale. The original dark line in 21-03 illustrates the problem.
- **Detail.** Align the narrow diagonal and pale highlight to their principal axes. Retain components of at least five pixels and at least 2% of the starting mask. Fit each span to 200 pixels and area-reduce the 201 × 201 field to 101 × 101. Blur at σ = 1 pixel, repeating at 0.55 and 1.5. In the middle 81 columns, take the largest local signed change in the central 61 rows. Compare its 10th and 90th percentiles. Lower values mean more contrast variation along the line. This responds to taper, loading, focus and lighting. The 25%, 35% and 45% cutoffs here determine the axis and span.
- **Curved highlight.** For 23-18 only, estimate translation on the untouched margins of the 242 × 156 crop. Track corners with Lucas–Kanade on the left 55 columns, top 23 rows and lower-right patch (x > 160, y > 116). Use the median displacement to move the before image. Repeat without alignment and with four diagonal ±1 pixel perturbations. Align the lightening using the detail procedure at 35%, keeping the 201 × 201 field. Across the central 121 columns, measure the fraction of the distance between outermost above-threshold pixels that also exceeds the threshold. Report the median over visible columns, and separately report visibility and outer depth. A 100% median does not imply every pixel was covered. Compare with a gray arc on an earlier 0.001 or 165 µL arc, at four final loads (1.5, 9, 36 and 165 µL). The tiny earlier pass preserves the final mark number and seed.
- **Edge advance.** For 22-06 find the rightmost column with at least three pixels below a fixed mean sRGB value, in each original crop. Subtract the two column indices. Repeat for 150, 170 and 190. The photo values are in source pixels. No comparison of absolute distances to simulation pixels is meaningful.
- **Motion flag.** `stability.csv` includes phase correlation on high-pass after and check frames. Treat the estimate cautiously, particularly on flat backgrounds. `inspect_motion` flags a 99.5th percentile absolute check change at least 40% as large as the initial change, with a one-code denominator floor. Eleven cases trigger it. This is a reminder to inspect a window, never an exclusion rule or a confidence probability.

All run-level tables are in `metrics/`. A metric row is a measurement of a case at one particular view or cutoff. The same photograph across three thresholds counts as one photograph. Failure reasons remain in `morphology.csv`. Summary rows include the number of valid measurements and the denominator. Numerical controls use the standard render unless explicitly labeled diffuse or thickness. Cross-run medians combine three seeds and two cell sizes. The comparison plates show one illustrative image for each median.

Of 10,800 morphology rows, 76 lack an edge estimate because the connected stamp did not cover the measurement window at that cutoff. These include 57 thickness, 17 standard and two diffuse rows. Every selected photo and all six runs per tool in the central gray press table have valid measurements. The other tables preserve the threshold, registration or blur variant explicitly.

## Reproduce

Use the repository root. The paths below assume a new output directory. If the gallery is already populated, skip extraction and rendering to analyze the saved pairs. Use a separate directory when comparing revisions or other encodes. The image deck requires only a PNG reader. The study code uses Python 3.12 or later. The pinned packages were tested on Windows with Python 3.12.16.

```sh
python -m venv out/reference-env
# Activate out/reference-env with the command for your shell.
python -m pip install -r research/stroke-reference/requirements.txt
python -W error research/stroke-reference/test_study.py
```

The portable tables and reproduction code live in `research/stroke-reference/`. The photographic deck lives under ignored `out/`. If working from repository files alone, supply untrimmed local source videos corresponding to IDs 2, 3, 4, 10, 16, 18, 21, 22, 23, 24, 25, 30 and 32. The extractor reads the first video stream and never downloads anything. Run it once per source, changing the number and file in this example.

```sh
python research/stroke-reference/extract.py 22 /path/to/untrimmed.mp4 --out out/stroke-reference
```

To inspect only two events, append `--ids 22-02 22-03` and use a separate empty destination. The extractor refuses to overwrite existing crops. It seeks the nearest presentation time, requires the same aspect ratio at sufficient resolution and scales down to the event's recorded grid when necessary. Check the crop, layout and times if using a different edit or encode. Different compression and color conversion can affect the result.

To render the controls independently of any video, install Git, the Rust toolchain selected by the repository, the workspace dependencies and a compatible rendering device. Ensure the three pinned objects exist locally. The launcher uses only the Python standard library. It uses `git archive` for the selected source files, adds `crates/cli/examples/stroke_probe.rs`, then applies each experiment to a separate temporary copy. Each variant has a separate Cargo target directory, even when its engine version matches another run. Git archives preserve old file dates and a shared target can silently reuse a patched engine. The full audit checks the original and experimental volume laws separately. All builds use the corresponding Cargo lockfile. The original run used Ubuntu under WSL, Rust 1.101.0 and the llvmpipe software renderer. A different GPU may round differently.

```sh
python research/stroke-reference/run_probes.py out/stroke-reference
```

Use `--versions 040` for the original 0.4.0 baseline alone, or `--versions 051 tip051-36 budget051` to isolate recent contact changes. To try a future compatible engine, generate a fresh score directory with `python research/stroke-reference/scores.py out/new-scores --numbered` and run `cargo run --release --locked -p bottega --example stroke_probe -- configs out/new-scores out/new-renders`. Use `--extended` for flat and hairline without numbered brushes or omit both flags for 0.4.0. Keep scores, library, engine and version tags compatible. Add a distinct revision to the launcher for a new benchmark and preserve the pinned results.

The following commands use default paths. Each command also accepts the output directory as its first argument. Run the full list only with all three snapshots, experiments and observations available.

```sh
python research/stroke-reference/measure.py
python research/stroke-reference/summarize.py
python research/stroke-reference/evidence.py
python research/stroke-reference/build.py
python research/stroke-reference/verify.py --full --zip out/brushstroke-review.zip
```

For simulations alone run `measure.py --no-photos` after rendering in a fresh directory. For an image-only gallery without any renders, put all 75 quartets in a new directory, run `measure.py` there with the output path and `--versions` with no values, then `build.py` with the same path and `--photos-only`. A partial selection of quartets can be inspected directly. The index builder expects the complete catalog. Do not mix partial and full runs in a shared metrics directory.

The ZIP contains the viewing deck, all original SVG inputs, selected simulated PNGs, diagnostics, source links, notes and measurement tables. The binary thickness fields and bulk control renders stay in the local full study. Retain the source ID and crop when adding a new reading so the comparison can be checked without a video-capable model.
