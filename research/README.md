# Research notes: simulated art media and agents that use them

Compiled 2027-01-01. A neutral collection of what published papers, patents,
conservation and materials sources, and open-source code say. It contains no
plan and no recommendations.

A separate [brushstroke reference study](stroke-reference/README.md) compares
filmed marks with Bottega renders and recommends changes to the simulator.

## Files

| File | Covers | Words |
|---|---|---|
| [brush.md](brush.md) | Brush models (simulated bristles, measured tables, scanned strokes), paint transfer between brush and canvas, three patents | 12,800 |
| [fluid.md](fluid.md) | Paint as a fluid: thick and thin paint models, pigment mixing, Kubelka–Munk; yield-stress films, coatings rheology, drying | 12,200 |
| [surfaces.md](surfaces.md) | Canvas, wood panel, cardboard and paper: structure, texture, absorbency; absorption physics; how commercial software represents supports | 14,100 |
| [deformation-and-failure.md](deformation-and-failure.md) | How supports deform and fail under tools, pressure and moisture; paint and drawing-layer failures; time and process constraints per medium; how wood resists indentation by tool shape, depth and speed | 49,600 |
| [other-media.md](other-media.md) | Graphite, charcoal, pastel, ink, woodblock and relief printing, lithography: physical process and simulation work | 42,300 |
| [engines.md](engines.md) | Ten open-source paint engines read at code level, including four with agent interfaces | 19,700 |
| [agent-loop.md](agent-loop.md) | Models drawing and painting through tools with visual feedback; stroke planning; model judges of artwork | 26,100 |
| [pigment-and-liquid.md](pigment-and-liquid.md) | Pigment particles in a liquid: viscosity against solids fraction, pigment volume concentration, how artists change the ratio, drying and curing, particle motion in a drying film | 6,700 |
| [particles-in-porous-surfaces.md](particles-in-porous-surfaces.md) | A particle-laden liquid meeting a porous surface: wicking, filtration, pore structure, sizing, pressure-driven penetration, spread, staining | 6,600 |
| [dry-particles-on-rough-surfaces.md](dry-particles-on-rough-surfaces.md) | Dry media with no liquid: how a stick sheds material, where particles land, what holds them, how force moves or removes them | 6,400 |
| [yield-stress-and-leveling.md](yield-stress-and-leveling.md) | Six papers read from supplied copies: measured rheology of white oil paints, leveling with and without a yield stress, a review of yield-stress fluids, a real-time thin-film paint model, clay in pencil cores | 3,900 |
| [leveling-recovery-colors-and-methods.md](leveling-recovery-colors-and-methods.md) | Three gaps in the leveling note: how paint regains stiffness after shear, measured yield stress for colors other than white and for different loadings, and methods that level a yield-stress film on a height map (including claude-paint's) | 6,500 |
| [furrows-and-side-ridges.md](furrows-and-side-ridges.md) | What a tool leaves in wet, stiff paint: bristle furrows and whether they close behind the hair, ribbing, wet hairs clumping, paste pushed ahead of a blade and out at its ends, pressing and lifting a plate, and the rules paint programs use | 6,000 |
| [graphite-saturation-sheen-and-grooves.md](graphite-saturation-sheen-and-grooves.md) | Gaps in the graphite notes: how much graphite paper takes and what repeated passes add, gloss and optical constants, how graphite drawings are lit, erasing, the groove a firm stroke presses into paper, tip wear and lead strength, hand forces, two patents with deposit models; added later: lead recipe and shine, light absorbed per graphite layer, measured lead hardness by grade | 8,300 |
| [bristle-drying-paper-and-brush-capacity.md](bristle-drying-paper-and-brush-capacity.md) | A second pass over the gaps below: pig bristle thickness, structure and tensile figures; drying class by color for one brand of oil paint; thickness and Bendtsen roughness of watercolor sheets from data sheets; weighed tests of what a watercolor brush holds, gives up and keeps; yield stress of two acrylic colors; the resolution reached by scanners used on paintings; and the searches that found nothing | 4,100 |
| [flow-fields.md](flow-fields.md) | Strokes that follow a direction field: an essay on flow fields in generative art and a notebook that reproduces it | 900 |
| [color-mixing.md](color-mixing.md) | Studio advice on mixing oil colors, and which of it holds in this engine, measured; how the pigments were fitted | 900 |
| [color-and-palettes.md](color-and-palettes.md) | Limited palettes, pigment properties in mixing, mixing practice, harmony and value structure, rule-based palette generation, color wheel models | 9,100 |
| [composition.md](composition.md) | Value structure, focal point, placement rules and what studies found, edges, depth, shape design, still life, computational measures, beginner faults | 9,000 |
| [brush-and-procedure.md](brush-and-procedure.md) | Brush shapes and hair, making marks, order of work in direct and layered painting, thinning, edges, filling areas, economy, faults in execution | 11,000 |
| [pigment-data-sources.md](pigment-data-sources.md) | Measured and published data on artists' paints: which sources hold absorption and scattering, which hold reflectance or display color only, and their terms | 3,600 |
| [stillwet-experiments-and-materials.md](stillwet-experiments-and-materials.md) | The stillwet.art site for the claude-paint project: its forty experiment rounds and what each changed, the tubes, piles, brushes, rag and clock a painter works with, the studio notes, physics note and sketchbook painters were given | 3,200 |

Each file ends with comparison tables, a source list marked by how much was
read, and a list of what was not found or not accessible.

## How these were compiled

- Ten separate research passes, one per file for the first ten files, each run by an AI agent. Some of
  the first seven delegated sections to further passes; the last three
  (pigment and liquid, porous surfaces, dry particles) did not.
- `color-and-palettes.md`, `composition.md` and `brush-and-procedure.md`
  cover painting practice in the Western oil tradition, not materials. Each
  was one pass by an AI agent with no delegated passes. Their tags were not
  re-verified. In `brush-and-procedure.md` no source was read in full, and
  quotes from web pages came through a fetch tool's extract, so they are
  unchecked against the pages themselves.
- `stillwet-experiments-and-materials.md` was compiled separately, from the
  public site's pages read directly, with no delegated passes. It adds to
  section (d) of `agent-loop.md`.
- `yield-stress-and-leveling.md` was compiled separately, from six PDFs
  supplied for reading, with no delegated passes. Earlier files point to it
  where it supersedes a "not accessible" entry.
- `furrows-and-side-ridges.md` was compiled separately, by one delegated
  pass, from open copies found online. Most of its measurements are for clay
  and gels, not paint, and each source is marked with its material. A sample
  was re-checked against the saved texts afterward; the file lists which.
- `graphite-saturation-sheen-and-grooves.md` was compiled separately on
  2027-01-02, by one delegated pass, from open copies found online. No source
  found measures the groove a graphite pencil leaves; its groove figures are
  for ballpoint and other pens and are marked so. A sample was re-checked
  against the saved texts afterward; the file lists which. Its sections
  marked "added 2027-01-02" came later, from supplied papers and separate
  searches, and say how each source was read.
- `leveling-recovery-colors-and-methods.md` was compiled separately, by one
  delegated pass, from open copies found online. Many of its numbers were read
  by eye from figures and are marked so. A sample of its figures was
  re-checked against the saved texts and code afterward; the file lists which.
- Sources were read as full text where accessible. Every file states per
  source whether it was read in full, in part, as an abstract only, or not
  reached.
- Tags used inside the files:
  - `[read]`: seen in the source itself.
  - `[read†]` and variants such as `[read-fetch]`, `[read, snippet]`,
    `[read, OCR-corrected]`: reported by a delegated pass or taken from an
    extraction; each file's legend defines its own variants.
  - `[secondary]`: from a summary, not the source.
  - `[secondary: claude-paint notes]`: taken from that project's research
    notes without checking the original.
  - `[estimate]`: the source itself calls the value an estimate.
- No code from any repository was built or run. Performance figures are the
  sources' own claims.

## Verification status

- Two figures were re-checked against the downloaded paper text after
  compilation and matched: the EASEL best-agent and mean-color-fill scores
  (0.535 and 0.534), and the 145 FPS figure in Chu et al. 2010.
- Nothing else has been independently re-checked. Tags set by delegated passes
  were not re-verified by the pass that assembled each file.
- `other-media.md` flags three formulas as garbled in extraction, in place.
- `yield-stress-and-leveling.md` held two formulas rebuilt after garbled
  extraction (the brushmark yield stress and the slump shape). Both were later
  confirmed on the typeset pages.
- No PDF figures or images were viewed for `agent-loop.md`. For
  `yield-stress-and-leveling.md`, selected figures and equation pages of four
  papers were viewed later; the file says which, and tags what was read by
  eye.

## Gaps remaining across all files

Brush
- Measured stiffness by hair type (hog, sable, synthetic): none found.
- DiVerdi et al. 2010 and DiVerdi 2012: abstracts only.
- Okaichi's painting-knife paper: secondary descriptions only.
- Post-2017 brush simulation: only Wu et al. 2018 surfaced.

Fluid
- No graphics paper found that applies a Bingham or Herschel–Bulkley law to a
  canvas height field.
- Van Laerhoven and Van Reeth 2005: not accessible; secondary only.
- Measured rheology of artists' oil paint: Salvant Plisson et al. 2014 (white
  paints only, four figures read by eye) and Ranquet's work on ultramarine and lead
  white (values mostly read from figures).
- Weidner 2020 (leveling of a drying film): manuscript read in part; its
  yield stresses stop at about 0.04 Pa, far below the 4–540 Pa measured for
  artists' white oil paints.
- Recovery of yield stress over time after shear in artists' oil paint: not
  found. Nearest data are an elastic modulus against waiting time for white
  oil paint (Salvant Plisson et al., read from a figure), and curves for
  carbon black in linseed varnish and for printing inks; see
  `leveling-recovery-colors-and-methods.md`.
- Measured rheology of earth, cadmium, cobalt or phthalocyanine oil paints,
  and of pigmented oil paint thinned with solvent: not found.
- Measured depth and spacing of brushmarks against paint, brush or film
  thickness; measured height of the ridge beside a brush or knife stroke;
  any experiment on how paste pushed by a tool of finite width splits between
  ahead and sideways: not found. See `furrows-and-side-ridges.md`.
- A published solver joining a 2D height field, surface tension, a yield
  stress and structure recovery: not found.
- Orchard 1962, Overdiep 1986, Eley's review, Kristiansen 1992, Seeler et al.
  2017, You et al. 2013: not obtained.

Surfaces
- Weave relief height; roughness of primed canvas or grounds.
- Porosity of gesso and grounds.
- Contact angles of linseed oil; sources disagree on its surface tension
  (25–44 mN/m).
- Oil penetration depths, times and halo widths in canvas, board or gesso.
- Cobb or oil-absorbency values for artists' materials.
- Profilometry of artists' papers. Thickness of three watercolor sheets and
  one Bendtsen roughness are now in
  `bristle-drying-paper-and-brush-capacity.md`.
- Cardboard roughness, flat crush, washboarding depth.
- No procedural canvas height-field paper found.
- Full MoXi paper and Irawan and Marschner not reached in this pass (MoXi was
  read in full in the fluid and other-media passes).
- AIC wiki, MITRA and Natural Pigments pages were blocked.

Deformation and failure
- Pencil indentation depth against force and hardness grade.
- How much graphite, charcoal or pastel paper tooth holds before it stops
  accepting more.
- Etching-press and baren pressures; plate-mark depth.
- Scrub or lift counts and wet-expansion percentages for watercolor papers.
- Oil open time; a thickness threshold for wrinkling. Drying class by color
  for one brand is now in `bristle-drying-paper-and-brush-capacity.md`;
  touch-dry time by measured thickness for named pigments is still not found.
- "Mud" from overmixing; sinking-in.
- Janas 2022, Lindner, Hedley: not accessible.

Other media
- No material model of charcoal found; no simulation of lithography found.
- Van Haevre's pastel model: abstract only.
- Not obtained: Murakami, Takagi, Bleser, four early Mizuno papers,
  Kunii/Guo/Lee ink papers, the Tamarind Book.
- No measurements found for charcoal particle size or wear, graphite sheen,
  baren or press pressure, or fixative color change.

Engines
- paint-sim-3d and paintwheel: physics described mostly from their READMEs.
- MyPaint 2.x application-side compositing (a separate repository): not read.
- `joce/murex`, named as the successor to oilpaint: not examined.

Agent loop
- EASEL's repository was empty and its supplement is not in the PDF, so
  parameter ranges and defaults are not stated.
- No source found that measures how well vision-language models judge tonal
  value.
- No controlled comparison found of self-critique against a separate critic
  for images.

Pigment and liquid
- Salvant Plisson et al. 2014 (rheology of white oil paints): now read; see
  yield-stress-and-leveling.md. It gives yield stress against pigment loading
  for zinc white and lead white as power-law exponents; the curves themselves
  are in figures that were not viewed.
- No flow curve against pigment loading for any other artists' paint.
- No composition data for gouache, artists' acrylic or bottled ink.
- No through-dry or wrinkling thresholds; no pigment settling speeds.
- No simulation found that derives rheology from pigment volume fraction.
- Handprint figures were read from a machine-translated mirror.

Particles in porous surfaces
- Porosity and permeability of gesso; pore sizes of artists' canvas.
- Measurements for watercolor paper and washi.
- Effects of gelatin, rabbit-skin glue, dosa and acrylic size.
- Baren, knife and brush pressures.
- Particle sizes of sumi and lead white.
- Diffusion wet-on-wet; controlled lifting tests.

Dry particles on rough surfaces
- How much dry media a paper's tooth holds before it accepts no more.
- Deposit against load for charcoal, pastel and chalk.
- Charcoal particle size.
- Graphite: 60° gloss, film thickness against passes, eraser removal
  rates and lead hardness by grade (two brands) are now in `graphite-saturation-sheen-and-grooves.md`. Still not
  found: mass per area, the darkest value each grade reaches, reflectance by
  angle, groove depth from a pencil by force and grade, groove recovery,
  and any measurement of shine against the oil or wax in the lead.
- Fractions moved by blending and lifting; effect of humidity.
- Only four short sources were read in full. The search tool refused four
  queries (roughness capture, particle simulation, touch transfer, humidity
  and adhesion), listed in the file, so those areas are under-searched.

## Earlier leads not yet read in full

Found in the first two search passes and not covered by a full read above:
Paint Transformer and Stylized Neural Painting beyond their method sections;
Adobe Fresco and Expresii beyond public product pages; Corel Painter beyond
its help pages and the two Zimmer patents.

Painting practice
- No primary text read for Carlson, Payne, Loomis, Itten, Chevreul, Hawthorne
  or Schmid; their claims are second-hand.
- No study found that tests value massing, notan, value count, "muddy" mixes
  or dominant and accent proportions.
- No source found that chooses real pigments from a subject by computed gamut.
- Little on the physical handling of a stroke (pressure, angle, pulling
  against pushing, where the brush is loaded).
- No measurement found of the force an artist puts on a brush, of the number
  of hairs in an artists' brush, or of the paint a bristle brush holds and
  keeps in oil; searches are listed in
  `bristle-drying-paper-and-brush-capacity.md`, which holds pig bristle
  thickness (185–380 µm) and weighed tests of watercolor brushes.
- No authoritative chart of brush size against canvas size.
