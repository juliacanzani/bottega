# Existing open-source paint engines: research notes

Compiled 2027-01-01 from shallow clones (`git clone --depth 1`) of ten repositories. The repositories were read only; nothing was built, installed or run, so every performance figure below is the repository's own statement. "Code" marks something seen in source; "README/docs claim" marks something stated in documentation and not traced in source. "Not found" means it was not seen in the files read, not that it is absent. Each section ends with what was not read; a combined "Not examined" list is at the end.

Two repos (`lukaszkujawa/paint-sim-3d`, `lukaszkujawa/pigmentlab`) and `miapritchina/paintwheel` carry no license file; they are described at the level of ideas and no code is quoted. Several repos contain `AGENTS.md`/`CLAUDE.md`/`llms.txt` files addressed to AI agents; these are described as documents.

Read in depth: wetpaint, Pinsel, mobicat-paint, claude-paint. Lighter read: paintscript, oilpaint, paint-sim-3d, pigmentlab, paintwheel, libmypaint.

Contents: per-engine sections, then a comparison table, a deduplicated reference list, and the "Not examined" list.

---

## wetpaint (bgyss/wetpaint)

Read in depth at commit `39eb826` (2026-11-02). All paths are relative to the repo root.

### Facts

- **License:** dual, "MIT OR Apache-2.0" (`Cargo.toml` `[workspace.package] license`; README "Licence" section; both `LICENSE-MIT`, copyright 2026 Brian Gyss, and `LICENSE-APACHE` are present).
- **Language:** Rust (edition 2024) plus WGSL shaders; a small HTML/shell wrapper for the browser build (`web/`).
- **Size:** 20,111 lines in 63 `.rs` files (of which about 1,700 lines are under `tests/` and `examples/` directories; in-file `#[cfg(test)]` modules are included in the total), 988 lines in 2 `.wgsl` files (`wc -l` over `git ls-files`). Largest files: `crates/app/src/agent.rs` 2,108, `crates/app/src/ui.rs` 1,772, `crates/doc/src/lib.rs` 1,753, `crates/brush/src/lib.rs` 1,341, `crates/fluid-gpu/src/lib.rs` 1,032.
- **Workspace crates** (`Cargo.toml`): `fluid`, `fluid-gpu`, `brush`, `preset`, `paper`, `compose`, `pigment`, `color`, `doc`, `app`, `web`.
- **Dependencies** (crate manifests): `half`, `rayon` (simulation core); `wgpu` 30, `bytemuck`, `pollster` (GPU backend); `png`, `serde_json`, `base64`, `flate2`, `exr` (files and presets); `egui`/`egui-wgpu`/`egui-winit` 0.36, `winit` 0.30, `image`, `rfd`, `web-time` (app); `eframe`, `wasm-bindgen`, `web-sys`, `js-sys` (web build). `wet-color` has no dependencies.
- **Last commit:** 2026-11-02.
- **GPU needed?** No. `crates/fluid` is described as "the CPU reference" (`crates/fluid/src/lib.rs`); `crates/fluid-gpu` is a wgpu/WGSL port. The README says the app runs "the simulation and display on the GPU when available", and that in the browser the simulation runs on the CPU. The bench example does require a GPU (`GpuLayer::upload(&layer).expect("GPU")`).

### Canvas and state representation

(code: `crates/fluid/src/layer.rs`, `grid.rs`)

- One `WetLayer` is a set of row-major 2-D planes (`Plane<T>`), one value per canvas pixel. There is no stated physical unit for the grid; brush sizes and coordinates are "canvas pixels".
- Per cell:
  - `u`, `v`: velocity (f16, double-buffered).
  - `water`: water amount (f16). `params.rs` says water amounts are "tens to hundreds" after `WATER_SCALE = 10.0`; drops spawn at water ≥ 20.
  - Two `Pigment` layers, `dens` (suspended in water) and `mid` (deposited/settled). Each holds `rgb` (three f16 planes, 0–255 scale, initialized to 255), `amount` (f32) and `thickness` (f32).
  - `Maps`: `active` (u8 activity mask), `open` (u8 wetted-paper mask; flow cannot enter cells where it is 0), `factor` (u8 damping/gain), `absorb` (u8 paper absorbency), `height` (i8 signed paper height), optional `gran` (1024×1024 u8 granulation tile), optional `stencil` (u8 paint protection mask).
  - Scratch planes: `us`, `vs`, `acc_a`, `acc_b`, `div`, `pressure`.
- So color is stored as one RGB triple per pigment layer per cell, not as per-pigment concentrations. Pigment amount maps to coverage through `OpacityLut` (`lut.rs`): `table[i] = 1 − 0.998^i`, length 3000, so amount 3000 and above is coverage 1.
- `thickness` is what the relief renderer and the heightmap export read; only oils set it (`MediumModel.thickness` is 0.5 for `Oil` and `ExpressOil`, 0 for all other media, `crates/brush/src/tool.rs`).
- A `Document` (`crates/doc/src/lib.rs`) is a stack of `PaintLayer`s, each with its own `WetLayer` ("Every paint layer is simulated separately (one fluid state per layer)"), plus blend mode, opacity, clipping, layer mask, masking-fluid flag, group index, `pigments` flag (Kubelka–Munk mixing on) and `metallic` flag. Wet and dry paint are the two pigment layers inside each `WetLayer`, not separate document layers.
- File format `.wetdoc`: 8-byte magic `WETDOC1\n`, little-endian u32 manifest length, JSON manifest, raw little-endian planes (doc comment in `crates/doc/src/lib.rs`; `Document::save`/`load`).

### Support and surface

(code: `crates/paper/src/lib.rs`, `crates/doc/src/lib.rs`)

- Paper is procedural: `Paper::generate` builds a height field from seeded fractal value noise plus two directional "fibre" noise terms, normalized and clamped to −1..1. Three families in `enum Surface`: `HotPressed` (base feature 3 px, 3 octaves), `ColdPressed` (7 px, 4 octaves), `Rough` (14 px, 5 octaves).
- `PaperSpec` fields: `surface`, `seed`, `scale`, `relief`, `absorbency`, `absorbency_variation`. Absorbency per cell is `absorbency + absorbency_variation · (−height) · 0.5`, so valleys absorb more.
- `Paper::apply` writes height as i8 (×127) and absorbency as u8 (×255) into the layer's `maps`.
- `deckle_mask` produces a ragged torn-edge mask (average 12 px border). `granulation_tile` produces a tileable speckle texture.
- `PaperSettings` (doc crate) adds paper `color`, `visible`, `shading` (default 0.094), `tone` (default 0.963) and `deckled`; one paper is shared by all layers.
- `Structure` (doc crate): a relief image added to the paper height, which "steers the wet paint like paper grain". `Stencil`: an image that blocks paint, water, wetting and drying.
- Brush presets can carry their own `PaperTexture_0` that gates deposition for dry media (`Brush.paper_tex`, "tooth" in `Brush::stamp`).
- Canvas weave, linen, gesso or ground layers: not found. The surface model is watercolor paper only.

### Brush model

(code: `crates/brush/src/lib.rs`, `stroke.rs`, `bristle.rs`, `tool.rs`)

- **Footprint (default):** stamp-based. `Spacer::move_to` walks the pointer polyline and emits dabs every `spacing × size` pixels (default spacing 0.1); `Brush::stamp` samples a tip image (`Mask`, `Shape_0` from the preset, or a disk) with rotation, scatter, size/opacity jitter, optional grain texture, optional dual brush, and up to three alternative shapes/grains chosen sequentially, randomly or by pressure.
- **Per-stroke masks:** each stroke keeps a paint mask and a water mask per cell (`mask`, `mask_w`). A dab adds `(1 − mask) · rate · shape`, so overlapping dabs of one stroke saturate toward a target amount instead of adding without bound. Target pigment amount is `medium.amount × opacity` (or `amount_per_splat × opacity × splat_opacity`), target water is `water_target × water^3.3` with `water_target = 4.7 × WATER_SCALE` (`Calibration`).
- **Bristles:** presets with `brush_mode = "PARTICLE"` paint with a `BristleSet` instead of the tip: thin and thick bristles laid out across the width (count = `3 × density × 60 / width_px`), each with an offset, width, staggered start distance and sinusoidal wobble. `BristleSet::segment` stamps small discs along every bristle path every 0.5 px. Bristles have no individual paint load or geometry in 3-D; they are lateral offsets on the stroke path.
- **Media:** `enum Medium` = Watercolor, Ink, Oil, ExpressOil, Pastel, Pencil, Marker, Airbrush. `MediumModel.wet` is true only for Watercolor and Ink: those deposit suspended pigment plus water (`WetLayer::deposit`). All others deposit straight into the settled layer (`deposit_settled`) "and never flow".
- **Pickup:** for wet media in `PaintMode::Mix` (default) or `PaintBlend`, a dab removes `pick × Δmask × (wet paint present before this stroke)` from the cell (`pick` = 0.29 for watercolor and ink, 0 for others) and adds `carry` (0.2) of it to a single brush `reservoir` (one RGB color plus an amount). The reservoir is released at `release = 0.05` per unit mask onto cells that had less than 1 unit of wet paint. The reservoir is cleared at each press unless `dirty` is set.
- **Depletion / paint load:** not modeled. `Volume::Length` is a no-op with the comment "paint length is not modelled yet"; the roadmap lists "Paint loading and run-out along a stroke" as future work.
- **Multi-colored brush:** `Brush.multi` loads colors side by side across the tip; they blend to their average over `MULTI_MIX_LENGTH = 8` dab diameters (`color_at`).
- **Pressure:** `p_eff = min(p × pressure_multiplier, 1)`; maps to size and opacity by an influence value or an explicit `Curve`. Low pressure also lowers the paper-tooth cap (`tooth_knee = 0.45`).
- **Tilt / rotation:** `Brush` has `pen_rotation: Option<f32>` and `pen_tilt: bool`, read by `RotationMode::PenTilt`/`PenRotation` in `stamp`. No code that sets them was found under `crates/app/src`; the roadmap lists pen tilt and twist input as Phase 0 work. The agent `stroke` op accepts x, y and pressure only.
- **Other tools** (`enum Tool`): Water, Dry, Eraser, Blend, Smudge, Blow, Clone, Liquify (Push, Twirl, Pucker, Bloat, Reconstruct).
- **Oil relief:** for non-wet media, new paint flattens the thickness of strokes below it in proportion to its coverage, then adds `thickness × (0.4 + 0.6 × shape)` per unit amount (`Brush::apply`).
- **Randomness:** per-stroke xorshift64* generator seeded by `Brush::set_seed` (`stroke.rs`), "seeded per stroke so strokes replay".

### Fluid, leveling, drying, time

(code: `crates/fluid/src/layer.rs`, `kernels/*.rs`, `drip.rs`, `params.rs`)

- The model is a 2-D grid velocity field acting on water and suspended pigment. `WetLayer::fluid_step` runs, over the bounding box of live cells:
  1. **Drying** (`kernels/dry.rs::dry_density`), every 4th step (every 2nd when tilted). Water becomes `rate × water − offset`, with extra loss near dryness scaled by paper absorbency. The fraction of water lost moves the same fraction of suspended pigment into the settled layer. It also applies edge darkening at the wet-region boundary, granulation (settled amount boosted by the granulation tile in a narrow water window, 0.01–0.02), and re-wetting (a fraction of settled pigment lifts back into suspension where water is present).
  2. **Velocity diffusion** (`kernels/diffuse.rs`): `diffuse_complete` every 4th step, `diffuse_fast` otherwise. Forces: water-height gradient (`kw = 0.5`, clamped to 0.2), paper-height gradient (or a settled-thickness gradient when thickness ≥ `plaster_flow_limit = 200`), gravity from tilt (`gx = tilt_x × 0.0044 / WATER_SCALE × water`), a 5-point velocity average where water > 0.05, a look-ahead that stops flow entering dry paper, and a velocity clamp of 0.4 cells per step.
  3. **Advection** of velocity, semi-Lagrangian (`kernels/advect.rs::calculate_velocity`).
  4. **Projection** every 3rd step (`kernels/project.rs::velocity_spread`): divergence, a single relaxation pass, gradient subtraction. The doc comment calls it "one-pass pressure projection".
  5. **Transport** (`kernels/transport.rs`): a two-pass scatter/gather of water and the suspended layer, described as "mass-conserving"; color is transported amount-weighted. Step length depends on paper height.
  6. Cells with no water leave the wet mask.
- **Drips** (`drip.rs`): with tilt and `create_drops` on, a hashed wet cell with water ≥ 20 may spawn one `Drip`, a moving disc that picks up suspended pigment, runs downhill ahead of the flow and wets a tapering trail.
- **Leveling:** there is no surface-tension or height-leveling step for thick paint. Oil-type media are not simulated as a fluid at all (they go to the settled layer).
- **Time:** discrete steps with no explicit dt. `STEPS_PER_SECOND = 25.0` in `crates/app/src/app.rs`; the agent `step` op doc says "25 steps = one second". Headless, time advances only by `step` (README claim; consistent with `agent.rs`).
- **Whole-layer actions:** `wet_all(film)`, `fast_dry()`, `dry_all()` (settles all suspended pigment and closes the wet mask), `clear()`.
- **Oil drying / curing over time:** not found.
- `WetLayer::totals()` sums water and pigment "for conservation checks".

### Color model

- **Default:** RGB. `crates/fluid/src/mix.rs::mix` is a coverage-weighted average of two RGB colors (coverage from the opacity LUT).
- **Kubelka–Munk option** (`crates/pigment/src/lib.rs`, `KmMixer`), enabled per layer with `Document::set_layer_pigments`. Method as written in the module doc: upsample RGB to a 16-band reflectance spectrum as a weighted sum of three Gaussian basis curves that sum to 1; mix in K/S space linearly by concentration with `K/S = (1 − R)² / 2R`; convert back with narrower sensor curves followed by the inverse 3×3 round-trip matrix. `mix2` additionally weights by `exp(3.3 × luminance)` (`TINT`). The doc calls it "our own construction". There is no measured pigment data and no named pigments; any RGB color is a "pigment".
- **RYB option** (`crates/pigment/src/ryb.rs`, `RybMixer`), labeled "Natural Colors".
- The GPU backend notes: "Not yet ported: the pluggable pigment mixer (normal mixing only)" (`crates/fluid-gpu/src/lib.rs`).
- `crates/compose`: 27 blend modes for layer compositing (README claim; count not verified). `crates/color`: sRGB, Display P3, Adobe RGB, Rec. 2020 and ICC profiles.

### Rendering

(code: `crates/fluid/src/render.rs`, `crates/doc/src/lib.rs::Document::render`)

- Each layer: settled color then suspended color composited by LUT coverage (`render_layer`).
- Final pixel = flat color × paper shading × impasto shading × soft shadows × metallic term, plus gloss and sheen.
  - Paper shading: `Paper::shade`, a slope term with light from the upper left.
  - Impasto: `impasto_shade`, height = `min((settled + suspended thickness) / 400, 4)`, factor `1 − strength × 0.12 × (dx + dy)` clamped to 0.6–1.4.
  - Gloss: `gloss_highlight`, Blinn–Phong with exponent 40, scaled `0.4 + 0.6 × wetness` ("Wet paint shines more than dry").
  - Soft shadows (`crates/doc/src/shadow.rs`) and metallic layers (`metallic.rs`) exist; not read in detail.
- `Document::heightmap` sums thickness over visible layers (paper relief excluded); `export_heightmap_exr` writes it as a half-float EXR.
- A GPU display compositor (`crates/fluid-gpu/src/display.wgsl`) mirrors the CPU path.

### Performance figures stated by the repo

- No measured timings found in README, ROADMAP, CLAUDE.md or code comments.
- `crates/fluid-gpu/examples/bench.rs` prints CPU versus GPU steps per second at 256², 512² and 1024² (or sizes given); the repo contains no recorded output.
- The only rate stated is the simulation clock of 25 steps per second.

### Agent or script interface

(code: `crates/app/src/agent.rs`, `mcp.rs`, `serve.rs`; README "Agent control")

- **Entry points:** `wetpaint --agent` (JSON lines on stdin/stdout, no window), `wetpaint --mcp` (MCP server on stdio, no window), `wetpaint --listen [ADDR]` (window plus JSON lines over TCP on 127.0.0.1:7878), `wetpaint --mcp --connect` (MCP server driving a listening window), and `window.wetpaint.call(...)` in the browser build.
- **MCP:** yes. `mcp.rs` implements JSON-RPC 2.0 over stdio, protocol versions `2025-06-18`, `2025-03-26`, `2024-11-05`; every agent op becomes one tool (`tools()`), with an instructions string describing a typical session.
- **Ops** (`OPS` table, 26): `describe`, `state`, `command`, `key`, `get`, `set`, `stroke`, `drag`, `click`, `select`, `fill`, `transform`, `resize`, `step`, `render`, `pixel`, `new`, `open`, `import`, `save`, `export`, `presets`, `load_preset`, `save_preset`, `history`, `quit`.
- **Stroke parameters:** `points` as `[x, y]`, `[x, y, pressure]` or objects, in canvas pixels; `steps_per_point` (simulation steps between points, max 1000); `hold` (keep the pointer down across calls); `layer`. Brush state is set separately through `set` with keys such as `brush.tool`, `brush.color`, `brush.size`.
- **Settings:** every brush, layer, group, paper and simulation field is reachable by key; the module doc says coverage is compiler-checked because the settings destructure the structs field by field.
- **Feedback to the agent:**
  - `render` returns a PNG (whole painting or one layer, optional overlays, `max_size`); under MCP it is returned as an image content block, downscaled to 1024 px on the long side by default (`RENDER_MAX`).
  - `pixel` returns the displayed `[r, g, b, a]` and hex at one pixel.
  - `state` returns size, layers, tool, color, size, opacity, water, selection, undo/redo counts, paused, gpu, dirty, status.
  - `stroke` returns `{points, layer, held}` only.
  - `export` can return `exr` (heightmap), `psd`, `png`, `wetdoc`.
  - Numeric probes of wetness, pigment amount or thickness at a point: not found as ops.
- **Undo:** snapshot-based. `Document::checkpoint*` copies all state planes of one layer before an edit; `undo_limit` is 32; `undo`/`redo` swap snapshots; `history` lists labels. Reachable through `command` and `history`.
- **Log / replay:** no stroke log or replay file format found. Determinism is tested in `crates/brush/tests/stamp.rs::strokes_replay_deterministically` (same seed and samples give identical suspended-amount planes). README: "a script gives the same pixels every time" when headless.
- **Transactions:** not found. Replacing or closing an unsaved document requires `"discard": true`.
- README warns that `--listen` accepts requests from any local process.

### Stated limitations and open problems

- ROADMAP "Phase 0" lists as not yet done: pen tilt and twist input; bristle brushes that rotate with the shape, carve and build relief and pick up paint per bristle ("The biggest visible gap in oil and acrylic"); paint loading and run-out along a stroke; a heightmap in physical units with valleys and normal-map export; GPU simulation in the browser; a default brush library; a `wetpaint-cli` for replaying stroke files.
- Code comments: "paint length is not modelled yet" (`volume.rs`); "`smudge_density` is not modelled" and `pressure_max` "kept for presets but unused" (`BrushParams`); render module headed "Provisional display compositing"; tuned constants live in a struct named `Placeholders`; GPU pigment mixer not ported.
- CLAUDE.md notes multi-step GPU runs "diverge cell by cell by design" from the CPU and are compared in aggregate.

### Papers and references cited

- Kubelka & Munk 1931; Duncan 1940; Haase & Meyer 1992 (`crates/pigment/src/lib.rs`, named without titles).
- Sugita & Takahashi 2015, computational RYB model (`crates/pigment/src/ryb.rs`).
- ROADMAP research list (for future animation work, not the engine): Meier, *Painterly Rendering for Animation* (SIGGRAPH 1996); Bénard et al., *Stylizing Animation by Example* (SIGGRAPH 2013); Bénard et al., *A Dynamic Noise Primitive for Coherent Stylization* (2010); Montesdeoca et al., *Art-directed Watercolor Stylization of 3D Animations in Real-time* (2017); the MNPR framework; Bousseau et al., *Interactive Watercolor Rendering with Temporal Coherence and Abstraction* (NPAR 2006); Schmid et al., *OverCoat: An Implicit Canvas for 3D Painting* (SIGGRAPH 2011); Hertzmann, *Painterly Rendering with Curved Brush Strokes of Multiple Sizes* (SIGGRAPH 1998); Whited et al., *BetweenIT* (2010).
- No paper is cited for the fluid kernels themselves.

### Agent-addressed files in the repo

- `CLAUDE.md` (40 lines), headed "Guidance for Claude Code in this repository". It states the license, says the public repo must contain no third-party proprietary material (no other painting app's code, assets, private file-format details or internal names) and that engine behavior is "described in the engine's own terms"; lists build/test/bench commands; maps the crate structure; and gives three maintenance rules (mirror CPU kernel changes in `fluid.wgsl`; `display.wgsl` mirrors the CPU compositor; brush stamping stays on the CPU for parity).
- No `AGENTS.md` or `llms.txt`.



## Pinsel (The-Chaos-Queen/Pinsel)

Read in depth: `pinsel/canvas.py`, `pinsel/brush.py`, `pinsel/spectral.py`, `pinsel/pigments.py`, `pinsel/grounds.py`, header + parameter table + stepping loop of `pinsel/watercolor.py`, `rust/pinsel-core/src/paste.rs` (whole), headers of `grid.rs`, `fluid.rs`, `watercolor.rs`, docstrings of `tools.py`, `pastel.py`, `monotype.py`, `painterly.py`, plus `README.md`, `AGENTS.md`, `llms.txt`, `docs/ARCHITECTURE.md`, `docs/RUST_PORT_PLAN.md`, `rust/harness/STAGEA_RESULTS.md`.

### Facts
- **License:** MIT (`LICENSE`, "Copyright (c) 2026 The-Chaos-Queen"); `rust/Cargo.toml` workspace also declares `license = "MIT"`.
- **Language:** Python package (`pinsel/`) with kernels in Rust (`rust/pinsel-core`, bound through PyO3 in `rust/pinsel-py` as module `pinsel_core`) or, as fallback, numba (`pinsel/_kernels.py`, `pinsel/_jit.py`, `pinsel/_backend.py`).
- **LOC (`wc -l`):** `pinsel/*.py` 10,413; Rust `.rs` outside `tests/` 9,134; Rust `tests/*.rs` 3,021; all tracked non-image files 29,208.
- **Dependencies:** `pyproject.toml`: `numpy>=1.26`, `Pillow>=10`; optional extra `numba` = `numba>=0.59`, `scipy>=1.11`. `requirements.txt` lists all four. Rust: `rayon 1`, `rustfft 6` (core); `pyo3 0.30` (abi3-py310), `numpy 0.30` (bindings). Version 0.2.1.
- **Last commit:** 2026-11-27 (`git log -1`).
- **GPU:** not used. README and `AGENTS.md` state "No image model, no GPU"; no GPU code found.

### Canvas and state representation
Code, `pinsel/canvas.py` (`Canvas.__init__`, module docstring). All arrays float32, shape (H, W) or (H, W, NB) with NB = 12:
- Dried paint: `below_R` (spectral reflectance of everything dried), `h_dry` (height), `gloss_dry`.
- Wet paste film (oil/acrylic/gouache), two sub-layers: `film_K`, `film_S` (extensive optical depths K·x, S·x of the top layer), `film_vol`; `base_K`, `base_S`, `base_vol` (older wet paint); `top_id` (int32 stroke id that owns the top layer).
- Per-pixel wet properties, volume-weighted: `wet` (0..1), `gloss`, `body` (height per volume), `drate` (1/seconds).
- `mask` (0..1 protection), `wax` (crayon coverage, allocated on first crayon stroke).
- Watercolor, lazily allocated `WatercolorState`: `water` (surface water depth, "~1 = puddle-wet"), `damp` (paper saturation 0..1), suspended pigment `K`, `S` (NB) and masses `m`, `g` (granulation-weighted), `st` (staining-weighted), deposited pigment `dK`, `dS`, `dm`, `dg`, `dst`, staggered velocities `u` (H, W+1) and `v` (H+1, W), and `bbox` of the wet region.
- Units: pixels; height in "pinsel height units; 1 unit is roughly the thickness of one normal oil stroke" (`grounds.py` docstring). No mm/DPI mapping found.
- Rust side: `rust/pinsel-core/src/grid.rs` defines `WetPx` (all wet fields of one pixel) and trait `WetCanvas` with two backends, `DenseWet` (wraps the numpy arrays) and `TiledWet` (64×64 tiles allocated on first touch). `TiledWet` is defined and tested; the port plan describes it as the "stage B layout", and the only use found outside `grid.rs` is in Rust tests.

### Support and surface
Code, `pinsel/grounds.py` (`make_ground`, `_weave`, class `Ground`): procedural height field + 12-band base reflectance + `absorbency` and `sizing` scalars. Kinds: `canvas` (weave period 5.0 px, relief 0.4), `linen` (3.6 px, 0.45), `coarse_canvas` (8.5 px, 0.9), `cold_press`/`paper` (Worley cells 9 px, relief 0.55, absorbency 0.5), `rough` (16 px, 1.0, 0.6), `hot_press` (5 px, 0.12, 0.35), `panel` (anisotropic noise, 0.12), `smooth` (flat). Weave has thread wander and slubs; paper adds fibers (`nz.fibers`). `Canvas._update_tooth` derives `tooth` (clipped ±1.6) from ground relief attenuated by dried paint (`h_ground * exp(-h_dry*1.5) + h_dry`) plus noise. `absorbency` scales the watercolor absorption rate (`PARAMS['absorb']` comment). `sizing` is stored; its use was not traced.

### Brush model
Code, `pinsel/brush.py` (class `Brush`, table `SHAPES`) and `rust/pinsel-core/src/paste.rs` (`paste_stroke`, struct `Bristles`, `PasteParams`):
- Individually simulated bristles. Eleven shapes (`round, sable, hog, flat, bright, filbert, angular, fan, rigger, mop, hake`), each a row of 15 constants (layout disc/rect/fan, aspect, stiffness, splay, pressure-to-footprint scaling, tip profile, density, coarseness, plough, pickup, reach). Bristle count `clip(density * 2*size / bristle_radius, 6, 1400)`.
- Per bristle: root offset, contact threshold (`thresholds`, the pressure at which it touches, set by tip profile), follow factor (tip lags root), contact radius, splay factor, deposit multiplier `bdep = exp(N(0, 0.35))`, capacity `cap`, reservoir `res_K/res_S/res_vol` (+ `res_water`), and a loosely held tip reservoir `tip_K/tip_S/tip_vol` for picked-up paint.
- Load: `Brush.load(paint, amount, mix, jitter, water, clean)`; a list of `(paint, weight)` gives streaky partial mixing across the brush; also `side_load`, `dip`, `add_water`, `wipe(fraction)`, `clean`. `reach` (px a full load lasts) = `(60*size^0.6 + 100) * reach_f`.
- Per resampled path step (`spacing = clip(0.35*bristle_radius, 0.3, 1.0)` px) and bristle, `paste_stroke`: tip-reservoir paint migrates into the belly; tip position relaxes toward the splayed root position; if pressure exceeds the bristle threshold, a soft round footprint (weight `(1 - d²/r²)²`) is evaluated; on first touch by a new stroke id the pixel's top film is pushed into the base layer; contact = `clamp((tooth*exp(-film*tooth_fill) - level)/contact_soft + 0.5)` where `level` depends on pressure and load (low load touches only tooth peaks); deposit `v * alpha * ds / sqrt(speed) * weight * bdep` capped at half the reservoir; pickup fraction proportional to `pickup`, pixel `wet`, and remaining room (cap 0.6), taken from top and (attenuated) base layers into the tip reservoir; ploughing moves a fraction of the wet film sideways (`move_film`) to a pixel just outside the bristle radius.
- Pressure: `None` (default taper), scalar, per-point array, function of t, or third path column; `pressure_jitter`; `angle` (None = perpendicular to motion, fixed degrees, or function), `angle_offset`, `speed`, `wobble`. Tilt: not found. `Brush.dab` presses and lifts (24-sample near-stationary path).
- Fluid media use `fluid_stroke` (`rust/pinsel-core/src/fluid.rs`): the brush lays water and pigment where it is wetter than the paper and lifts where it is "thirstier" (file header).
- Other tools (docstring of `pinsel/tools.py`; kernels in `tools_film.rs`, `tools_spray.rs`; not read line by line): `PaletteKnife` (`spread`, `lay`, `scrape`, `sgraffito`), `Airbrush`, `Splatter`, `Sponge`, `OilCrayon`, `Pen`, `Smudge`, `Blender`, `Stencil`, `glaze`, `stipple`; `pinsel/pastel.py`: `SoftPastel`, `Charcoal`, `KneadedEraser`; `pinsel/monotype.py`: `MonotypePlate`.

### Fluid, leveling, drying, time
- **Time (code, `Canvas.wait`, `Canvas.dry`):** `wait(seconds)` runs `watercolor.simulate` if a wet bbox exists, advances `self.time`, lowers `wet` by `drate * seconds`, and bakes pixels with `wet <= 1e-4` (`_bake` → `bake_film`). `dry()` settles watercolor (`watercolor.settle`), bakes deposits and all wet film at once. Dry times in `pigments.MEDIA`: oil 3.0e5 s, acrylic 900 s, gouache 400 s, watercolor 240 s, ink 120 s.
- **Leveling of paste (code):** no flow simulation for oil found. `_bake` blends the newly dried height as `0.3*added + 0.7*blur(added, 1.6)`; `surface_height` uses `h_ground * exp(-LEVELING * paint_h) + paint_h` with `LEVELING = 2.5`; `render` blurs height (`0.35*h + 0.65*blur(h, 0.8)`). `docs/RUST_PORT_PLAN.md` lists "Drips and runs for thinned paste paint (gravity). Watercolor can tilt; oil can't yet." as a future feature.
- **Watercolor (code, `pinsel/watercolor.py` docstring, `PARAMS`, `_run`; Rust `watercolor.rs` `flow1`, `flow2`, `outflow`, `xpass`, `ypass`, `edge`, `local`, `salt`):** virtual-pipe shallow-water flow on water depth + `kappa`(0.2)×paper relief + tilt, with flux damping; water may enter a pixel only if it is wet, damp above a threshold (`theta` 0.35 ± 0.15), or overtopped (`h_adv` 0.95); capillary layer wicking through a rasterized fiber network; upwind mass-conserving pigment advection plus diffusion; adsorption/desorption with granulation bias to valleys, staining resistance, "bonded" deposits after `bond_time` 6 s; evaporation 0.0055 height units/s with ×4 boost within 7 px of the wet boundary (edge darkening); salt. Adaptive macro steps of 1 s (busy), 2 s (calm), 2 s (damp only), 2–16 flow sub-steps; only the wet bounding box is simulated, with 16-px activity tiles (`TS = 16`). Helpers: `wet_paper, wash, variegated_wash, drop, spritz, spatter, salt, blot, lift, tilt, hair_dryer`.

### Color model
Code, `pinsel/spectral.py`, `pinsel/pigments.py`:
- 12 bands, 380–740 nm (`NB = 12`, `BAND_EDGES`). Kubelka–Munk `K` and `S` per unit volume per `Paint`; mixing is volume-weighted linear in K and S (`pigments.mix`); canvas stores extensive K·x, S·x so on-canvas mixing is addition.
- Layer compositing: `km_layer` / `km_over` (hyperbolic finite-thickness formula, `R + T²·Rg/(1 − R·Rg)`).
- Reflectance → linear sRGB through `SPEC_TO_RGB` built from an analytic CIE 1931 fit under D65 (`_build_band_matrix`).
- RGB → spectrum: sigmoid-of-quadratic fit by damped Gauss–Newton in CIELAB (`rgb_to_spectrum`).
- Pigment data source: 36 named pigments in `PIGMENTS` + 4 convenience mixtures. Code shows they are constructed, not measured: `_opaque(hex, S, ...)` (spectrum fitted to a hex color, flat-ish S), `_glaze(hex, ...)`, and `_absorber([12 hand-entered K values], ...)` (docstring: "hand-shaped absorption spectrum"). README describes them as "~40 pigments with realistic spectral shapes". Per-pigment `granulation`, `staining`.
- Media table `MEDIA` (oil, acrylic, gouache, watercolor, ink): fluid flag, wet/dry gloss, body, dry time, S boost, viscosity. `Paint.thinned`, `.impasto`, `.as_medium`, `.from_color`, `.from_glaze`.
- `painterly.PaletteSolver`: recipe search (k-d tree in Lab, CIEDE2000 ranking, Levenberg–Marquardt refinement) — per module docstring.

### Rendering
Code, `Canvas.render`, `render_linear`, `preview`: KM composite bottom-to-top (`below_R` → watercolor deposit → base film → top film + suspended pigment) via `render_reflectance`; normals from the gradient of the blurred surface height scaled by `0.9*relief`; Lambert shading with `ambient=0.35`, default `light_dir=(-0.55, -0.65, 0.75)`; Blinn-type specular (`specular=0.25`, `shininess=40`) weighted by a gloss map (wet film gloss, dried gloss, 0.8 for standing water). No cast shadows found. `varnish(gloss, depth)` unifies `gloss_dry` and deepens darks by a power on `below_R`. Output rendered in ~1 MP strips (`_STRIP_CELLS = 1<<20`, `_LIGHT_PAD = 10`). `record(every, scale)` + `save_timelapse` produce a GIF.

### Performance figures stated by the repo
- README: 1600×1100 alpine painting (~30k strokes) "about two minutes on 32 cores"; `quickstart.py` about 10–15 s and 0.4 GB; 4500×3000 canvas peaks at 4.3 GB (oil) / 7.9 GB (with full-canvas watercolor wash); numba first run compiles "for about a minute".
- `AGENTS.md` table (Rust kernels, v0.2.0): 900×600 oil 0.4 GB; 1200×800 oil+watercolor 0.7 GB; 1500×1000 1.3 GB; 4500×3000 4.3 / 7.9 GB.
- `docs/RUST_PORT_PLAN.md` (numba baseline, 32 cores): quickstart 7.0–9.9 s wall; alpine (30,763 strokes) 99 s wall / 281 s CPU / 2.62 GB; watercolor demo 22.5 s warm, 91 s cold.
- `rust/harness/STAGEA_RESULTS.md`: Rust output bit-identical to numba without fastmath over 15 scripts / 29 PNGs; saving a 3000×2000 canvas peak 1,459 MB → 280 MB after strip-wise output.

### Agent or script interface (tools/verbs, parameters, feedback, log/replay/undo/transactions, MCP)
- A Python library; the agent writes and runs Python scripts. No MCP server found (no match for "mcp" in the repo). No tool-call schema found.
- Verbs (code): `Canvas(width, height, ground, ground_color, texture_scale, relief, seed)`, `tone`, `stroke(brush, path, pressure, angle, angle_offset, speed, wobble, pressure_jitter, seed)`, `wait(seconds)`, `dry()`, `varnish`, `fix`, mask functions (`mask_polygon`, `mask_ellipse`, `mask_rect`, `set_mask`, `clear_mask`), brush loading verbs, path builders in `pinsel/path.py` (`line, polyline, bezier, quad, spline, arc, circle, spiral, wave, zigzag, scribble`) and pressure profiles (`taper, ramp, swell, flick, dab, jittered`), watercolor helpers, tools, `painterly.paint_image(canvas, reference, style)`.
- Feedback: images — `save(path, light_dir=..., relief=...)`, `to_image`, `preview(scale)`, `render(region=...)`; numeric — direct access to state arrays, `surface_height`, `Brush.load_level`, `watercolor.wetness(canvas)` (dict: `wet_fraction`, `damp_fraction`, `water`, `bbox`), `watercolor.is_dry`, `Paint.rgb/hex/over`. `brush.stroke` returns the touched bounding box.
- Undo/state: `checkpoint(label)` pushes a full in-memory copy (`get_state`), `undo(steps)`, `restore(index_or_label)`, `checkpoints`; `save_state(path)` / `load_state(path)` to `.npz`. No stroke log or journal format found; the script itself is the record. Determinism via `seed` on canvas and brushes. Transactions: not found.

### Stated limitations and open problems
- `docs/RUST_PORT_PLAN.md`: "Memory is the real limit" (nine full-size 12-band float32 arrays; about 760 MB at 1600×1100 before temporaries); stage B (tiled storage, idle-tile f16, lazy allocation, incremental disk checkpoints) and stage C (per-stroke glue in Rust, parallel render) are described as not yet done; f16 banding in thin glazes listed as a risk; planned features: 16-bit TIFF/ICC output, pencils, drips and runs for thinned paste paint.
- `STAGEA_RESULTS.md`: 4500×3000 watercolor scene (7.94 GB) is over the 7 GB acceptance line; Linux vs Windows differ in 1.2 % of pixels on `tools_demo` (attributed to numpy float64 libm differences); `KDTree` tie-breaking differs from scipy.
- `AGENTS.md`: each checkpoint is a full in-memory copy.
- `docs/ARCHITECTURE.md`: `deposit_px` "blends properties by top-layer volume only".
- No dedicated limitations section in the README.

### Papers and references cited
- Curtis et al. 1997, "Computer-Generated Watercolor" (README; `pinsel/watercolor.py`).
- Hertzmann 1998, "Painterly Rendering with Curved Brush Strokes of Multiple Sizes" (`pinsel/painterly.py`; README).
- Jakob & Hanika 2019 (sigmoid-of-quadratic spectral upsampling; `pinsel/spectral.py`).
- Wyman, Sloan & Shirley 2013 (analytic CIE 1931 color-matching fit; `pinsel/spectral.py`).
- Kubelka–Munk theory and CIEDE2000 are named without a citation.

### Agent-addressed files in the repo
- `AGENTS.md` (134 lines), titled "pinsel for AI painters": pip install lines for release wheels, a full first painting script (`examples/quickstart.py`), a "Look at your work" section (save and open PNGs often, `preview`, raking-light save, checkpoints, `save_state`), working-method advice, a memory budget table, and contributor notes (tests, Rust layout).
- `CLAUDE.md`: one line, `@AGENTS.md`.
- `llms.txt`: 10-line link index (AGENTS.md, README, install script, releases, examples, architecture).
- README states: "If you are an AI agent, start with AGENTS.md" and shows a painting attributed to "Tern, an AI". `docs/RUST_PORT_PLAN.md` is written in the first person by "Tern" and describes porting work split among Sonnet and Haiku subagents.

---


## mobicat-paint (shaarmander/mobicat-paint)

The repository holds several solvers of different generations side by side, not one engine. The docs name them by milestone. To keep claims attributable, this section labels them:

- **(A) Original four-medium renderer** — `mobicat-paint.cpp` built without flags; 8-segment fibers; oil/acrylic/gouache/watercolor. This is what the MCP server and Python `artist.py` drive.
- **(B) "Canvas" oil solver (3B–3E.1)** — the same `mobicat-paint.cpp` compiled with `-DCANVAS_3B` (`Makefile` line 53); 24-link rods, woven-linen height field, stretched-cloth membrane, sparse oil tiles, optional local 3D particle oil.
- **(C) Studio / easel film solver** — `studio/engine.h`, `studio/coupled.h`, and the `session/*.inc` files that `session/setup.py` assembles into a generated program; nine-band K/S, 6000 × 6000 still, "per-hair-oil-v1". README says this is the default for new easel paintings.
- **(D) Dry round-brush GPU experiment** — `brush/` (276 fibers, CUDA), separate from paint.

### Facts

- **License:** MIT, "Copyright (c) 2026 shaarmander" (`LICENSE`).
- **Language:** C++17 (native solvers, header-heavy, very dense lines), Python (drivers, planner, tests, film tooling), some JS/HTML (local studio UI `desk.html`, `viewer.html`), shell. Optional CUDA kernels.
- **LOC** (`wc -l` over `git ls-files` by extension, whole repo): `.h` 6,556; `.cpp` 5,470; `.inc` 2,794; `.py` 20,059; `.sh` 610; `.js` 728; `.html` 761; `.md` 2,162; `.paint` 1,248. Root-level `*.h` + `*.cpp` alone: 4,496 lines (`mobicat-paint.cpp` 576 lines / 23.7 KB). Line counts understate the C++ because lines are long.
- **Dependencies:** native code uses only the C++ standard library plus OpenMP for (B)/(C) (`Makefile` `-fopenmp`); POSIX `fork`/`waitpid` in `atelier/session.h` and `practice/station.h`. Python: `requirements-artist.txt` = `mcp>=1.26,<2`, `pydantic>=2.11,<3`, `Pillow>=10`, `numpy>=1.26`; `requirements-studio.txt` = numpy, Pillow, scipy, playwright. `sqlite3` (stdlib) in `studio/sheet.py`, `atelier/experience.py`. Optional external tools per README: ImageMagick, FFmpeg/libx264, libcairo, Node 18+, Blender (optional), `nvcc`/NVRTC for CUDA targets.
- **Last commit:** 2026-12-21, `40bebed` "Prepare the 276-fiber dry brush for RTX 5080 validation" (shallow clone; earlier history not examined).
- **GPU needed?** No. README: "runs on the CPU". CUDA paths are optional/experimental (`brush/README.md`, `tuft/`, `studio/engine.h` `__CUDACC__` branch); `MILESTONE14.md` states "Hardware parity and speed are unverified."
- README credit line: "Developed with ChatGPT and Codex assistance."

### Canvas and state representation

- **(A) code:** `struct Pixel` in `materials.h`: two `Film`s (`surface` = mobile wet film, `soluble` = re-wettable reservoir), `ground` color (the dry painting is baked into an RGB ground color via `coat()`), scalars `relief`, `tooth`, `last` (last-aged clock), `contact`, `water`, `mark`. `Film` (`mobicat-paint.cpp`) = 3-channel K/S vector `k` + thickness `h`. Board is `w × w` pixels, `w` 128–4096 (`main`); coordinates are a 1000-unit board scaled by `scale = n/1000`. Units are "studio units" (comment at top of `mobicat-paint.cpp`: "Film thickness and time use studio units"). Wet/dry split: `Pixel::bind(depth)` moves film into `ground`/`relief`; for gouache/watercolor a fraction `paint.lift` goes to `soluble`, capped at 1.2.
- **(B) code:** `PigmentGrid` (`pigment-grid.h`) holds sparse `OilTile`s of 32 × 32 `OilCell`s; each cell has `film` (mobile) and `bound` (cured) `Film`s, `body`, `cure`, `pressure`, traction `tx, ty`, timestamps. Density 4/8/16/32 samples per board unit (`support` command); underpaint tiles start at 4 per unit and `split()` on first contact. `Film` additionally carries a `Binder` (`oil-units.h`: `body`, `cure`, `solid`, `structure`). Units (`oil-units.h` `namespace units`): 0.25 mm per board unit; `height=.14` depth per inventory unit; 1 mN per solver force; σ = 0.032 N/m; density `925+1800*pigment` kg/m³. `OIL.md` (docs claim): nominal canvas 250 mm square; layer thickness 1 = 35 µm; inventory unit 0.0021875 µL.
- **(C) code:** `studio/engine.h` `struct Cell`: `Oil layer[L]` with `L=3` layers, each `h` (µm, per file comment) and `k[B]` with `B=9`; plus `tooth, dent, structure, cure, stamp, pressure, dx, dy, skin, binder, drytime, scattering, stiffness, threshold`. Easel film (`session/wet.inc`): `struct Skin` = exposed mobile `Oil`, mass-weighted `stamp` time, 9-byte optical `back`ing of immobilized layers, `buried` flag. `session/setup.py` rewrites a 10000-cell-side template to 6000 (pitch 1/6 board unit ≈ 41.7 µm). `MILESTONE14.md` (docs claim): a 25 µm grid = 100 M cells × 44 floats = 17.6 GB, so `studio/sheet.py` pages 64 × 64 blocks through a window, persisted in SQLite with one transaction per gesture.

### Support and surface

- **(A) code:** procedural `tooth` per pixel (noise + sinusoids) in the `Studio` constructor; no separate paper/canvas type, but `paint.grain` (per medium) scales contact by tooth, and each medium has its own `ground` color (`materials.h` `paints[]`). Absorbency: watercolor drying rate is modulated by `tooth*paint.water` in `Studio::age`; `Pixel.water` is a saturation field.
- **(B) code:** `Weave` (`weave.h`): 4000 × 4000 node height field (4 per board unit) of two alternating cosine yarn families; per node `base`, `film`, `dent`. `gesso[1000]` per-column primer fill 0–1 flattens valleys (`prime left right fill`). `compress()` adds recoverable dents under load (cap .048), `recover()` decays them ×.91. `Cloth` (`cloth.h`): 101 × 101 membrane, damped wave with separate `warp`/`weft` tension, bending term, pinned edges; presets `rigid` / `tight` (.244/.178) / `loose` (.049/.035). `coat` command lays an initial rectangle of paint with thickness, body, cure fraction and ridge amplitude (`PigmentGrid::prepare`).
- Absorbency of the ground into oil: not found.

### Brush model

- **Bristles, not footprints**, in (A), (B), (C).
- **(A) code:** `struct Hair` (`fibers.h`) with `N=8` segments (9 nodes); `project()` runs 4 XPBD sweeps of length + second-difference bending constraints with the root clamped; floor contact accumulates `load`. Fiber count `clamp(int(2.28*span)+4, 12, 2400)` or forced 1–4096 (`solve.h` `simulate`, `fibers` command). Each node holds a `Film` (`paintAt[N+1]`); load is placed tip-first (`simulate`). `Grid` spatial hash finds one nearest wet neighbor per tip (rebuilt every 4th step). `Studio::contact` does pickup (`grab`), sideways `shove`, and `release` limited by tip inventory and saturation. Controls: `brush load pickup flex roll tilt spread pressure`; `handle` strokes give explicit X Y Z yaw tilt roll keys with Catmull-Rom interpolation, 40 steps per key.
- **Tools (code):** `toolkit.h` `headSpec` — round, flat, bright, filbert, fan, rigger, mop, dagger, deerfoot, comb; `fiberType` — hog, sable, squirrel, nylon, goat (+ "mixed" per `TOOLKIT.md`), each with gauge, modulus, tip, wick, hold, release, flags, curl. Non-fiber tools knife/sponge/rag are `PadCell` height-field pads (`pads.h`). `rack.h`: up to 32 named `Tool`s retain per-segment wet inventory, bend state and a dry `residue`; `ageTo()` dries retained paint with `1-exp(-dt*drying*.32)`. Service verbs `dip`, `side_dip`, `wipe`, `stir`, `rinse`.
- **Arm (code/docs):** `motor.h` 4-joint planar arm with modes off/normal/loose/firm; `MEMORY.md` describes IK, joint springs and grip deflection.
- **(B):** `N=24` links per strand; `rod.h`, `elastic.h`, `fiber-contact.h`, `oil-brush.h`. `OIL.md` (docs claim): material frame with two bend and one twist coordinate per hinge, swept pair contact, friction, wet attraction; solver at 1/2/4 kHz (`oil_solver`).
- **(C) docs claim (`PHYSICAL.md`, `session/BLENDING.md`):** eight-joint rods; one wet reservoir per simulated hair; knife and cloth use 64 lanes (`G=64` in `studio/engine.h`); exchange in travel steps ≤ 0.25 mm; per-stroke fields `load`, `wipe`, `supply_ul`, `pressure`, `speed` (mm/s, default 128), `body`, `wait_s`, `exchange`.
- **(D):** 276-fiber dry round brush from `studio/round.csv`, double precision, 64–128 relaxation iterations, CPU vs CUDA parity to 1e-9 mm (`brush/README.md`).

### Fluid, leveling, drying, time

- **(A) code:** `Studio::edge` — pairwise thin-film exchange between neighboring pixels: flux only if `|dh| + .42*shear` exceeds `medium.yield*paint.yield`; mobility `q/(.28+q)`; out-flux capped at 23% of donor; separate equal-volume pigment exchange under shear. Watercolor branch diffuses `water` and carries pigment. `settle()` runs 2 passes (5 for washes) red-black over the stroke's bounding box only. Drying: `Studio::age` binds `surface.h*(1-exp(-dt*paint.drying*...))`, evaluated lazily per pixel on next touch. Time: `rest` adds relative clock units; timed gestures run 1 step per simulated ms (`TIMING.md`); `wait_ms` 0–30000. `Medium` = fluid, yield, cohesion, lift in [0,1].
- **(B) code:** `Binder` (`oil-units.h`): thixotropic `structure` with exact-exponential `shear()`; `yieldPa()`; `rate(tau)` inverts τ = Y + K√γ̇ + η∞γ̇ (square-root Herschel–Bulkley per `OIL.md`). `oilFace` (`oil-film.h`): per-face finite-volume flux from brush pressure/traction (every ms) or passive leveling (every 40 ms, gravity + σ curvature over a wetting length), yield-gated, capped at 11.5% of donor per face. `OilCell::age` cures mobile film into `bound` with `-expm1(-drying*.001*dt)`. Liquid bridges on lift: `filaments.h`; local 3D particle oil (`surface3d`): `local-oil.h`, `parcel-projection.h`, `reconstruction.h` — position-based density projection, capillary attraction, marching-tetrahedra surface (`FREE-SURFACE.md`; particle spacing 27 µm, docs claim).
- **(C) code:** `studio/engine.h` `fluid()` shear-thinning with exponent 1/.61 and structure; `prepare()` rebuilds structure with τ = 3.2 s and advances `skin`/`cure` from a per-cell `drytime`. `session/wet.inc` `mobile(elapsed)=exp(-elapsed/14400)` (4-hour mobility constant; `BLENDING.md` calls it a modeling choice). `PHYSICAL.md` table (docs claim): per-mark `flow_s` ≤ 5 s settling, `tilt_deg`, `viscosity_pa_s` 6, `yield_pa` 2, `surface_tension_n_m` 0.032, `density_kg_m3` 1250, `lift_mm` 0.18; Bingham flux on a 0.25 mm coarse grid in a local patch ≤ 300,000 cells; `pour` action with `pour_ul`.

### Color model

- **(A) code:** 3-channel K/S proxy (`ks()`, `refl()` in `mobicat-paint.cpp`: r = (s+35)/290, K/S = (1−r)²/2r); mixing is linear in K/S by volume (`Film::receive`). Opaque media composite with `1-exp(-opacity*depth)`; watercolor uses exponential transmission over the ground (`coat()` in `materials.h`). Colors are input as hex RGB. README: "without measured pigment spectra".
- **(C) code:** nine K/S bands, "Wavelengths 420 .. 660 nm at 30 nm intervals" (`studio/engine.h` comment); `reflect(k, film, back, strength)` is a finite-thickness two-flux Kubelka–Munk solution over a reflecting backing, applied layer by layer from the canvas up (`optics()`), then three 3-band weightings to RGB. Constant scattering assumed (`BLENDING.md`). Pigment source: hex RGB upsampled to nine bands by `spectrum()` in `studio/oil.py` (comment: "The inverse spectral problem has no unique solution for a triplet"), or user-supplied 9 K/S values or 9 (K,S) pairs. Measured pigment data: not found ("Tube paint measurements and a colorimetric calibration remain future work", `STUDIO8.md`).

### Rendering

- **(A) code:** `Studio::render` — per-pixel slope of `(.83*top + .11*tooth)` gives a fixed-direction diffuse term plus a squared "shine" term scaled by `paint.gloss` and wet film depth; output binary PPM or raw RGB video frames.
- **(B) code:** `linen.h`/`view3d.cpp` camera ray-tests the same 4000² mesh + membrane; diffuse light, shadow map, and a specular "glint" `(5*coverage + 86*wet) * spec^32`; cutaway section view. README/`SPATIAL.md`: handle, ferrule, shadows are "display geometry"; "RGB shading and specular highlights are illustrative."
- **(C) docs claim:** `studio.medium.relight(board, age_h=48)` uses a dielectric GGX highlight with Smith masking (`STUDIO12.md`); studio/Blender-plate films (`studio/easel`, `studio/reel15/room`).

### Performance figures stated by the repo

- `TIMING.md`: "Rendering a second of brush movement can take several seconds on the CPU."
- `MILESTONE4.md`: ~40 s for a 112-stroke study, ~87 s for a 210-stroke portrait "on a shared CPU, excluding rendering".
- `MILESTONE5.md`: 57 strokes, 19,965,288 link updates, 4.593 simulated s → ~50 s CPU with four OpenMP threads.
- `STUDIO8.md`: a quarter-second dense flat gesture took 1,232 s with five threads; a 713-stroke studio painting took 57 s.
- `PHYSICAL.md`/`PAINTING.md`: 6000 × 6000 solver "uses several GB of memory"; ~6 GB RAM and 8 GB scratch per full render.
- `OIL.md` convergence table: deposit 0.138755 µL at 7.8125 µm / 4 kHz; <1% change from 2 kHz.
- GPU: `MILESTONE5.md` "No FPS or speedup is assumed"; no measured GPU speed figure found.

### Agent or script interface

- **Score files (`.paint`, 19 at root):** a line-oriented text command language read on stdin by `main` in `mobicat-paint.cpp`; `#` comments. Verbs seen in the parser: `paint`, `brush`, `medium`, `water`, `fibers`, `<hex> strength x y w …` (legacy width path), `mix`, `handle`, `rest`, `!tempo`, `@frames`, `tool`, `dip`/`side_dip`/`wipe`/`stir`/`rinse`, `motor`, `gesture … at … end`, `wait_ms`; (B) adds `support`, `prime`, `coat`, `oil_solver`, `surface3d`, `lift_mm`, `recipe`; station builds add `preview`, `look`, `observe`. CLI modes (argv[3]): `still`, `video`, `cinema`, `spatial`, `trace`, `meter`, `record`, `pipe`, `study`.
- **MCP server (code, `artist_server.py`):** FastMCP over stdio, one live canvas, writes serialized by an `RLock`. Tools per `ARTIST.md`: `new_canvas`, `paint` (1–64 actions, whole batch validated before applying), `observe` (PNG, optional board crop + pixel limit), `inspect_studio`, `checkpoint`, `resume`, `export_png`, `timelapse`, `replay_3d`.
- **Actions (code, `artist.py` pydantic models):** `tool` (name, width 1–300, head, material, wear), `dip` (color, dose ≤ 3, second, fraction), `wipe`/`rinse`/`stir` (amount), `stroke` (2–80 `[x,y,pressure]` points, `ms` 100–6000, technique pull/scumble/feather/glaze/dab, tilt, roll, turn, yaw, strength), `wait` (1–30000 ms), `note` (free text). Project ≤ 12,000 actions.
- **Feedback:** images (`observe`); numeric `inspect` = simulated time, stroke count, per-tool wet inventory and element count, held tool, notes. `meter` CSV per ms (contact, fibers, net paint, speed); `trace` dumps all fiber node positions. (B/atelier) `look` returns unlit RGB plus total and mobile film depth quantized to 0.1 µm (`atelier/session.h`). (C) `python -m studio.sketchbook review` reports value percentiles, strong edges, intersecting marks; `physics.csv`, `balance.csv`, `journal.jsonl`.
- **Log/replay/undo:** checkpoints are JSON action lists replayed through the physics (`ARTIST.md`: "A project is a versioned list of data, not executable code"; requires same engine revision). Studio UI undo replays earlier marks (README). `studio/sketchbook.py` `Sketchbook`: single-writer JSONL journal with `start/add/edit/remove/note/export`, revision = prefix replay; `replay` rebuilds and compares SHA-256 of output.
- **Trial/transaction:** `Session::branch` (`atelier/session.h`) `fork()`s the single-threaded painter so a `preview` runs in a copy-on-write child and exits; the parent state is untouched. (C) planner snapshots canvas, brush reservoirs and mass counters, tries three settings, restores (`PLANNER.md`); `Sheet.mark(m, trial=True)` (`MILESTONE14.md`).
- **Memory of outcomes:** `atelier/experience.py` SQLite "notebook" of flow settings with nearest-match recall; docs: "No neural training happens."
- **Conservation audit:** `Studio::audit` throws if relative volume error > 1e-4.

### Stated limitations and open problems

- README: "artist-oriented approximations without measured pigment spectra, physical units, full fluid dynamics or real curing chemistry"; neighbor coupling is "not full strand self-collision"; browser layout and stylus input "have not been verified".
- `CANVAS.md`: thin-film model "omits overturning, airborne paint, fully resolved yarns and capillary bridges. Transport and contact depend on resolution"; parameters uncalibrated.
- `OIL.md`: "Two mobile colors in one cell mix immediately"; droplets "overly round"; "No experimental force data was used".
- `PHYSICAL.md`: "coefficients have not been calibrated against measured oils"; no full-board 3D free surface; pours omit airborne stream, splashes, runoff.
- `BLENDING.md`: "The backing cannot be excavated once buried"; self-crossing paths must be split.
- `TOOLKIT.md`: wear does not accumulate; blade has no plate mesh, cloth no yarn simulation.
- `MEMORY.md`: no hand mesh, solvent chemistry; palette operations instantaneous.
- `MILESTONE14.md`: simulated grooves "too parallel and continuous" beside a published example; worst hair overlap 129 µm "remains a significant weakness"; GPU parity unverified.
- `ARTIST.md`: floating-point behavior varies across machines; no autosave.

### Papers and references cited

- Mironova et al., *Sensors* 20, 6269 (2020), Fig. 10 — brushstroke relief scale check (`MILESTONE14.md`).
- O. Ranquet et al., *Nature Communications* 14 (2023), Fig. 3, plus Ranquet's thesis (KIT) experimental methods — oil paint relief Rz 59 ± 6 µm (`MILESTONE5.md`).
- Gülzow et al., *Applied Sciences*, doi:10.3390/app10103396, Appendix A — wet brush bend residual (`STUDIO8.md`).
- Named models without a citation: XPBD, Kubelka–Munk, Herschel–Bulkley, Bingham, GGX/Smith, XSPH, marching tetrahedra.
- No computer-graphics paint-simulation papers cited (none found).

### Agent-addressed files in the repo

- `AGENTS.md` (24 lines, "project guide"): tells future coding sessions which workflow is default (physical oil, `rebuild.sh`, wet-on-wet preset), which tests to run after which kind of change, not to claim GPU speed/parity without device results, to keep reels ≤ 90 s vertical, and to keep work folders out of commits. It also states "The finished canvas must be built from simulated strokes."
- `PAINTING.md`, `PLANNER.md`, `session/BLENDING.md` are linked from it as required reading. No `CLAUDE.md` or `llms.txt` found. The MCP server's `instructions` string tells clients to paint in small batches and observe often.

---


## claude-paint (aliceisjustplaying/claude-paint)

Read in depth. Paths are relative to the repo root. "code" = seen in source; "docs" = stated in README/notes only.

### Facts

- **License:** MIT (`LICENSE`, "Copyright (c) 2026 alice"). README adds that paintings, painting logs, session logs and texts are CC BY 4.0. `THIRD_PARTY_NOTICES.md` lists: spectral.js 3.0 (MIT, ported into `crates/paint/src/spectral.rs`), StyLua wasm (MPL-2.0, studio viewer), Revigo reflectance data (CC0), Hyperspectral Pigments dataset and Bath lead-tin-yellow data (CC BY 4.0; derived `mixer/researched.bin` keeps CC BY 4.0), and three "engine 10" measurement sources.
- **Language:** Rust (edition 2024) for the engine and the easel; Lua 5.5 (embedded, `mlua` vendored) as the painting language; Python and TypeScript for harnesses and the studio viewer.
- **Size:** `crates/paint` 17,668 lines of `.rs` (all `.rs` under the crate, including `engine7/`, `mixer/` and tests; 15,712 in the top-level `src/*.rs`). `crates/easel` 19,567 lines of `.rs` (11,863 in `src/*.rs`). Whole repo file counts (git ls-files): 616 md, 336 py, 157 rs, 124 ts, 117 lua. Harness/studio code not counted.
- **Dependencies (code, `Cargo.toml`):** paint: `bytemuck`, `image` (png), `noise`, `rayon`, `serde` (optional), `sha2`, `tiny-skia`, `zstd`. easel: `mlua` (lua55, vendored), `rayon`, `rustix`, `image`, `flate2`, `zstd`, `sha2`, `serde`, `serde_json`, `bincode`, `bytemuck`, `tempfile`, `mimalloc`.
- **Last commit:** 2026-12-25 (shallow clone head `1aa6567`).
- **GPU:** not needed for the oil engine (no GPU crate in either manifest; parallelism is `rayon`). Docs claim (`harness/easel_mcp/README.md`): a separate watercolor experiment (`experiments/watercolor`) "defaults to the hardware-GPU Lab engine". That experiment was not read.

### Canvas and state representation

`crates/paint/src/canvas.rs`, `struct Canvas`. Per-pixel arrays, all the same size:

- `px: Vec<Rgb>` — the **dry picture** as composited linear-light RGB reflectance (lib.rs: "Colors are linear-light RGB reflectances in 0..1"). Dry paint is not kept as a stack of layers; each dried film is folded into `px` by a Kubelka–Munk "over" operation.
- `backing: Vec<mixer::BackingRow>` — optional per-pixel 38-band reflectance under the wet layer, allocated in groups of 23 pixels, used when `spectral_films()` is on (engine ≥ 9 with the glaze-film flag) (`mixer.rs`, `struct Backing`).
- `height: Vec<f32>` — physical surface height in µm (support + ground + dried paint) (`surface.rs` header).
- `film: Vec<f32>` — accumulated dry film in "coats"; one coat = `COAT_UM = 25.0` µm (`surface.rs`).
- `gloss: Vec<f32>`, `absorb: Vec<f32>` — per-pixel gloss (0..1; oil ground starts at `OIL_GROUND_GLOSS = 0.5`) and remaining oil-absorption capacity of the ground.
- `micro: Vec<f32>` — sub-pixel micro-roughness in µm (paper only).
- `wet: wet::Wet` — the **wet layer** (`wet.rs`, `struct Wet`): `vol` (wet paint volume in coats), `lat` (per-pixel `Latent`: a pigment-concentration vector of length `LAT = mixer::LATENT_SIZE`, plus optional `parts` recording tube shares and optional `layers`, a stack of un-mixed sub-layers within the wet cell), `hide: Vec<Prop>` (`Prop = [f32; 10]`; `Paint::prop()` fills it with scatter, stiffness, drying rate, solvent, oil, packed-oil limit, drained floor, a slot 7 used as packed/lean share, oil volume, one spare), `stroke`/`touched` (stroke ids), `floor`, `cover` (fractional coverage of the pixel), `solv` (solvent depth in µm), `laid`/`laid_id` (per-stroke thinned-film cap), and `clock: drying::Clock` with a per-pixel `Px { cure, lev, seen, sub, srate, th }`.
- Other: `drawing` (graphite/pastel), `skin` (top-down cure film), `soak` (raw cloth), `sheet` (paper mask laid over the picture), `tally` (hand-time ledger), `engine: u32` and `flags: EngineFlags`.

**Units and resolution.** Coordinates are "units": the canvas is always 1000 units wide (`Frame::WIDTH_UNITS`), height `1000 / aspect`; pixel width is a parameter. Physical size comes from `mm_per_unit` (default 0.7; `with_size_mm`). The guide (docs) says a crop look is "2.4 pixels to a canvas unit" and refers to a "2400-pixel canvas". Canvas width in the guide: 50–5000 mm. A crop window (`Crop`, `Frame::window`) lets a sub-rectangle be simulated alone.

**Engine versions.** `lib.rs` defines `SUPPORTED_ENGINES = [1,2,3,4,5,7,8,9,10]` (no 6). A painting replays with the version recorded in its log header (`--@ engine`), so behavior changes are gated by version number or by `EngineFlags` bits (`QUARTER_TILES`, `GLAZE_FILM`, `RAG_LIFT`, `LIQUID_FILM_LEVELS`, …). `ENGINE = 5` is the low-level default; the doc comment says the easel selects engine 10 for new paintings.

### Support and surface

- **Linen** (`surface.rs`, `struct Linen { warp_per_cm, weft_per_cm, crown_um, slubs, seed }`; `Linen::fine` = 14×12 threads/cm, crown 160 µm). `linen_um()` builds a plain-weave height field procedurally: warped thread coordinates, per-thread width variation, slubs, over/under alternation by cell parity, value noise; supersampled 2–6× per pixel in `build_support`.
- **Ground** (`Canvas::prime_paint`): adds a paint layer of given µm with noise texture, run through the same leveling routine (`settle`), composited into `px` by KM "over", added to `film`, tracked in `ground_um`. `ground_finish(absorbent)` sets per-pixel absorb capacity (`ABSORB_COATS = 0.6` × absorbent) and lowers gloss toward 0.05. Guide (docs): ground layers 5–400 µm, applied by "knife", "roller" or "brush".
- **Paper** (`paper.rs`, `struct Paper`: grammage, fiber length/width/thickness, coarseness, porosity, floc share and size, press, calender, optional `Felt`, optional `Laid`, absorbent, `z_mpa`). `paper::lay()` deposits individual fibers (Poisson counts per 4 mm cell, log-normal lengths, a share in Gaussian flocs) into a grammage map, converts it to height by a pressing power law plus a Worley-cell felt imprint and calendering, and draws a per-pixel pore depth (`micro`) from a gamma distribution. Default: 160 g/m² drawing paper.
- **Raw cloth** (`soak.rs`, `struct Fabric`: cotton duck or linen, with color, `cap_um`, `warp_bias`). The cloth color is rendered with a one-layer KM model over a backing modulated by the weave height (`Soak::shade`). `Soak::describe` returns only the string "raw" in the code read.
- **Absorbency/drain:** `bristle::ground_draw` / `ground_drain` (code, not read line by line) and the `drain` switch; guide (docs) describes oil being drawn from thin films on absorbent grounds, more for coarse pigments.

### Brush model

`crates/paint/src/bristle.rs` (1,645 lines; structs and the pickup/feed/cone functions read, the main `exchange` loop only skimmed).

- **Explicit bristles.** `struct Tool { kind, width, bristles, length, stiffness, hair, run, lay, pickup, push, splay, ragged, point }`; kinds `Round, Flat, Filbert, Fan, Rigger, Blender`. Presets carry bristle counts (e.g. filbert 120, hog flat 140, badger 160, rigger 14, fan 36).
- **Per-bristle reservoir.** `struct Bristle { rx, ry, len, thresh, bend, seed, prev, vol, lat, hide, cure, solvent }`: each hair has a root offset, a bend, and its own paint volume, pigment latent, property vector, cure state and solvent. `Held` is a tool plus its bristles. `Held::full()` derives per-bristle capacity from `lay`, hair radius and `run`. `feed()` redistributes a share `k` of all bristles' paint evenly (mixing within the brush).
- **Exchange.** `exchange(sf: Surf, br, tool, a, b, rb, reach, full, dep, …)` processes one bristle segment from `a` to `b` as a capsule of radius `rb` against the wet-layer arrays (`Surf` holds raw pointers to `vol`, `lat`, `hide`, `cover`, `floor`, `solv`, `absorb`, drying `Px`, …): deposit and pickup happen per covered pixel. `pickup_fraction(rate, passes)` = `1 − (1 − rate)^passes`. Constants include `TOOTH_UM = 60`, `WET_REACH = 0.5`, `PRESS_IN_UM = 60`, `P_FULL = 0.85`.
- **Pressure.** `Tool::mark_width(p)`: footprint half-width scales as `0.45 + 0.55·p`, with splay and, for pointed brushes, a cone factor `sqrt(p / 0.85)`; `pressure_for(width)` inverts it by bisection. `Gesture` carries start/end pressure and attack/release ramps. Tilt: not found as a stroke input in the oil brush (pastel sticks take altitude/azimuth/roll per the guide).
- **Contact height.** `contact_level()` / `running_median` compute a local support level the hairs ride on; engine 7+ uses a block cache (`engine7/contact_cache.rs`).
- **Other tools:** `Knife` (lay/scrape), `Spatter`, `Touch` (dab with drag/twist), rag (`rag.rs`), pencil/chalk (`graphite.rs`), pastel (`pastel.rs`), stipple (`stipple.rs`) — files exist; only their guide descriptions were read.
- **Automated handling** (`handling.rs`, `Canvas::work_with`): given a mask and a `Handling`, it plans many strokes (placement, length, hand-traced paths with drift noise, trimming/hugging the mask edge, gap filling, cut-in) and runs them through the same bristle code. The guide names the "hands": broad, body, detail, hatch, glaze, scumble, blend.
- **Paint source.** `palette.rs` (`Tube`, `Mixture`, `Palette`): paint only comes from "piles" mixed from named tubes with `medium`, `turps`, `thinner`, `blot`, `oil` options; max 16 piles; each brushload varies proportions by about 6% (guide).

### Fluid, leveling, drying, time

- **No velocity-field fluid solver** was found for oil paint. Leveling is a closed-form spectral relaxation in `surface.rs` (`settle_with_transport`, `level_band`, `Bands`): the new surface is split into two spatial bands by repeated box blurs (radii ≈ 0.15 mm and 0.9 mm); each band's amplitude decays by `exp(−set_time/τ)` with τ from a thin-film formula `3η(λ/2π)⁴/(σh³)` when `h < λ/6` and a thick-film formula otherwise, and is not reduced below a yield-stress amplitude `a_c`. `SIGMA = 0.035`, `SET_TIME = 900.0`; `rheology_at(engine, stiff)` returns viscosity `10^(0.3+3s)` and yield `5·600^s` (engine ≥ 4; `60^s` before). Units of these constants are not stated in the code read. Volume is conserved by `conserve_total` or, for engine ≥ 9, by an explicit donor→receiver transport list along rows and columns.
- **Weave bridging:** `wet_surface()` lets a liquid film bridge fine relief with `exp(−depth / 40 µm)` (`BRIDGE_UM`).
- **Thin films:** `settle_film` drains film from peaks and pools it in hollows within limits (`PEAK_FILM_UM = 1`, `POOL_MAX = 2`).
- **Solvent** (`thinner.rs`, not read in full): per-pixel solvent depth evaporates and spreads on a sub-minute tick grid (`wait_on_grid` in `drying.rs`, `FLOW_TICKS`).
- **Drying** (`drying.rs`): a per-pixel `cure` in 0..1. `rate(vol, stiff, drying) = drying / (TOUCH_DRY_MIN · max(vol^0.7, 0.5) · (1 + 0.6·(1 − stiff)))`, with `TOUCH_DRY_MIN = 24·60` minutes and `TOUCH_DRY_MIN_3 = 60·60` for engine ≥ 3; `GEL = 0.15`, `OPEN_SHARE = 0.6`; `Pace` makes cure piecewise-linear before and after the gel point. `enum Stage { Open, Setting, Tacky, Dry }`. Per-pigment drier factors in `drying::drier`. `feel()`, `stick()`, `grab()` make tacky paint drag the brush. When a film dries, `bake` (not read in full) folds it into `px`/`height`/`film`.
- **Skin and wrinkling** (`skin.rs`, header: "Top-down oil curing and skin wrinkling (engine 9 material revision 1)"; `OXYGEN_UM = 80`, tick 360 minutes) and **craquelure** (`crack.rs`: "sequential age cracks in a stress field, rasterized into relief and paint") exist; not read beyond headers.
- **Time model.** Simulated clock in minutes (`Clock.now: f64`). Only painting operations and `wait(minutes)` advance it. `tally.rs` estimates hand time per mark with Fitts-law-style constants (`FITTS_A`, `FITTS_B`, `STEER_B`, `V_MAX = 400`, reload 2.5 s, remix 20 s). Guide (docs): long passes are painted in 15-minute slices; `wait` accepts up to 10 years.

### Color model

- **Engines < 9:** three-channel Kubelka–Munk. `pigment.rs` (header: "Kubelka–Munk pigments (Curtis et al. 1997 §5.1)"): `Pigment { k: Rgb, s: Rgb }`, `ks_from_appearance(on_white, on_black)`, `layer1(k, s, x)` (reflectance and transmittance of a layer of thickness x), `Pigment::over(sub, x)`.
- **Engines 9/10:** `mixer.rs` (header: "Pigment mixing (Sochorová & Jamriška 2021) with measured Revigo and researched K/S tables"): a latent vector (`LEGACY_LATENT_SIZE = 21`, plus one slot per "researched" tube, plus 4 "tinted" tubes) mixed linearly; K and S per pigment at **38 bands, 380–750 nm in 10 nm steps** (`spectral.rs`, `N = 38`); 18 named measured pigments (`NAMES`), 5 primaries, a 33³ inverse lookup table (`mixer/inverse.bin`); binary tables embedded with `include_bytes!`. A surface-reflection correction with constants 0.04 and 0.49 appears in `outside()`/`inside()`.
- `spectral.rs` is a port of spectral.js 3.0 (RGB→reflectance from 7 basis spectra, D65-weighted CIE color matching functions, per-band KM).
- **Pigment data provenance** (docs, `THIRD_PARTY_NOTICES.md`): Revigo oil-paint reflectance spectra (RCE, CC0; Geldof et al. 2018), Deborah's *Hyperspectral Pigments* (2022), Pallipurath et al. 2016, Otero et al. 2017 (chromates), Golden Artist Colors Indian yellow data (2021), LBNL Pigment Database charts. Tables are built by `scripts/build_pigment_tables.py` / `scripts/build_engine10_tables.py`. The notice states the mixer implementation and coefficients were not copied from the paper authors' library.
- Tube table in the guide (docs): 14 tubes listed with hiding, stiffness, tinting strength, drying rate; the guide says non-measured values are estimates from the pigment literature.

### Rendering

- `Canvas::seen()` composites wet over dry per pixel (`look_px`, `over_latent`), with `bead_cover` for partially covered pixels, then `haze()`: a white veil of `SURFACE_REFLECTANCE = 0.04 × (1 − gloss)`.
- `Canvas::relief(strength, gloss)`: height-field normals from central differences, one fixed light direction, diffuse shade plus a specular term (exponent 60).
- `Canvas::seen_lit(azimuth, elevation, strength)` and `prepared_optics.rs` (`PreparedOptics`, `PreparedLighting`) for lit views. Guide (docs) look modes: plain, value, squint, edges, mirror, relief, gallery ("lit from above and a little left at 55°"), with `light: "azimuth,elevation"`.
- `Canvas::save()` writes 8-bit sRGB PNG with per-channel hash dithering.
- 3D scaffolds (`form.rs`, `scene.rs`: SDF solids, one light, a perspective "world") return masks and values to guide painting; they do not put paint down.

### Performance figures stated by the repo

- `notes/speed/LIVE_AND_REPLAY.md` (docs): on a 600 × 300 sketch, a broad paint chunk commit 1,129 ms (was 1,276), a 1,440-minute wait commit 61 ms (was 82), a point probe 0.075 ms, a value look 3.9 ms; eight 320 px renders 4.4 s total (was 7.4 s).
- Root `Cargo.toml` comment: physics tests "took ~10 min unoptimized". `notes/speed/FINAL_REPORT.md`: Rust suite 42–46 s; 785 tests in the full gate.
- `notes/replay-checkpoints.md` (docs) mentions paintings "whose state is gigabytes".
- Machine specification for these timings: not found in the files read.

### Agent or script interface

- **Easel binary** (`crates/easel/src/main.rs`): subcommands `open`, `run`, `finish`, `note`, and client commands `do`, `look`, `probe`, `log`, `status`, `globals`, `save`, `frames`, `close`, `check` (a long-lived session process reached over a socket).
- **Language:** sandboxed Lua 5.5 chunks (`session.rs`, `api.rs`). Guide (docs): no `io`, `os`, `debug`, `require`; globals persist between chunks; RNG reseeded per chunk from canvas seed and chunk number; `pairs` iteration order fixed; memory addresses hidden — all so a replay is identical.
- **Verbs in Lua (guide):** `canvas{}`, `pile{}`, `mix{}`, `palette{}`, `brush()`, `b:load/reload/wipe/stroke/touch/gesture/spatter`, `knife{}` with `k:lay/scrape`, `work/blend/stipple/lose` over masks, mask algebra (`rect`, `ellipse`, `poly`, `+ * -`, `grow`, `blur`, `distance`, …), `outline{}`, `pencil/chalk/pastel/erase/fix/smudge`, `rag()`, `form{}`/`world{}`, `wait(minutes)`, `drying(x, y)`, `feel(x, y)`, `soaked(x, y)`, `b:fullness()`.
- **MCP:** `harness/easel_mcp/server.py`, a stdio adapter on the Python MCP SDK (`mcp==1.30.0`), plus an authenticated HTTP variant (`REMOTE.md`, `http_server.py`; not read). `harness/easel_mcp/tools.json` defines: `paint(lua, scratch, new_scratch)`, `look(scratch, crop, mask, mode, light, compare, ref, hold, at, pose, side, survey, palette, size, grid)`, `probe(scratch, at, crop)`, `note(text, replaces)`, `status(scratch)`, `log(scratch, find)`, `reference(query, id, page)`, `reference_list()`. `sitting-tools.json`: `end_sitting`, `finish_painting`, `read(path)`. `critic-tools.json`: `ask_critic(note)`. The root README says the adapter "exposes paint, look, note, status and log"; the adapter README says "five easel tools" — the JSON files list more.
- **Feedback:** `look` returns PNG image content inline with a caption (whole view default 1000 px long side, up to 1600; surveys as tiles of ≤ 500 units, limited by `PAINTER_MAX_IMAGES` default 20 and `PAINTER_MAX_IMAGE_MB` default 12). `probe` returns numbers: color and value 0–255 with and without gallery light, and the drying stage. `paint` replies with printed output, the painting clock and palette state.
- **Log / replay / undo / transactions (guide + `notes/replay-checkpoints.md`):** no undo. A chunk that errors changes nothing (canvas, variables, brush loads and clock restored; not logged). Every successful chunk is appended to `paintings/lua/painting.lua`; replaying the log rebuilds the painting. Batch replay checkpoints contain source SHA-256, executable SHA-256, width, engine environment, cursor and exact canvas state (`checkpoint.rs`, `replay_checkpoint.rs`). A separate **scratch canvas** with its own log and clock is for trials. A journal (`note`) persists across sittings.
- **Other harnesses present:** `harness/painter` (TypeScript), `harness/agy`, `harness/delve-bot`, `atelier/`, `studio/` (viewer). Listed, not read.

### Stated limitations and open problems

- Guide: thinner "doesn't evaporate from the brush or the pile", "doesn't soak into the ground", "doesn't dissolve paint that has set or dried underneath"; thickness limits and evaporation times "are estimates".
- Guide: paper numbers "where no measurement of artists' papers exists, are estimates"; pastel numbers "are estimates, not measurements"; tube properties other than measured spectra are "estimates from the pigment literature".
- Guide: wet paint and graphite "aren't modeled under a sheet"; pastel skips wet paint.
- Guide: `probe` "can't tell which piles the paint came from"; whole-view looks can hide small marks.
- `notes/open-questions.md`: tools "proposed and held back"; the knife-hold look is marked speculative because "it sits close to the line the easel draws against previews (no `try`, no probe)".
- `lib.rs`: some engine changes accepted "replay drift for existing logs" (pigment mixer for all engines; engine-5 solvent waits).
- `Cargo.toml`: cross-build pixel drift "is bounded by the comparison policy … not forbidden by hash".

### Papers and references cited

- Curtis et al. 1997 §5.1 (`pigment.rs` header; title not given there).
- Sochorová and Jamriška, "Practical Pigment Mixing for Digital Painting", ACM TOG 40(6):234, 2021 (`mixer.rs`, notices).
- spectral.js 3.0, Ronald van Wijnen (`spectral.rs`).
- Geldof, Proaño Gaibor, Ligterink, Hendriks, Kirchner, "Reconstructing Van Gogh's palette to determine the optical characteristics of his paints", Heritage Science 6:17, 2018.
- Deborah, *Hyperspectral Pigments*, 2022 (Zenodo 5592485). Pallipurath, Skelton, Ricciardi, Elliott 2016 (Bath dataset 00183; Talanta article). Otero et al., Heritage Science 5:46, 2017. Golden Artist Colors, Just Paint 2021. LBNL Pigment Database.
- Named in `notes/research/*` and `notes/*.md` (found by grep, files not read in full): Orchard leveling; Herschel–Bulkley and Bingham rheology; Lucas–Washburn penetration; Archard wear law; Bowden–Tabor contact; Kallmes & Corte 1960; Alava & Niskanen 2006 "The physics of paper"; Niskanen 2008; Mecklenburg 2005 (lead ions and oil drying); Mayer, *The Artist's Handbook*; Bucklow 1997 (craquelure description); Karpowicz 1989.

### Agent-addressed files in the repo

- `notes/easel_guide.md` is written in the second person to the painting agent ("your working journal", "your brief").
- `description/AGENTS.md` and `description/CLAUDE.md`: one line each, pointing to `description/README.md` and `goal.md` as a work list.
- `notes/agent_brief_template.md` (README: "Builder agents work from" it); message templates in `harness/easel_mcp/*.txt` (launch, sitting, finishing); `harness/painter/critic_system_prompt.md`. Not read.
- The root README's "Working rules" paragraph addresses agent workflow (worktrees, subagent limits).
- The README opens with a statement that benchmark data should not appear in training corpora, followed by a canary GUID (not reproduced here).

---


## paintscript (cyanheads/paintscript)

Read: `README.md`, `docs/design.md`, `AGENTS.md`/`CLAUDE.md`, `src/canvas/canvas.ts`, `src/paint/kubelka-munk.ts`, `src/render/render.ts`, `src/brush/brush.ts`, head and constants of `src/brush/lay-stroke.ts`, declarations list of `src/script/vocabulary-dts.ts`, `package.json`.

### Facts
- **License:** Apache-2.0 (`LICENSE`, `package.json`).
- **Language:** TypeScript (strict ESM), runs on Node ≥ 22 and Bun; scripts execute in QuickJS compiled to WebAssembly.
- **LOC (`wc -l`):** `src/**/*.ts` 6,524; `tests/**/*.ts` 3,016. Largest: `src/painting/painting.ts` 805, `src/script/vocabulary.ts` 678, `src/brush/lay-stroke.ts` 653.
- **Dependencies:** `quickjs-wasi` 3.12.0 (pinned), `zod` ^4.6.7. PNG and GIF codecs are in-repo (`src/image/`). Version 0.5.1.
- **Last commit:** 2026-12-30.
- **GPU:** not used (none found).

### Canvas and state representation
Code, `src/canvas/canvas.ts` class `Canvas`: `Float32Array`s, row-major, spectra interleaved with `NB = 8`: `baseR` (dry reflectance per pixel and band), `baseH` (dry surface height: weave + dried paint), `weave` (weave height), one wet film per pixel: `K`, `S` (per unit volume, per band), `V` (wet volume, 0 = dry), `cover` (share of the pixel the film lies on, 0–1, for marks finer than the pixel grid); `mark` (Int32 scratch used to measure each stroke); `strokeTotal` counter. A single wet layer (docs: "One wet film per pixel"). No wetness/age, oil or water fields found. Units: canvas px; a `pxPerMm` value is carried by `Painting` and exposed as `canvas.pxPerMm`; `HEIGHT_PER_VOLUME = 0.55`, `WEAVE_HEIGHT = 0.1`.

### Support and surface
Code, `Canvas` constructor: textures `smooth`, `fine_weave` (period 6 px, amp 1), `coarse_weave` (10 px, 1.6), `paper` (three-octave gradient noise, amp 0.85). Weaves are built from per-thread random widths and heights (`buildThreads`), drift noise and slub noise, with an over/under parity. Ground color is one 8-band spectrum for all pixels. Absorbency: not found. `Painting.create` also takes a viewing `surface` (`matte`, `satin`, `varnish`), which is a render setting.

### Brush model
Code, `src/brush/brush.ts`, `src/brush/lay-stroke.ts`; docs/design.md: types `flat, round, filbert, fan, splayed, soft, knife`. `BrushSpec`: `type`, `width` (px), `stiffness`, `splay`, `streak`, `toneVar`, `reservoir` (multiple of a default load length, "about 420 px at load 1"). A stroke is "a footprint of strands swept along a centripetal Catmull-Rom spline resampled at 1 px"; each strand has its own reservoir, tint and wobble, deposits by pressure, load and weave contact, and picks up wet paint. Deposits are splatted bilinearly into four pixels. `StrokeSpec`: `path` (points with optional pressure; one point = dab), `color`, `paint` kind, `load` (0–1, default 0.7), `pressure` (default 0.7), `contact` (0–1), `relief` (sensitivity to dried ridges), `thinner` (0–1), `end` (`lift`, `taper`, `stop`, `flick`), `corners`, `angle`. `widthFactor` narrows round/soft/filbert with falling pressure. Tilt: not found. Kernel constants: `T0 = 1.1`, `F = 0.3`, `PAINTED = 0.004`.

### Fluid, leveling, drying, time
No fluid simulation and no time model found. Drying is the explicit verb `dry(region?)` (`Canvas.dry`): the wet film is composited into `baseR` and `V * 0.55` is added to `baseH`. Leveling appears only as a render-side term in `surfaceHeight`: `weave * max(0.2, exp(-paint * 2.2)) + paint`. README describes "watercolor-like washes" and ink; in code these are thinned/transparent paint kinds on the same film model.

### Color model
Code, `src/color/spectrum.ts`, `src/paint/kubelka-munk.ts`: 8 bands, 400–700 nm in 37.5 nm steps; D65; sRGB decomposed into white + six basis spectra (docs: "Six corners"). Kubelka–Munk K and S per band. Paint kinds and `DENSITY`: `opaque` 120, `semi_opaque` 24, `transparent` 4, plus `glaze` (K = −ln(R)/1.6, S = 0.002) and `medium` (K = S = 0). S is flat across bands (`paintOf`). Film over substrate: `layer(K, S, X, Rg)` (KM finite-thickness; Beer–Lambert branch when S < 1e-3). Mixing by parts sums K and S by volume (`src/paint/mix.ts`). Pigment data: none; colors are given as hex / sRGB / OKLab. OKLab is used for comparisons.

### Rendering
Code, `src/render/render.ts` `shadePixel`: band reflectance → linear RGB (`M_R/M_G/M_B`); normal from central differences of `surfaceHeight` × 1.1; light from upper left `(-0.5, -0.62, 0.6)`; shade clamped to 0.65–1.35; Blinn half-vector sheen with exponent 30 and strength `matte` 0, `satin` 0.1, `varnish` 0.3 (varnish also raises RGB to the power 1.08). `renderFit` is a 2×2 point-sampled preview. View modes (`src/render/view.ts`, per README): `color, squint, value, relief, wet, reference, difference`. No cast shadows found.

### Performance figures stated by the repo
README sample run: 13 strokes in 527 ms and 400 strokes in 104 ms on a 1200×900 canvas; "Low tide: six passages, about 5,400 strokes". docs/design.md: the kernel polls every 50,000 px of bristle sweep, "about 10 ms". Default limits: 60,000 ms, 250,000 strokes, 128 MiB script heap per run; 512 MiB undo per painting. No benchmark table found.

### Agent or script interface (tools/verbs, parameters, feedback, log/replay/undo/transactions, MCP)
- The agent writes a "passage": plain ES2023 JavaScript run in a fresh QuickJS-WASM sandbox with no imports, timers, I/O, clock or `Math.random` (docs/design.md, `src/script/prelude.ts`). `VOCABULARY_DTS` / `paintscript vocabulary` prints the API as TypeScript declarations "written to go in a model's prompt".
- Globals (`src/script/vocabulary-dts.ts`): `brush`, `stroke`, `mix`, `palette`, `helper`, `dry`, `at(x,y)` → `Color` (`hex`, `rgb`, `oklab`, `bands`), `lit(x,y)` → hex, `wet(x,y)`, `height(x,y)`, `canvas`, `ref.at`, `ref.edge`, `diff(region?, {cell})`, `show(region?, {mode, zoom})`, `log`, `rand`, `noise`.
- Feedback: `stroke()` returns `StrokeResult` (`bbox`, `covered`, `deposited`, `gaps`, `length`, `mixed`, `pickedUp`); each run returns status, stats (p10/p50/p90 of covered, gaps, mixed), a "run review" (stroke length, width, direction spread, share of repeated bins, up to three observations "stated as counted facts"), logs, and up to 4 `show()` views.
- Transactions: "A run is atomic" — `TileUndo` (`src/painting/tile-undo.ts`) copies each 64 px tile's channels before first write; failed, over-budget, cancelled and dry runs are rolled back, with brushes, palette, helpers and stroke counter. Statuses: `completed`, `script_error`, `budget_exceeded`, `cancelled`. `dryRun: true` measures without keeping. `expectCheckpoint` rejects a run with `canvas_changed`.
- Undo: `painting.revert(checkpoint)`; checkpoint = number of committed runs; past `undoBytes` the canvas is rebuilt by replaying kept scripts.
- Log/replay: journal in JSON Lines (`src/journal/journal.ts`): header with engine version, size, ground spectrum, texture, seed, px per mm, reference SHA-256, then one line per committed run with its code. `replayJournal`, CLI `paintscript replay`; `renderTimelapse` → GIF. Own portable math (`src/math/portable.ts`) so replays give the same bits on V8 and JavaScriptCore.
- CLI: `run`, `replay`, `vocabulary`. Library: `Painting.create`, `run`, `revert`, `view`, `image`, `at`, `lit`.
- MCP: none in this repo. `AGENTS.md` says "There is no MCP Registry, `.mcpb`, or Docker step"; docs/design.md says the package is "a standalone engine with its own audience outside any one server".

### Stated limitations and open problems
No limitations section found. Statements in docs: "The engine carries no older kernels; a journal from another version replays exactly under that version"; "Bun and Node can compress the same pixels into different PNG bytes"; a single long built-in call is only stopped when it returns; deliberately "no shapes, fills, gradients, or scatter helpers"; one wet film per pixel.

### Papers and references cited
None with a formal citation. Named: Kubelka–Munk model ("Kubelka's layer formula"), OKLab, CIE D65, centripetal Catmull–Rom splines, Sobel gradient, median-cut palette.

### Agent-addressed files in the repo
`AGENTS.md` and `CLAUDE.md` are byte-identical (6,618 bytes): a contributor guide for coding agents — stack and check command, architecture table, "rules that matter" (no prebuilt shapes, determinism, three vocabulary files change together, runs are atomic, journal version bumps, host-call bounds), and a release/publishing procedure. They are about developing the engine, not about painting with it. The painting-facing agent document is `VOCABULARY_DTS`.

---

## oilpaint (joce/oilpaint)

Read: `README.md` (opening, API, Canvas, Surfaces, Impasto, How it works, Limitations, Development), `AGENTS.md`, `docs/release_next.md`, head of `oilpaint/canvas.py` and its method list, head and constants of `oilpaint/_engine.py`, function list of `oilpaint/_render.py`, greps of `spectral.py` and `brush.py`. The 6,269-line `_engine.py` was not read in full.

### Facts
- **License:** MIT (`LICENSE`, "Copyright (c) 2026 Jocelyn Legault").
- **Language:** Python with numba-compiled kernels.
- **LOC (`wc -l`):** `oilpaint/*.py` 14,305 (`_engine.py` 6,269; `stroke.py` 1,351; `canvas.py` 1,038; `brush.py` 939; `_knife.py` 860; `_render.py` 825; `spectral.py` 587); all tracked `.py` including tests/examples/tools 33,560.
- **Dependencies:** `numpy>=1.24`, `numba>=0.57`; optional `Pillow>=9.1` (`pyproject.toml`). Python ≥ 3.11.
- **Last commit:** 2026-11-19. README header states the project moved to `murex.huile` in `github.com/joce/murex` on that date and "This repository is no longer updated".
- **GPU:** not used (none found).

### Canvas and state representation
Code, `oilpaint/canvas.py` `Canvas.__init__`: `ground` (H, W, 24) dry spectrum; two wet sub-layers `top` and `und`, each (H, W, PACKED) float32 with `PACKED = N + 3 = 27`: 24 bands of K, then S, volume, body×volume — "all extensive"; `top_a`, `und_a` (fraction of the pixel covered); `top_id` (int32 stroke id); `dry_height`; `grain` (surface height map). With `reverse=True`: `glass_r`, `glass_rb`, `glass_t2`. Docstring: about 0.35 KB per pixel (0.65 KB reversed). Units: pixels; README: "Scales assume about 1 px ≈ 0.3 mm"; thickness in "units" where a normal film ≈ 1 (README mentions "thicker than about 1.5 units"); `surface_height` returns pixels.

### Support and surface
README + `oilpaint/surface.py`, `surfaces.py` (fields read from README; code files listed but not read line by line): `Surface` fields `texture` (`linen, cotton, twill, paper, wood, smooth, canvas`), `scale`, `irregularity`, `angle`, `relief`, `tooth` (grip), `absorbency` (0..1), `slickness` (0..1), `ground`, `toning`, `toning_strength`, `priming_marks`, `priming_angle`, `transparent`. Presets: `CANVAS, LINEN_FINE, LINEN_COARSE, COTTON_DUCK, CANVAS_BOARD, OIL_PAPER, GESSO_PANEL, COPPER, GLASS`. README claim: absorbent grounds make paint drag, blend less, run out sooner and "sink in" (matte, lighter darks); slick surfaces let paint wipe off clean.

### Brush model
README "How it works" + `_engine.py` header (`COLUMNS = 24`): a footprint, "no individual bristles". Hair is a pattern of clumps fixed in stroke coordinates. Paint sits in 24 columns across the brush, each with tip, belly (reservoir) and heel (`Brush.tip`, `.reservoir`, `.heel`, arrays (COLUMNS, PACKED) in `brush.py`). Each step: drag (push wet paint ahead), pickup, deposit (tip refilled from reservoir; columns blend by `blending`), stir into wet paint below (`mixing`). Height-based displacement: wet paint above the tool's underside is moved out to side ridges, ahead of the tool, or onto the brush; ploughing from pressure ≈ 0.4–0.6 through paint thicker than ~1.5 units. Knives (`_knife.py`): rigid blade resting on high points, thin-film flow of wet paint along the travel direction by sub-pixel fluxes. `canvas.stroke(path, paint, amount, width, pressure, brush, angle, follow_path, roll, mixing, pickup, drag, smear, blending, streaks, taper, lift, seed)`; `amount` is in "brush widths of solid stroke". Also `canvas.stipple`, `canvas.spatter`, a `RAG` tool. Tilt: README says knife tilt "is folded into pressure".

### Fluid, leveling, drying, time
README + `_engine.py` (`level(top, und, dry_h, ...)`, `settle_pending`): after each stroke "the paint settles: wherever it is steeper than its body can hold, it flows downhill"; `Paint.body` (0..1, default 0.7) controls it. Code, `Canvas.dry()`: composites all wet paint into `ground` (or the glass stack), adds `top_v + und_v` to `dry_height`, zeroes wet layers. README limitations: no drying over time ("`dry()` is all-or-nothing"); absorbency acts immediately; settling happens right after each stroke rather than over minutes. No time variable found.

### Color model
README + `oilpaint/spectral.py`: 24 bands, 400–700 nm (`WAVELENGTHS = np.linspace(400, 700, 24)`). sRGB → reflectance via Scott Burns' LHTSS method; then KM K(λ) and S per unit volume, S from lightness and `opacity`, K solved so a normal-thickness layer over white reproduces the requested color. Mixing adds K and S by volume; finite-thickness KM for rendering. Pigment data source: README limitation — "Paint optics are derived from RGB colors, not measured pigment data"; `Paint.from_optics(K, S)` accepts measured spectra. `oilpaint.palette` has named paints and `OLD_MASTER` set; `palette.match(color, paints, max_paints, thickness, over)` returns recipe and CIELAB ΔE.

### Rendering
README + `oilpaint/_render.py` (functions `paint_rgb`, `shadows`, `_horizon`, `_occlusion`, `_smith`, `_lobe`, `_mirror`): `canvas.render(lighting=True, light=(-0.6, -0.8, 1.1), relief=1.0, gloss=1.0)`; relief shading, soft cast shadows from "a lamp of some size" (horizon search with tile maxima), reduced ambient light in grooves (occlusion), specular highlights with a Schlick-GGX shadowing term, sharper on wet paint, matte where paint sank in; highlights roll off to white. `lighting=False` gives flat color.

### Performance figures stated by the repo
README: first stroke after install about 35 s (numba compile), first knife stroke ~7 s more, first lit render ~10 s; "a few milliseconds for a small brush stroke, about a tenth of a second for a big heavily loaded one or a knife stroke"; lit render of 800×600 about 0.25 s; memory ~0.35 KB/pixel (1000×750 ≈ 265 MB, +~100 MB while rendering); `examples/demo.py` about 1.5 minutes. `tools/bench.py` times 16 fixed scenes and hashes their output.

### Agent or script interface (tools/verbs, parameters, feedback, log/replay/undo/transactions, MCP)
A Python library called from scripts; no agent-specific tool layer and no MCP found. Verbs: `Canvas(...)`, `canvas.stroke`, `canvas.paint(*Stroke)`, `stipple`, `spatter`, `dry`, `render`, `save`, `to_pil`, `copy`; `Brush.load`; `Paint`, `Paint.mix`, `palette.match`; `Reference(image, width, height)` with `color`, `value`, `direction`, `detail`, `trace`. Numeric probes: `canvas.color_at(x, y)`, `canvas.thickness`, `canvas.wet_thickness`, `canvas.reflectance()`, `canvas.surface_height()`. Arguments are validated before painting and raise `ValueError`/`TypeError` naming the argument. Undo/log/replay/journal: not found (grep); `canvas.copy()` and pickling exist. Determinism: `seed` on canvas; AGENTS.md says kernels avoid `fastmath` and `parallel` "so that results repeat exactly".

### Stated limitations and open problems
README "Limitations" (paraphrased): pixel-staircase glints on thin shallow-slant crests; no bristle-level simulation; no drying over time; only two wet layers per pixel, a third is merged; knife flow only along travel direction, no folding or sideways swirling (marbling); knives lie flat, blade tilt folded into pressure; cross-machine rounding differences (compare with tolerance); optics derived from RGB, not measured pigments; speed and memory figures as above.

### Papers and references cited
- S. A. Burns, "Generating reflectance curves from sRGB triplets" (2015/2019) — `oilpaint/spectral.py`.
- Kubelka–Munk theory named without citation; Schlick-GGX named in `_render.py` without citation.

### Agent-addressed files in the repo
`AGENTS.md` (3,560 bytes): issue tracking with Beads (`bd`), build/test commands, file layout, conventions (njit flags, `bench.py --compare` must stay identical for non-visual changes, paint conservation tests, rounding-robust comparisons). `CLAUDE.md`: one line, `@AGENTS.md`. Both address contributors, not painters.

## paint-sim-3d (lukaszkujawa/paint-sim-3d; package name "canvaz")

No license: described at the level of ideas only. Secondary read (README in part, manifest, file layout, one spec header).

### Facts

- **License:** no LICENSE/COPYING file in the repo (checked `git ls-files`); no `license` field in `Cargo.toml`.
- **Language:** Rust (edition 2021) + WGSL compute/render shaders; one Blender Python script.
- **Size:** 15,274 lines of `.rs` under `src/`; 4,153 lines of `.wgsl` in `shaders/` (14 files; the film solver shader alone is about 1,430 lines).
- **Dependencies (`Cargo.toml`):** wgpu 30, winit, egui/egui-wgpu/egui-winit, glam, rayon, bytemuck, half, pollster, image, rfd, ron, serde, log, env_logger, rand, lz4_flex; build: winresource.
- **Last commit:** 2026-10-29.
- **GPU:** required (simulation runs in wgpu compute shaders). README: "tuned for an RTX 5090".

### Canvas and state representation

README claims: paint on the canvas is a thin film on a regular grid with 0.39 mm cells; each cell holds film height, up to four pigment "strata" (material layers that travel with the flow), a distance-to-nearest-dry-cell value, a front normal, and cure state; cured paint is committed into a substrate relief and reflectance. An active-tile list puts quiet tiles to sleep. A `--res` option selects a smaller grid; the offline export is described as 6144×4096 at two pixels per film cell. Snapshots (`--snap-save/--snap-load`) store relief, wet film, color and detail textures.

### Support and surface

README mentions "bare canvas is matte" and "films thinner than the weave go matte". A weave/ground/absorbency model was not found in the parts read.

### Brush model

README claims eight tools: stick, squeeze bottle, bucket, direct pour, palette knife, bristle brush, paint roller, sponge. Airborne paint from stick/bottle/bucket is a discrete viscous thread (Lagrangian rod with stretching, bending, surface tension, air drag, pinch-off into drops) that freezes where it lands and is laid into the film as a continuous ribbon. The bristle brush scrapes wet paint into its load, blends it with what it carries, lays it back along the stroke and pushes surplus ahead; round or flat, with settable bristle length and count. The knife levels swept paint to a blade gap, carries what it cuts, and squeezes surplus out as ridges. The roller has a grid of nap cells with their own volume and color; the sponge has a grid of load cells. Pen pressure maps to press depth, flow, or blade gap depending on tool. Code for the brush (`src/brush/mod.rs`) was only glanced at (it is uncommented).

### Fluid, leveling, drying, time

README claims: a Herschel–Bulkley thin-film model (yield stress, consistency, flow index) with gravity, canvas tilt, capillary and disjoining-pressure terms; an explicit flux-form update with a per-cell outflow limiter; an explicit contact-line model (equilibrium meniscus profile, a Cox–Voinov advance law with contact-angle hysteresis); an implicit hydrostatic step (Jacobi-preconditioned conjugate gradient) for thick fluid pours. Curing raises yield stress and viscosity and commits the bottom stratum into the substrate; a "dry canvas" command cures everything at once. Time is real-time frames; scripted runs are specified in frame counts.

### Color model

README claims: 16-band Kubelka–Munk compositing of each stratum over the substrate, a Saunderson surface correction, then CIE XYZ to sRGB. Pigment tables are in `assets/pigments.ron` (per pigment: a 16-value reflectance curve, a scatter value, viscosity and yield stress), described as "seeded from literature reflectance curves" and editable; the specific literature sources are not named.

### Rendering

README claims: GGX shading with heightfield normals, horizon shadows, a sky/ground environment; roughness varies with wet/cured state; a procedural sub-cell detail layer (bristle grooves, knife scratches, wrinkles on thick curing films) applied at render time as displacement; an offline "beauty" render with 16 jittered samples per pixel; export to Blender via `blender/render.py`.

### Performance figures stated by the repo

Not found as numbers. The README says the status bar shows frame rate and that the program is tuned for an RTX 5090.

### Agent or script interface

No agent interface or MCP server found. Scripting is by command line: `--auto N` (run N frames headless), `--script <scene>` (named built-in scenes such as jet, coil, bucket, flick, knife, brush, pollock, lines, layers, evolve), `--shot/--view/--beauty` PNG outputs, `--seed`, `--tilt`, `--cure`, `--dry N`, snapshot save/load, and a printed mass report. Two built-in automatic painters: a "Pollock painter" that generates pouring gestures (`src/pollock.rs`) and an evolutionary painter that paints from a photo by trying candidate strokes (`src/evolve.rs`). Environment toggles (`PAINT_NO_*`) switch individual mechanisms off for ablation. Undo/log/replay: not found in the parts read (`src/session.rs` not read).

### Stated limitations and open problems

The README and the one spec file describe earlier defects and how they were addressed (mass error at tile borders, thread beading, ribbing along landed threads). A list of current limitations was not found.

### Papers and references cited

- README text: "Palacios et al." (coiling-to-straight transition formula), Cox–Voinov law, Herschel–Bulkley, Kubelka–Munk, Saunderson, GGX/Smith.
- Three PDFs at the repo root, identified from file metadata/first-page headers only: (1) `1124728.1124745.pdf` — "Interactive 3D Fluid Jet Painting", Sangwon Lee, Sven C. Olsen, Bruce Gooch (PDF dated 2006); (2) `file.pdf` — "Pollock avoided hydrodynamic instabilities to paint with his dripping technique" (author not in metadata; presumably the "Palacios et al." the README cites — not confirmed); (3) `herson26dripping_thin_films.pdf` — author field "Z. Herson et al.", Computer Graphics Forum 45(2), Eurographics 2026 (title not extracted).

### Agent-addressed files in the repo

No AGENTS.md or CLAUDE.md. `docs/superpowers/specs/2026-10-24-ribbons-and-surface-detail-design.md` is a design spec (findings and plan) in a folder naming convention used by an agent workflow plugin; only its first 30 lines were read.

---

## pigmentlab (lukaszkujawa/pigmentlab)

No license: described at the level of ideas only. Secondary read (README, CLAUDE.md, manifests, struct/enum definitions, scenario schema).

### Facts

- **License:** no LICENSE/COPYING file (checked `git ls-files`); no license field in the manifests read.
- **Language:** Rust (edition 2024) + WGSL; UI in Slint.
- **Size:** `crates/core` 16,371 lines of `.rs` and 3,961 lines of `.wgsl` (29 shader files); `crates/app` 1,118 lines of `.rs`. Also 67 JSON scenarios and 137 PNG baselines.
- **Dependencies:** core: wgpu 30, bytemuck, glam, image, pollster, rayon, serde, serde_json. app: slint 1.18 (wgpu renderer), rfd; objc2 family on macOS; windows-sys on Windows.
- **Last commit:** 2026-10-21.
- **GPU:** required. README: "macOS with a Metal-capable GPU"; Rust 1.85+.

### Canvas and state representation

Code (`crates/core/src/canvas/mod.rs`): the canvas owns four GPU buffers — wet paint, dry paint, relief, and ground — with eight paint channels per cell in fixed-point; an optional palette strip is appended beside the painting area. Spatial scale is fixed at 80 pixels per cm (`units.rs`). Scenario files use canvases such as 1024×768. A dry-shrink factor is applied when wet paint is baked to dry. Exact meaning of the eight channels: not determined from the parts read.

### Support and surface

Code (`canvas/surface.rs`): five surfaces — linen (oil medium) and hot-pressed, cold-pressed, rough and rice paper (watercolor medium) — each with a tooth height, base color, a procedurally generated relief, and for papers an absorbency, a capacity range and a granulation factor. Tooth is adjustable.

### Brush model

Code (`brush/preset.rs`, `brush/simulation.rs`, shaders `bristles.wgsl`, `chain.wgsl`, `deposit.wgsl`): brushes are explicit bristles simulated on the GPU as chains; each bristle carries many paint samples along its length, each with its own load, absorption, scattering and behavior values. Presets: round (several sizes), flat, filbert, rigger, a silicone "colour shaper" and a painting knife, parameterized by bristle count (40–450 for hair brushes), length, width, thickness, friction, stiffness, inertia, splay, cohesion, sample capacity, deposit rate and pickup rate. Pointer input carries pressure, two-axis tilt and barrel rotation (README: Wacom pens supported "including pressure and tilt"). The deposit shader handles laying, pickup, pushing paint ahead, squeezing under a blade and wicking. A paint tube tool and hanging pendulum "bottles" that pour/drip (`drip/` module: jet chains, flight, splash, puddles) also exist. Dipping can be whole-brush or partial, by named pigment, by RGB color, or in water.

### Fluid, leveling, drying, time

Code: a fixed simulation step of 1/240 s with sub-stepping (`engine/mod.rs`, `engine/stepping.rs`). Oil paint leveling is a GPU pass over a tracked "wet window" that runs for a settle period after paint is touched, longer with more medium (`paint/level.rs`, `level.wgsl`); yield stress depends on medium content, and analytic slump shapes for strands and mounds are in `paint/rheology.rs`. Watercolor is a separate GPU simulation (`watercolour/`, `watercolour.wgsl`, wash_* shaders) using per-pigment density, staining and granulation; its internals were not read. Drying is a discrete "dry" action that bakes the wet layer into the dry layer (scenarios named dry_layers, dry_over, glazing_over_dry_and_wet). A continuous drying clock: not found.

### Color model

Code (`pigment/mod.rs`, `pigment/palette.rs`, `km.wgsl`): Kubelka–Munk with three-channel (RGB) absorption and scattering coefficients per pigment; mass-weighted mixing of coefficients; layer reflectance over a substrate and transmittance functions; a ten-pigment built-in palette (titanium white, cadmium yellow, cadmium red, quinacridone rose, French ultramarine, cerulean blue, and four more not listed here) each with density/staining/granulation and oil/"thirst" values; arbitrary sRGB colors can be converted to coefficients. Data source for the coefficients: not stated in the files read. Spectral bands: none found (RGB only).

### Rendering

README claim: "GPU-accelerated lighting". Code: shaders for a height map, lighting, compositing (separate oil and watercolor compositors), bristle overlay lines and presentation. Details not read.

### Performance figures stated by the repo

README: "real-time". `crates/core/tests/procedural_perf.rs` prints mean and slowest milliseconds per 60 Hz frame; no recorded numbers were found in the repo files read. CLAUDE.md states the watercolor GPU test suite takes about 6 minutes.

### Agent or script interface

No agent interface or MCP server found. There is a **JSON scenario format** (`crates/core/src/scenario/mod.rs`) and a headless runner binary (`crates/core/src/bin/scenario.rs`, flag `--update-baselines`): a scenario has a seed, canvas size, tolerance, and timed steps. Actions: select tool, set named parameter, press/move/release (x, y, pressure, tilt, rotation), hover, dip (pigment or color, whole or part), dip water, clean, wipe, undo, clear, clean palette, checkpoint (named, optional zoom), dry, set surface, and bottle actions (hang, cut strings, select, set parameter, stop, remove, pour, pause). The runner advances the engine to each step's time, captures an image at each checkpoint, compares it with a baseline PNG under a percentage tolerance, and reports elapsed milliseconds and a box-counting fractal dimension per checkpoint. The app can record a live session to a scenario file (`Recorder`). Undo is a bounded history of GPU buffer snapshots (`history.rs`).

### Stated limitations and open problems

Not found (README is installation-only; no issues list or roadmap in the repo).

### Papers and references cited

README names Kubelka–Munk only. No paper citations found in the files read.

### Agent-addressed files in the repo

`CLAUDE.md` (about 1.8 KB): coding guidelines (among them: never comment code, keep files small, never suppress errors) and a testing section (deterministic unit tests, scripted end-to-end scenarios with fixed seeds and timesteps, screenshot comparison with tolerances, timing of actions, ask before running long tests, when to run the ignored watercolor GPU suite).

## paintwheel (miapritchina/paintwheel)

No license file is present (checked repo root and a recursive search for `LICEN*`/`COPYING*`; README has no license section). Described at the level of ideas only; no code quoted.

### Facts

- **License:** none found.
- **Language:** plain JavaScript + GLSL ES 3.00 shaders embedded in JS, one HTML page; no build step, no bundler.
- **LOC** (`wc -l`): `js/` 4,805 lines (main 1,511; sim 1,321; shaders 1,151; pigments 287; brush 225; logbook 161; demo 95; store 51); `index.html` 676; `tools/` ~570; `test/*.html` ~940; README 737.
- **Dependencies:** none at runtime (browser WebGL2). Test tooling uses Playwright, installed ad hoc (README "Checking a change"); no `package.json`.
- **Last commit:** 2026-10-21, `a94e890`.
- **GPU needed?** Yes — WebGL2 fragment-shader simulation with float render targets (full-float where renderable, half-float fallback). README says headless tests fall back to SwiftShader (CPU) and then take "tens of minutes" instead of 10–20 s.

### Canvas and state representation

- README + `js/sim.js` structure: a fixed-size "sheet" grid independent of screen size, held in ping-ponged float textures. Layers follow the three-layer watercolor model: a surface water film with a velocity field, pigment as suspended and deposited concentration per channel, and a capillary (absorbed-water) layer. Up to 12 pigment channels, four per RGBA texture pair, allocated in blocks (1–3 pairs). A spare channel of the moisture texture carries a neighborhood-averaged wet mask.
- Grid size: quality presets cap the longer simulation side at 1024 / 768 / 576 cells (`js/main.js`). Physical units: not found (film depths are unitless numbers such as 0.04).
- Metallic paints are accumulated in a separate opaque layer outside the pigment mixture (README).

### Support and surface

- Procedural paper height field ("cold-press style") that steers flow, granulation, absorbency and dry-brush texture; paper presets Rough / Cold press / Hot press / Toned cream with different tooth, absorbency and tint (README; `PAPERS` table in `js/sim.js`). A fiber-lane noise field makes capillary wicking heterogeneous. A capillary barrier threshold decides whether water crosses onto dry paper. Device tilt (sensor) feeds a gravity term.

### Brush model

- Footprint (dab) model, no bristles. The brush is stateful and carries two independent quantities: water and a per-channel pigment mass (`js/brush.js`). Each dab transfers mass and the brush loses exactly what it lays; water leaves faster than pigment, giving a dry-brush tail. Pen lift refills to the start-of-stroke load. Pressure scales width and release rate; stylus tilt stretches the dab along the barrel with mass divided by stretch. Dabs are scissored to their footprint. Palette: pans mixed "by parts"; water glass and sponge tools change brush water. Pickup from the sheet back into the brush: not found.

### Fluid, leveling, drying, time

- Shallow-water film with conservative upwind face fluxes carrying water and pigment together; leveling as a capped neighbor exchange; Marangoni term (log-concentration), gated to fully wet neighborhoods; pinned contact line with rim evaporation (edge darkening); front imbibition that slows as paper fills; capillary wicking producing backruns; drip "lanes" on a tilted sheet; salt as a pigment-only flux; a water-drop tool that re-dissolves set paint. Deposition/lifting uses per-pigment density, staining and granulation.
- Time: 3 substeps per frame; drying applied in pulses every N substeps; README says one stroke's water has a half-life of about 600 steps. Simulation is skipped when a 16 × 16 wetness probe reports a dry sheet.

### Color model

- Kubelka–Munk with three (RGB) K and S values per paint, inverted from two observed colors per paint (mass tone over white, undertone over black) using the inversion in Curtis et al. 1997 Appendix A (`js/pigments.js` header). 26 named paints in the paint box with Colour Index codes, each with tinting strength, density, staining, granulation strength and granulation size. README states no Saunderson correction is applied, on purpose. Spectral (more than 3 bands): no.

### Rendering

- Per-cell K–M composite of deposited + suspended pigment over tinted textured paper, shaded once per grid cell into an 8-bit frame and magnified; paint outline re-traced at screen resolution. Wet darkening by two mechanisms (wet paper reflectance as a power of dry; scattering reduced while wet, so washes dry lighter). Metallics as an opaque flake-glint layer. A false-color "wetness view". Relief lighting: not found.

### Performance figures stated by the repo

- README: on an iPad in landscape, 729,000 simulation cells and 3.9 M output pixels per frame; ~294 M texture reads per frame before optimization; quality presets 237 M / 133 M / 70 M reads per frame; on a dry sheet 0 of 100 frames simulated, on a wet one 92 of 100. Frame rate in fps: not stated as a measurement.

### Agent or script interface

- No agent interface, no MCP server, no CLI (not found). It is an interactive PWA.
- Scriptable hooks that exist: a session log exported as JSON (every dip, wipe, paper change, and every dab with pigment load and simulation-frame index, plus sheet tilt), and a console replay entry point that re-runs a log deterministically by frame index (`js/logbook.js`). A scripted showcase (`js/demo.js`). Headless Playwright drivers in `tools/` render test pages to PNG and report mass totals and eight "tells" measurements.
- Undo: region-based state snapshots (water, suspended and deposited pigment) kept on the CPU per stroke; README says log-replay undo was rejected because the sheet is time-dependent. Persistence: IndexedDB snapshot every 20 s; wet paint "dries" across a reload.

### Stated limitations and open problems

- README is mostly a changelog of faults found and fixed (non-conservative advection, half-float rounding creating pigment, water lost at contact-line faces). Remaining stated constraints: half-float fallback path still exists; swapping a pan recolors earlier strokes because a pan is a channel; removing a color is only offered on a blank sheet; tilt-stretched dab is called "the cheap version" of a 3D brush; no explicit open-problems list found.

### Papers and references cited

- Curtis, Anderson, Seims, Fleischer, Salesin, *Computer-Generated Watercolor*, SIGGRAPH 1997.
- Chu & Tai, *MoXi: Real-Time Ink Dispersion in Absorbent Paper*, SIGGRAPH 2005.
- Van Laerhoven & Van Reeth, *Real-Time Watercolor Painting on a Distributed Paper Model*, CGI 2004.
- Stuyck et al., *Real-Time Oil Painting on Mobile Hardware*, CGF 2017.
- DiVerdi et al., *Painting with Polygons*, TVCG 2013.
- Lekner & Dorf, *Why some things are darker when wet*, Applied Optics 27(7), 1988.
- Jensen, Legakis & Dorsey, *Rendering of Wet Materials*, EG Workshop on Rendering 1999.
- Corel patent US 9,240,063 (three-layer canvas and rewetting).
- Adobe Research article on Fresco's "Iris" live-brush engine.
- Named without citation: Washburn (imbibition), Gibbs isotherm (Marangoni), Ångström (wet darkening), Expresii (product).

### Agent-addressed files in the repo

- None found (no `AGENTS.md`, `CLAUDE.md`, `llms.txt`).

## libmypaint (mypaint/libmypaint)

Lighter read at commit `d5a88fb` (2026-04-14). Read: `README.md`, `COPYING`, `PERFORMANCE`, `TODO`, `brushsettings.json`, `helpers.c`, `brushmodes.c`, `mypaint-surface.h`, parts of `mypaint-brush.c` and `mypaint-tiled-surface.c`, `examples/minimal.c`.

### Facts

- **License:** ISC (`COPYING`, "Copyright (C) 2008-2011 Martin Renold and contributors"; README: "License: ISC"). Not GPL; the GPL applies to the separate MyPaint application, which is not in this repo.
- **Language:** C, with a Python generator script (`generate.py`) that turns `brushsettings.json` into headers, and autotools build files.
- **Size:** 6,364 lines in the top-level `.c` and `.h` files (`wc -l *.c *.h`); largest are `mypaint-brush.c` 1,698, `mypaint-tiled-surface.c` 974, `brushmodes.c` 626, `helpers.c` 608. `gegl/`, `fastapprox/` and `tests/*.c` add about 4,650 lines.
- **Version in `configure.ac`:** API 2.0.0-beta.
- **Dependencies (README):** json-c ≥ 0.11 always; GLib and GObject-Introspection for most configurations; GEGL + BABL only with `--enable-gegl`; OpenMP optional (`--enable-openmp`).
- **Last commit:** 2026-04-14.
- **GPU needed?** No. CPU only; `PERFORMANCE` lists GPU processing as an idea, not implemented.

### Canvas and state representation

- The library does not own a canvas. `MyPaintSurface` (`mypaint-surface.h`) is an abstract interface with callbacks `draw_dab`, `get_color`, `begin_atomic`, `end_atomic`, `save_png`, `destroy`. The host application supplies the pixels.
- The bundled implementation, `MyPaintTiledSurface`, works on 64×64 tiles (`MYPAINT_TILE_SIZE 64` in `mypaint-config.h`) of 16-bit RGBA with premultiplied alpha in 15-bit fixed point (values up to `1<<15`; `brushmodes.c`). `MyPaintFixedTiledSurface` is a fixed-size variant described in `examples/minimal.c` as "simple and naive".
- Per pixel: color and alpha only. No paint thickness, wetness, height, pigment concentration or wet/dry layers.
- Brush-side state is an array of 44 floats (`states` in `brushsettings.json`: position, pressure, `partial_dabs`, `actual_radius`, smudge color, speed filters, stroke progress, tilt, `rng_seed`, and others) plus smudge buckets.

### Support and surface

- Not found. No paper, canvas texture, ground or absorbency model in this repo.

### Brush model

- **Dab-based.** `mypaint_brush_stroke_to(brush, surface, x, y, pressure, xtilt, ytilt, dtime, viewzoom, viewrotation, barrel_rotation, linear)` is called once per motion event. `count_dabs_to` computes how many dabs fall between events as the sum of three rates: `dabs_per_actual_radius` (default 2), `dabs_per_basic_radius` and `dabs_per_second`. Each dab goes through `prepare_and_draw_dab`, which calls the surface's `draw_dab` with x, y, radius, color, opacity, hardness, softness, eraser alpha, aspect ratio, angle, lock-alpha, colorize, posterize and `paint`.
- **Dab shape:** a circle or ellipse with a two-segment linear falloff controlled by `hardness` (`calculate_opa` in `mypaint-tiled-surface.c`), rendered to a run-length-encoded mask (`render_dab_mask`). No bristles and no tip images.
- **Settings and inputs model** (`brushsettings.json`): 65 settings, each with a base value; every non-constant setting can be mapped from any of 18 inputs through a piecewise-linear curve (`MyPaintMapping`, `mypaint_brush_set_mapping_point`). Inputs: `pressure`, `random`, `stroke`, `direction`, `tilt_declination`, `tilt_ascension`, `speed1`, `speed2`, `custom`, `direction_angle`, `attack_angle`, `tilt_declinationx`, `tilt_declinationy`, `gridmap_x`, `gridmap_y`, `viewzoom`, `brush_radius`, `barrel_rotation`. Settings include `opaque`, `opaque_multiply`, `opaque_linearize`, `radius_logarithmic`, `hardness`, `softness`, `anti_aliasing`, the three dab-rate settings, offsets, `slow_tracking`, `tracking_noise`, color (`color_h/s/v`, `change_color_*`), `smudge`, `smudge_length`, `smudge_length_log`, `smudge_bucket`, `smudge_radius_log`, `smudge_transparency`, `paint_mode`, `eraser`, `elliptical_dab_ratio/angle`, `lock_alpha`, `colorize`, `posterize`, `snap_to_pixel`, `pressure_gain_log`.
- **`opaque_linearize`** (default 0.9) corrects for overlapping dabs: per-dab alpha is `1 − (1 − opaque)^(1/dabs_per_pixel)` (`prepare_and_draw_dab`).
- **Paint load, pickup, depletion:** there is no paint reservoir. The nearest mechanism is smudge: `update_smudge_color` samples the canvas under the dab with `get_color` (radius scaled by `smudge_radius_log`) and blends it into a smudge color at a rate set by `smudge_length`; `smudge` sets how much of the dab color comes from that smudge color. Up to 256 smudge buckets hold separate picked-up colors (`smudge_bucket` tooltip). The code comment notes `get_color` "is almost as expensive as rendering a dab", so it is called "at most every second dab".
- **Pressure and tilt:** both are inputs like any other; tilt is converted to declination/ascension inside `stroke_to`; barrel rotation is supported.
- Symmetry (mirrored/rotational dabs) is handled in the tiled surface (`mypaint-symmetry.c`).

### Fluid, leveling, drying, time

- Not found. There is no fluid, wetness, leveling or drying model.
- Time enters only through `dtime` (seconds since the last event), which drives `dabs_per_second`, speed inputs, stroke duration and slow-tracking filters.

### Color model

- **Storage:** RGB with alpha. `stroke_to` takes a `linear` flag for hosts that store linear-light values; `TODO` lists "Define that surfaces are in linear-light" as later work.
- **Spectral ("pigment") mixing in this repo:** controlled per brush by the `paint_mode` setting (0.0 "no spectral mixing", 1.0 "only spectral mixing", default 1.0), passed to the surface as the `paint` argument.
  - `rgb_to_spectral` (`helpers.c`) upsamples RGB to **10 bands** as a weighted sum of three fixed primary curves (`spectral_r_small`, `spectral_g_small`, `spectral_b_small`), after offsetting by `WGM_EPSILON = 0.001` to avoid zeros. A 36-band version of the tables is present but commented out.
  - Mixing is a **weighted geometric mean** per band: `result[i] = a[i]^fac_a × b[i]^fac_b`, with weights from alpha (`draw_dab_pixels_BlendMode_Normal_Paint` in `brushmodes.c`; `mix_colors` in `helpers.c` for the smudge color). This is not Kubelka–Munk K/S mixing.
  - `spectral_to_rgb` multiplies by the 3×10 `T_MATRIX_SMALL`.
  - For partial `paint_mode`, the spectral result is linearly blended with the ordinary additive result. `draw_dab_pixels_BlendMode_Normal_and_Eraser_Paint` fades spectral mixing out at low pixel alpha with `spectral_blend_factor`; the comment says "Spectral blending does not handle low transparency well". A minimum opacity of 150 (of 32768) is enforced with the comment "pigment-mode does not like very low opacity, probably due to rounding errors".
  - `get_color` also has a spectral averaging path (`brushmodes.c` near line 569).
- **Source of the spectral tables:** not stated in the files read (no citation next to the tables).
- **MyPaint 2.x application side** (pigment layer modes, how the app composites layers spectrally, UI): not found in this repo; it lives in the separate `mypaint/mypaint` repo, which was not examined.

### Rendering

- None beyond writing pixels. No relief lighting or gloss. `save_png` is an optional surface callback; `examples/write_ppm.c` writes a PPM.

### Performance figures stated by the repo

- No numbers. `PERFORMANCE` says performance "is quite good compared to other drawing applications but there is still room for improvement", records that deferred processing, multithreading and vectorization were implemented in November 2012, and lists to-dos (better vectorization, tile-size experiments, a dab-mask cache, OpenCL/OpenGL).
- README recommends aggressive compiler flags because the library benefits "dramatically from autovectorization".
- `tests/mypaint-benchmark.c` exists; no recorded results in the repo.

### Agent or script interface

- No agent interface and no MCP server. It is a C library API, with GObject-Introspection bindings available when built with GLib.
- **Verbs:** `mypaint_brush_new`, `mypaint_brush_from_defaults`, `mypaint_brush_from_string` (load a JSON `.myb` brush), `mypaint_brush_set_base_value`, `mypaint_brush_set_mapping_n` / `set_mapping_point`, `mypaint_brush_reset`, `mypaint_brush_new_stroke`, `mypaint_brush_stroke_to`; on the surface `mypaint_surface_begin_atomic` / `end_atomic`, `mypaint_surface_get_color`, `mypaint_surface_get_alpha`.
- **Feedback:** `end_atomic` returns dirty rectangles (`MyPaintRectangles`); `get_color` returns an averaged RGBA under a radius; `stroke_to` returns non-zero when the stroke is finished or empty.
- **Transactions:** `begin_atomic` / `end_atomic` bracket a batch of dabs; dabs are queued per tile (`operationqueue.c`) and processed at `end_atomic`, optionally in parallel with OpenMP.
- **Undo:** not in the library. The brush tracks `stroke_total_painting_time` "for stroke splitting (undo/redo)", which the host uses.
- **Replay:** `mypaint_brush_get_state` / `set_state` are documented as usable "to implement record & replay functionality"; `tests/mypaint-utils-stroke-player.c` replays a recorded event file (`tests/events/painting30sec.dat`).

### Stated limitations and open problems

- `TODO`: move from uint15/uint16 to floats; define surfaces as linear-light; save brushes to JSON from the library; correctness checks for rendering; benchmarks that output JSON; make json-c optional.
- `brushmodes.c` comments: spectral mode has problems at very low opacity and low alpha (see Color model).
- `PERFORMANCE`: only a small part of tile processing is auto-vectorized; dab-mask generation is "one of the most time consuming parts".

### Papers and references cited

- "the GLHS paper" (`helpers.c` line 412, for the HCY/luma color conversion; no full citation given).
- W3C compositing specification URL and a Wikipedia YCbCr link (`brushmodes.c`, for the non-spectral blend modes).
- Ulrich Drepper, 2007, *What Every Programmer Should Know About Memory* (`PERFORMANCE`).
- NVIDIA OpenCL Best Practices Guide (`PERFORMANCE`, URL).
- No citation found for the spectral upsampling tables or the weighted-geometric-mean mixing.

### Agent-addressed files in the repo

- None found (`git ls-files` has no `AGENTS.md`, `CLAUDE.md` or `llms.txt`).

---

# Comparison table

Terse; see the sections for sources and file paths. "nf" = not found.

## Facts

| Engine | License | Language | Size (lines) | Main dependencies | Last commit | GPU needed |
|---|---|---|---|---|---|---|
| wetpaint | MIT OR Apache-2.0 (both files present) | Rust + WGSL | 20,111 `.rs` + 988 `.wgsl` | half, rayon, wgpu, egui, winit, serde_json, png, exr, image | 2026-11-02 | No (CPU reference; optional wgpu port) |
| Pinsel | MIT | Python + Rust kernels (PyO3); numba fallback | 10,413 Python; 9,134 Rust (+3,021 Rust tests) | numpy, Pillow; optional numba, scipy; Rust: rayon, rustfft, pyo3 | 2026-11-27 | No |
| mobicat-paint | MIT | C++17, Python, some JS/HTML | `.h` 6.6k, `.cpp` 5.5k, `.inc` 2.8k, `.py` 20k | C++ stdlib, OpenMP, POSIX `fork`; Python mcp, pydantic, numpy, Pillow, scipy | 2026-12-21 | No (CUDA optional; parity "unverified" per its docs) |
| claude-paint | MIT; paintings/logs CC BY 4.0; some pigment data CC0 / CC BY 4.0 | Rust + embedded Lua; Python/TS harness | `crates/paint` 17,668; `crates/easel` 19,567 | rayon, image, tiny-skia, noise, zstd, sha2, mlua (Lua 5.5); Python MCP SDK in harness | 2026-12-25 | No |
| paintscript | Apache-2.0 | TypeScript; scripts in QuickJS-WASM | 6,524 `src/`; 3,016 tests | quickjs-wasi, zod | 2026-12-30 | No |
| oilpaint | MIT | Python + numba | 14,305 package; 33,560 all `.py` | numpy, numba; optional Pillow | 2026-11-19 (README: moved to `joce/murex`) | No |
| paint-sim-3d | None | Rust + WGSL | 15,274 `.rs` + 4,153 `.wgsl` | wgpu, winit, egui, glam, rayon, ron, image | 2026-10-29 | Yes (wgpu compute) |
| pigmentlab | None | Rust + WGSL, Slint UI | core 16,371 `.rs` + 3,961 `.wgsl`; app 1,118 | wgpu, glam, rayon, image, serde; app: Slint, rfd | 2026-10-21 | Yes (README: macOS Metal) |
| paintwheel | None | JavaScript + GLSL ES 3.00 | ~4.8k in `js/` | None at runtime; Playwright for tests | 2026-10-21 | Yes (WebGL2 float targets) |
| libmypaint | ISC (`COPYING`) | C | 6,364 top-level `.c`/`.h` | json-c; GLib optional; GEGL, OpenMP optional | 2026-04-14 | No |

## State, surface, brush

| Engine | Canvas / state per cell | Support / surface | Brush model |
|---|---|---|---|
| wetpaint | Velocity u,v, water, two pigment layers (suspended, settled), each RGB + amount + thickness; one fluid state per document layer; no physical units | Procedural watercolor paper (3 kinds): height + absorbency, deckle, granulation; no canvas weave or ground | Stamped tip images; optional bristle offsets without per-bristle load; single-color reservoir pickup; no depletion; pressure → size/opacity; tilt fields unset |
| Pinsel | float32: dried 12-band reflectance, dried height, gloss; two wet sub-layers (K·x, S·x, volume); wetness, body, drying rate; mask; wax; lazy watercolor state; px units, height unit ≈ one oil stroke | 8 procedural grounds: height field, reflectance, absorbency, sizing | 6–1,400 individual bristles with reservoir and pickup tip reservoir; 11 shapes; knife, airbrush, crayon, pen, pastel; pressure yes, tilt nf |
| mobicat-paint | Several solvers: (A) wet film + re-wettable film, 3-channel K/S + thickness, RGB ground, relief, tooth, water; (B) sparse 32×32 tiles, mobile + cured film, 4–32 samples per 0.25 mm; (C) 3 layers × 9-band K/S | (A) procedural tooth; (B) 4000² woven-yarn height field, primer fill, recoverable dents, tensioned membrane; oil ground absorbency nf | XPBD hairs (8 segments) / 24-link rods / per-hair reservoirs; 10 head shapes × 5 hair types; knife, sponge, rag; 32-tool rack that retains paint; 4-joint arm |
| claude-paint | Dry RGB, height µm, film in coats (25 µm), gloss, absorbency; wet layer with volume, pigment latent vector, 10 properties, solvent µm, cure; 1000 units wide with physical mm size | Procedural linen weave, ground layers (5–400 µm, absorbency), fiber-laid paper, raw cloth | Explicit bristles with per-hair reservoir, capsule deposit/pickup, pressure → width; knife, rag, pastel, pencil; stroke planner; brush tilt nf |
| paintscript | Float32: dry 8-band reflectance, dry height, weave; one wet film (K, S, volume, cover); px, `pxPerMm` carried | 4 textures (smooth, two weaves, paper); absorbency nf | Strands with own reservoirs along a Catmull-Rom path; 7 types incl. knife; pressure per point; tilt nf |
| oilpaint | float32: dry 24-band ground; two wet sub-layers (K, S, volume, body×volume) with coverage; stroke id; dry height; grain; README: 1 px ≈ 0.3 mm | `Surface`: texture, tooth, absorbency, slickness, toning, priming marks; 9 presets | Footprint, no bristles; 24 paint columns (tip/belly/heel); clump pattern; knives; pressure, angle, roll |
| paint-sim-3d | 0.39 mm thin-film grid, up to 4 pigment strata per cell, substrate relief, active tiles (README claim) | nf beyond "bare canvas"/weave mentions | Pouring/dripping threads, bristle brush, knife, roller, sponge; pen pressure |
| pigmentlab | Four GPU buffers (wet, dry, relief, ground), 8 paint channels, 80 px/cm | Linen + four papers: tooth, absorbency, capacity, granulation | GPU bristle chains with paint samples along each hair; pressure, tilt, rotation; shaper, knife, tube, drip bottles |
| paintwheel | Float textures: water film + velocity, suspended and deposited pigment (≤12 channels), capillary layer; long side 576/768/1024 cells; units nf | Procedural paper height field, 4 presets, fiber-lane wicking, device tilt | Dab footprint; separate water and pigment mass; depletes, refills on lift; pressure → width/rate, tilt stretches dab; pickup nf |
| libmypaint | None owned (abstract `MyPaintSurface`); bundled surface is 64×64 tiles of 15-bit premultiplied RGBA; no thickness or wetness | nf | Round/elliptical dabs; 65 settings each mappable from 18 inputs; no reservoir; smudge buckets |

## Flow, color, rendering, performance

| Engine | Fluid / leveling / drying / time | Color model | Rendering | Performance stated by repo |
|---|---|---|---|---|
| wetpaint | 2-D grid: diffusion, semi-Lagrangian advection, projection, evaporation, deposition, edge darkening, granulation, re-wetting, tilt gravity, drips; watercolor and ink only, oils never flow; 25 steps = 1 s | RGB default; optional 16-band Kubelka–Munk from three Gaussian basis curves (no measured pigments); optional RYB | Paper slope shading, impasto shading, Blinn–Phong gloss, soft shadows, metallic layers; EXR heightmap export | None recorded |
| Pinsel | Watercolor: virtual-pipe shallow water, capillary layer, evaporation; oil: no flow, blur on drying; `wait(seconds)` with per-medium dry times (oil 3e5 s) | 12-band KM, 380–740 nm; 36 pigments + 4 mixes built from hex fits or hand-entered K | Lambert + Blinn specular from height gradient, gloss map, varnish | ~30k strokes at 1600×1100 in ~2 min on 32 cores; 4500×3000 at 4.3 / 7.9 GB |
| mobicat-paint | (A) yield-gated film exchange in stroke box, lazy exponential drying, 1 step per simulated ms; (B) thixotropic square-root Herschel–Bulkley fluxes, leveling every 40 ms, liquid bridges, optional local 3D particles; (C) Bingham settling | (A) 3-channel K/S from hex RGB; (C) 9-band K/S 420–660 nm, finite-thickness KM; no measured pigments | (A) slope diffuse + gloss, PPM; (B) ray-tested height field with glints and shadows; (C) GGX relight (docs claim) | "Several seconds" CPU per simulated second; 713 strokes in 57 s; one dense quarter-second gesture 1,232 s |
| claude-paint | No velocity solver; two-band closed-form leveling with yield stress; solvent evaporation/spread; per-pixel cure clock in simulated minutes (Open/Setting/Tacky/Dry); skin wrinkling, craquelure | 3-channel KM (engines < 9); 38-band KM 380–750 nm with Sochorová–Jamriška latent mixing (engines 9/10); measured pigment data (Revigo and others) | Wet-over-dry KM composite, gloss haze, relief shading, lit "gallery" view | 600×300 sketch: paint chunk 1,129 ms, day-long wait 61 ms, point probe 0.075 ms |
| paintscript | None; leveling is a render-side term; explicit `dry(region?)`, no time model | 8-band KM 400–700 nm from sRGB; no pigment data | Lambert + Blinn sheen; matte, satin, varnish | README sample: 400 strokes in 104 ms |
| oilpaint | Post-stroke settling by `body`; knife film flow; `dry()` all-or-nothing, no time model | 24-band KM 400–700 nm, RGB-derived via Burns; `Paint.from_optics` accepts measured spectra | Relief shading, soft cast shadows, occlusion, GGX-type highlights | ms per small stroke, ~0.1 s large/knife; 800×600 lit render ~0.25 s; 0.35 KB/px |
| paint-sim-3d | Herschel–Bulkley thin film, Cox–Voinov contact line, implicit CG step; curing raises yield stress (README claim) | 16-band KM + Saunderson (README claim) | GGX, horizon shadows, micro-detail, offline render, Blender export | nf |
| pigmentlab | 240 Hz step; leveling pass on a wet window; separate watercolor sim; drying is a discrete bake | RGB KM, 10 pigments; data source not stated | GPU lighting from height map | nf (watercolor test suite ~6 min) |
| paintwheel | Shallow-water fluxes, Marangoni, pinned contact line, imbibition, backruns, drips, salt; 3 substeps per frame | KM with RGB K/S from mass tone and undertone; 26 named paints | Per-cell KM over tinted paper, wet darkening, metallic layer; relief lighting nf | 729k cells / 3.9M px per frame on iPad; no fps figure |
| libmypaint | nf (`dtime` drives dab rate and speed inputs only) | RGB(A); `paint_mode`: 10-band upsampling + weighted geometric mean per band (not K/S) | None | None (qualitative `PERFORMANCE` file) |

## Interface, limitations

| Engine | Agent / script interface | Feedback | Log / replay / undo | MCP | Stated limitations |
|---|---|---|---|---|---|
| wetpaint | 26 JSON ops over stdin, TCP, browser | `render` PNG, `pixel` RGBA, `state` | Snapshot undo (limit 32); seeded deterministic strokes; no stroke log | Yes (stdio, one tool per op) | No pen tilt, no per-bristle pickup, no paint load/run-out, heightmap not in physical units, no replay CLI |
| Pinsel | Python library | PNG, preview, raking-light render; arrays, `wetness()`, `load_level` | In-memory checkpoint/undo/restore; `.npz` save; no journal | No | Memory; tiled storage not done; no oil drips; cross-platform pixel differences |
| mobicat-paint | MCP tools `new_canvas`, `paint` (1–64 validated actions), `observe`, `inspect_studio`, `checkpoint`, `resume`, `export_png`, `timelapse`, `replay_3d`; `.paint` text score language | PNG crops; per-ms meter CSV; volume audit | JSON action-list checkpoints replayed through physics; JSONL sketchbook with SHA-256 replay check; `fork()` preview trials | Yes (stdio, `artist_server.py`) | Uncalibrated coefficients, no measured spectra, same-cell colors mix instantly, no full-board 3D free surface |
| claude-paint | `paint(lua)`, `look`, `probe`, `note`, `status`, `log`, `reference`, `reference_list` (in `tools.json`), plus further tools in sibling files | Inline PNG looks; numeric probe | No undo; failed chunk changes nothing; append-only Lua log replays deterministically; SHA-256 checkpoints; scratch canvas | Yes (stdio; HTTP variant) | Thinner omissions; many values "estimates"; accepted replay drift |
| paintscript | JS "passages" in a sandbox; API emitted as TypeScript declarations; CLI | Per-stroke result, run review statistics, `at`/`lit`/`wet`/`height`, `diff`, views | Atomic runs (tile undo), dry runs, `revert`, JSONL journal, exact replay, timelapse GIF | No (docs say so) | One wet film; journals replay exactly only under their engine version |
| oilpaint | Python library | `color_at`, `thickness`, `wet_thickness`, `reflectance`, `surface_height` | `copy()` and pickle only | No | No bristles, no drying over time, two wet layers, RGB-derived optics |
| paint-sim-3d | CLI: `--auto N --script <scene>`; built-in procedural painters | PNG shots, snapshots, mass report | Snapshots | No | nf |
| pigmentlab | JSON scenarios (timed press/move/release, dip, dry, checkpoint, undo) run headless against baseline PNGs | Baseline PNG comparison | Session recorder; snapshot undo | No | nf |
| paintwheel | None (interactive PWA); headless Playwright test drivers | n/a | JSON session log with replay; region-snapshot undo | No | Half-float fallback; swapping a pan recolors earlier strokes |
| libmypaint | C API: `stroke_to`, `begin_atomic`/`end_atomic`, `get_color` | Dirty rectangles; `get_color` | No undo; `get_state`/`set_state` | No | Spectral mode unreliable at very low alpha; uint15 not float |

# Papers and references cited by these repos (deduplicated)

Listed as the repos name them; where a repo gives no title, none is supplied here.

| Reference | Cited by |
|---|---|
| Kubelka & Munk 1931 | wetpaint (cited); named without citation in Pinsel, paintscript, oilpaint, mobicat-paint, claude-paint, paint-sim-3d, pigmentlab, paintwheel |
| Duncan 1940 | wetpaint |
| Haase & Meyer 1992 | wetpaint |
| Sugita & Takahashi 2015 (RYB model) | wetpaint |
| Curtis et al., "Computer-Generated Watercolor", SIGGRAPH 1997 | Pinsel, paintwheel, claude-paint |
| Hertzmann, "Painterly Rendering with Curved Brush Strokes of Multiple Sizes", SIGGRAPH 1998 | Pinsel, wetpaint (roadmap) |
| Jakob & Hanika 2019 (spectral upsampling) | Pinsel |
| Wyman, Sloan & Shirley 2013 (analytic CIE 1931 fit) | Pinsel |
| S. A. Burns, "Generating reflectance curves from sRGB triplets" | oilpaint |
| Sochorová & Jamriška, "Practical Pigment Mixing for Digital Painting", ACM TOG 40(6), 2021 | claude-paint |
| spectral.js 3.0 (van Wijnen) | claude-paint |
| Geldof et al., Heritage Science 6:17, 2018 (Revigo) | claude-paint |
| Deborah, "Hyperspectral Pigments", 2022 | claude-paint |
| Pallipurath et al. 2016 | claude-paint |
| Otero et al., Heritage Science 5:46, 2017 | claude-paint |
| Golden Artist Colors, Just Paint, 2021 | claude-paint |
| LBNL Pigment Database | claude-paint |
| Named in claude-paint research notes (found by grep): Orchard leveling; Herschel–Bulkley/Bingham; Lucas–Washburn; Archard; Bowden–Tabor; Kallmes & Corte 1960; Alava & Niskanen 2006; Niskanen 2008; Mecklenburg 2005; Mayer, "The Artist's Handbook"; Bucklow 1997; Karpowicz 1989 | claude-paint |
| Chu & Tai, "MoXi", SIGGRAPH 2005 | paintwheel |
| Van Laerhoven & Van Reeth, CGI 2004 | paintwheel |
| Stuyck et al., "Real-Time Oil Painting on Mobile Hardware", CGF 2017 | paintwheel |
| DiVerdi et al., "Painting with Polygons", TVCG 2013 | paintwheel |
| Lekner & Dorf, Applied Optics 1988 | paintwheel |
| Jensen, Legakis & Dorsey, EG Workshop on Rendering 1999 | paintwheel |
| Corel patent US 9,240,063 | paintwheel |
| Adobe Research article on Fresco's "Iris" engine | paintwheel |
| Mironova et al., Sensors 20, 6269 (2020) | mobicat-paint |
| Ranquet et al., Nature Communications 14 (2023); Ranquet KIT thesis | mobicat-paint |
| Gülzow et al., Applied Sciences, doi:10.3390/app10103396 | mobicat-paint |
| Lee, Olsen, Gooch, "Interactive 3D Fluid Jet Painting" (2006) (bundled PDF) | paint-sim-3d |
| "Pollock avoided hydrodynamic instabilities to paint with his dripping technique" (bundled PDF; author not in metadata; README names "Palacios et al.", link unconfirmed) | paint-sim-3d |
| Z. Herson et al., Computer Graphics Forum 45(2), Eurographics 2026 (bundled PDF; title not extracted) | paint-sim-3d |
| Cox–Voinov, Herschel–Bulkley, Saunderson, GGX (named in README, no citation) | paint-sim-3d |
| Meier, "Painterly Rendering for Animation", SIGGRAPH 1996 | wetpaint (roadmap) |
| Bénard et al., "Stylizing Animation by Example", SIGGRAPH 2013 | wetpaint (roadmap) |
| Bénard et al., "A Dynamic Noise Primitive for Coherent Stylization", 2010 | wetpaint (roadmap) |
| Montesdeoca et al., "Art-directed Watercolor Stylization of 3D Animations in Real-time", 2017; MNPR framework | wetpaint (roadmap) |
| Bousseau et al., "Interactive Watercolor Rendering with Temporal Coherence and Abstraction", NPAR 2006 | wetpaint (roadmap) |
| Schmid et al., "OverCoat: An Implicit Canvas for 3D Painting", SIGGRAPH 2011 | wetpaint (roadmap) |
| Whited et al., "BetweenIT", 2010 | wetpaint (roadmap) |
| "the GLHS paper" (no full citation) | libmypaint |
| W3C compositing specification; Wikipedia YCbCr | libmypaint |
| Drepper 2007, "What Every Programmer Should Know About Memory"; NVIDIA OpenCL Best Practices Guide | libmypaint |

No citation was found for: wetpaint's fluid kernels; libmypaint's spectral tables and weighted-geometric-mean mixing; pigmentlab (Kubelka–Munk named only); paintscript (Kubelka–Munk and OKLab named only).

# Not examined

General: nothing was built or run; no behavior was observed, and no performance figure was measured. Git history beyond each shallow clone's single commit was not read. No repo outside the ten listed was cloned.

- **wetpaint:** `crates/app/src/ui.rs`, `app.rs`, `gpu.rs`, the WGSL shaders; `crates/fluid-gpu` beyond its header and bench example; `crates/compose` (the "27 blend modes" figure is a README claim), `crates/color`, `crates/preset`; in `crates/doc`: `filters.rs`, `psd.rs`, `shadow.rs`, `metallic.rs`; in `crates/brush`: `tip.rs`, `path.rs`, `ruler.rs`, `curve.rs`, and the smudge/blend/liquify/clone branches of `Brush::apply`; the full command and settings-key lists in `agent.rs` (only the `OPS` table was read in full).
- **Pinsel:** bodies of `tools.py`, `pastel.py`, `monotype.py`, `painterly.py`, `_kernels.py`; most Rust kernels beyond `paste.rs`; `RUST_PORTING_GUIDE.md`, `RUST_PORT_REVIEW_DEREK.md`; tests, examples, `install.py`; the use of `Ground.sizing` was not traced.
- **mobicat-paint:** read from docs only: `tuft/`, `practice/`, `tutorials/`, `oil_demo/`, most of `studio/*.py`, `studio/coupled.h`. Not read line by line: `rod.h`, `elastic.h`, `fiber-contact.h`, `oil-brush.h`, `local-oil.h`, `reconstruction.h`, `filaments.h`, `motor.h`, `pads.h`, `flow.h`, `solve.h` past line 150. Not read: `desk.html`/`desk.py`, individual tests, `SPATIAL.md`, `ROUTING.md`, `PRACTICE.md`, `COUPLING.md`, and `STUDIO8.md`, `STUDIO12.md`, `MILESTONE5/13/14.md`, `PAINTING.md` beyond grepped passages.
- **claude-paint:** body of `bristle::exchange`, `drying::bake`; `thinner.rs`, `skin.rs`, `crack.rs`, `rag.rs`, `pastel.rs`, `graphite.rs`, `palette.rs`, `engine7/`, `mixer/model.rs` (skimmed or header only); `crates/easel/src/api.rs`, `session.rs`; `harness/painter`, `harness/agy`, `harness/delve-bot`, `harness/easel_mcp/REMOTE.md`; `atelier/`, `studio/`; `experiments/watercolor`; most of `notes/` including `notes/research/*` bodies. The machine behind its timing figures was not found.
- **paintscript:** `lay-stroke.ts` beyond its first 60 lines and constants; bodies of `painting.ts`, `vocabulary.ts`, `sandbox.ts`, `reference.ts`, `view.ts`, `journal.ts`; changelog, tests, examples.
- **oilpaint:** most of `_engine.py`; bodies of `stroke.py`, `_knife.py`, `brush.py`, `surface.py` (surface and brush behavior taken from the README, marked as such); the successor repo `joce/murex`.
- **paint-sim-3d:** all shader and Rust bodies (the README is the source for the physics claims); `src/session.rs`; most of the design spec; PDF contents beyond title metadata.
- **pigmentlab:** shader bodies, watercolor internals, the drip module, the meaning of the 8 paint channels, four of the ten pigment names.
- **paintwheel:** bodies of `js/shaders.js` and `js/main.js` (physics description rests on the README plus structure and comments of `sim.js`, `brush.js`, `pigments.js`, `logbook.js`); `test/*.html`, `tools/*.js`.
- **libmypaint:** the `mypaint/mypaint` application repo, so MyPaint 2.x app-side pigment layer compositing is not covered; `gegl/`, `fastapprox/`, `mypaint-symmetry.c`, `operationqueue.c`, `mypaint-mapping.c`, `doc/`; most of `mypaint-brush.c` and `mypaint-tiled-surface.c`; `tests/` beyond file names.
