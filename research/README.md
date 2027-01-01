# Research notes: simulated art media and agents that use them

Compiled 2027-01-01. A neutral collection of what published papers, patents,
conservation and materials sources, and open-source code say. It contains no
plan and no recommendations.

## Files

| File | Covers | Words |
|---|---|---|
| [brush.md](brush.md) | Brush models (simulated bristles, measured tables, scanned strokes), paint transfer between brush and canvas, three patents | 12,800 |
| [fluid.md](fluid.md) | Paint as a fluid: thick and thin paint models, pigment mixing, Kubelka–Munk; yield-stress films, coatings rheology, drying | 12,200 |
| [surfaces.md](surfaces.md) | Canvas, wood panel, cardboard and paper: structure, texture, absorbency; absorption physics; how commercial software represents supports | 14,100 |
| [deformation-and-failure.md](deformation-and-failure.md) | How supports deform and fail under tools, pressure and moisture; paint and drawing-layer failures; time and process constraints per medium | 48,800 |
| [other-media.md](other-media.md) | Graphite, charcoal, pastel, ink, woodblock and relief printing, lithography: physical process and simulation work | 42,500 |
| [engines.md](engines.md) | Ten open-source paint engines read at code level, including four with agent interfaces | 19,700 |
| [agent-loop.md](agent-loop.md) | Models drawing and painting through tools with visual feedback; stroke planning; model judges of artwork | 26,100 |

Each file ends with comparison tables, a source list marked by how much was
read, and a list of what was not found or not accessible.

## How these were compiled

- Seven separate research passes, one per file, each run by an AI agent; some
  passes delegated sections to further passes.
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
- No PDF figures or images were viewed for `agent-loop.md`.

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
- Measured rheology of artists' oil paint: one study found (Salvant Plisson et
  al. 2014), not accessible; its values come from search snippets.
- Weidner 2020 (leveling of a drying film): abstract only.

Surfaces
- Weave relief height; roughness of primed canvas or grounds.
- Porosity of gesso and grounds.
- Contact angles of linseed oil; sources disagree on its surface tension
  (25–44 mN/m).
- Oil penetration depths, times and halo widths in canvas, board or gesso.
- Cobb or oil-absorbency values for artists' materials.
- Caliper and profilometry of artists' papers.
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
- Oil open time; a thickness threshold for wrinkling.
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

## Earlier leads not yet read in full

Found in the first two search passes and not covered by a full read above:
Paint Transformer and Stylized Neural Painting beyond their method sections;
Adobe Fresco and Expresii beyond public product pages; Corel Painter beyond
its help pages and the two Zimmer patents.
