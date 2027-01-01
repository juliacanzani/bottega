# Dry particles on a rough surface

Compiled 2027-01-01. A neutral collection of what sources say about how solid drawing sticks shed material onto textured surfaces, where the particles go, what holds them, and how force moves or removes them. It contains no plan and no recommendations.

It adds the particle and contact mechanics that the other files in this folder lack. It does not repeat what they already record: the Sousa & Buchanan pencil model, Archambault et al. 2026 on pencil-drawing physics, Sauvage et al. on pastel adhesion under vibration, eraser studies, and charcoal and pastel composition (see [other-media.md](other-media.md) and [deformation-and-failure.md](deformation-and-failure.md)).

Tags: `[read]` seen in the source itself; `[secondary]` from a summary or search snippet; `[estimate]` only where the source calls it an estimate. Bracketed keys point to the source list at the end.

## A. How a stick sheds material

### A1. Wear laws

- Archard's form as used for pencil drawing: V/(F_N L) = K/σ_p (V wear volume, F_N normal load, L sliding length, σ_p lead hardness, K wear coefficient) [ARCH] [read]. The measured pencil values are summarized in the other files.
- A molecular-dynamics study of a model glass notes that Archard's linear law "is far from universally applicable in terms of material systems and loading regime". In single-asperity sliding at very low loads, "atomic wear" is usually written as a thermally activated, stress-assisted (Eyring-like) rate, which departs from Archard [YANG] [read]. It does not concern drawing materials.

### A2. Graphite transfer films, shear, and humidity

- Graphite "failed to lubricate in vacuum and it wore out into fine dusts due to the strong cohesion between its planes" (Savage, late 1940s). The high wear and friction "immediately disappeared" in the presence of water vapor, oxygen, alcohol or alkanes [ALAZ] [read].
- The same review reports that X-ray diffraction showed the interlayer spacing does not change in the presence of oxygen or water, which rules out the older explanation that vapor wedges the layers apart. The model it describes as supported (Deacon and Goodman): basal planes have low surface energy but do not slip easily because of high adhesion at the plane edges, and adsorbed molecules reduce edge energy [ALAZ] [read].
- It also reports that sp2-bonded carbons that are not layered graphite also give low friction in humid air [ALAZ] [read].
- A 2022 microtribometry study of a commercial graphite solid lubricant [MORS] [read]:
  - Lubrication requires transfer of the lubricant onto the counterbody when only one side is coated at the start. At 1 GPa a transfer layer was visible in all experiments; at low load "only little material transfer was observed".
  - Raising relative humidity from ≤5% to 24% RH lowered the friction coefficient from 0.14 to 0.10, then a plateau near 0.1 above 24% RH. At 50 MPa and ≤5% RH it was 0.28. Below 37% RH, a thin carbon layer stayed in the wear track.
  - Sliding turned the graphite into turbostratic carbon (2–10 nm features), so the authors reject both the simple "deck of cards" picture and the unmodified adsorption model.
- These are metal or ceramic contacts at MPa–GPa pressures, not a pencil on paper. A humidity effect on pencil deposit rate: nothing found.

### A3. Load, strokes, and deposit thickness

- A 10B pencil drawing on the back of photo print paper (a thin resin layer over cellulose) showed a "pencil drawing layer of ∼2 µm" in SEM cross-section. The authors add that pencil "can hardly draw" on very smooth coated inkjet papers [KANE] [read].
- An automated plotter stroking HB and 8B pencils on Whatman no. 1 filter paper held an average force of 2.1 N (±0.05 N) over more than 300 strokes. At 50 strokes, energy-dispersive X-ray analysis gave carbon 72.1% for automated and 68.2% for hand strokes, with much larger scatter for hand strokes [STROKE] [read]. Mass per stroke was not found in the passages read.
- Studies of pencil electrodes report that electrical resistance stops falling much after some number of strokes: "no significant" further decrease beyond 100 strokes in one, little after 50 in another; sheet resistance fell from about 10 kΩ/sq at the first cycle to about 160 Ω/sq at the 15th in a third [secondary: search summary]. Resistance is a proxy for connected graphite, not a measure of optical or mass saturation.

### A4. Composition by grade

A table of lead composition (carbon / clay / wax, %) reproduced in [KANE] from its reference 14 [read, as a reproduction]:

| Grade | 9H | 8H | 7H | 6H | 5H | 4H | 3H | 2H | H | F | HB | B | 2B | 3B | 4B | 5B | 6B | 7B | 8B | 9B |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Carbon | 41 | 44 | 47 | 50 | 52 | 55 | 58 | 60 | 63 | 66 | 68 | 71 | 74 | 76 | 79 | 82 | 84 | 87 | 90 | 93 |
| Clay | 53 | 50 | 47 | 45 | 42 | 39 | 36 | 34 | 31 | 28 | 26 | 23 | 20 | 18 | 15 | 12 | 10 | 7 | 5 | 2 |
| Wax | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 | 5 |

Manufacturers differ, and [ARCH] notes that grades are not defined by a standardized mechanical test [read].

### A5. Chalk

- Chalk marks on a blackboard show stick-slip. A stick held at an obtuse angle to the direction of motion sticks, slips and sticks again, leaving a broken line; a tighter grip gives shorter slips [RAB] [read].
- A dynamics paper treats the dotted line from a pushed chalk as "sprag-slip" oscillation with lift-off and impact each cycle, linked to the Painlevé paradox; its figure shows that increased normal force changes the trace [CHAMP] [read].
- Chalk squeal is attributed to a powder layer about 0.3 mm thick sliding over the surface [secondary: search summary of a ResearchGate paper].
- Reported chalk consumption, all secondary and not comparable: 3.20 g (eggshell chalk) versus 0.20 g (commercial) over 50 strokes; about 20.35 ± 5.4 g per 30 minutes of continuous writing [secondary: search summaries].
- Chalk dust size, secondary and conflicting: 150–400 nm (gypsum) and 800–1500 nm (carbonate) in one study; dominant airborne 2.5–10 µm in another; writing-dust medians from about 5 µm to 78 µm in a third [secondary].
- Wear rate of chalk in mass or volume per distance versus load: nothing found in a source opened. Queries: "wear of chalk on blackboard measured mass loss per sliding distance load physics paper"; "writing chalk tribology blackboard wear rate chalk calcium sulfate deposition study"; "chalk on blackboard friction stick-slip chalk wear particles deposited line study pdf"; "classroom chalk writing mass consumed per length of line dust particle size gypsum calcium carbonate chalk measurement study".

### A6. Measured deposited mass versus load

For charcoal, pastel, conté and colored pencil: nothing found. For graphite, only the wear volumes of [ARCH], already covered elsewhere. Blau & Gardner 1996 (*Wear* 197: 233–241) remains abstract only: transfer of wear particles to paper correlated with core hardness in two of three paper types [secondary].

## B. Where particles land on a rough surface

### B1. Real contact area and load

- For elastic solids with random roughness, real contact area A rises linearly with load at small load and approaches the nominal area A₀ at high load. Persson theory gives A/A₀ = erf(1/(2√G)) and, for small pressure, A/A₀ ≈ p/(πG)^½, where p is the (normalized) squeezing pressure and G depends on the roughness spectrum and elastic modulus (see the source for its definition) [YP] [read].
- At low load, existing contact spots grow and new ones form so that the pressure distribution and spot-size distribution stay the same [YP] [read].
- The mean gap between surfaces falls with p as p ∝ exp(−ū/u₀). The Greenwood–Williamson and Bush theories predict a different dependence, p ∝ ū^(−a) exp(−bū²) (a = 5/2 for Greenwood–Williamson), which [YP] says does not match [read].
- The results assume elastic, non-fibrous solids. A Greenwood–Williamson style model for fiber networks: nothing found (see query list in Gaps).

### B2. Contact fraction measured on paper

- The FOGRA-KAM instrument measures the fraction of paper surface in optical contact with a glass prism under pressure. Handsheets from three mechanical pulps were measured at 2.5, 5.0 and 7.5 MPa, calendered and not; the plotted contact fractions lie on an axis of 0–40% and increase with pressure (values are only in a figure) [SINGH] [read].
- Parker Print-Surf roughness of the same sheets fell with clamping pressure from 1 to 7 MPa; calendered sheets were smoother and less compressible. The two methods ranked the pulps differently [SINGH] [read].
- These pressures and papers are from printing tests, not drawing papers under a stick.

### B3. Roughness of papers

- Surface profiler, general papers [KANE] [read]:

| Paper | Ra (µm) | Rz (µm) |
|---|---|---|
| Plain copier | 2.95 | 15.44 |
| Kent | 2.57 | 15.21 |
| Recycled | 1.97 | 11.09 |
| High-quality | 1.76 | 11.49 |
| Print | 1.25 | 6.91 |

- Optical profilometry (manufacturer demonstration), 50 mm × 50 mm scans, Sa / Sq in µm: linen-finish 3.503 / 4.450; copy 2.288 / 2.893; premium 1.098 / 1.401; matte coated 1.255 / 1.569; gloss coated 0.5904 / 0.7403. Values from a 2 mm × 2 mm extract differ, for example linen Sa 2.209 [NANO] [read].
- Sa, Sq, Ra or Rz for named artists' drawing or pastel papers: nothing found. Queries: "drawing paper surface roughness Sa Rz measurement artists' papers cold pressed hot pressed laid profilometry µm".

### B4. "Tooth" of pastel and prepared surfaces

- 18th-century pastel supports were usually strong, coarse wrapping papers that could take repeated rubbing with pumice [secondary: Met essay via search summary].
- A 19th-century recipe: a thin even coat of powdered pumice in liquefied starch on board or stout paper [secondary].
- Some modern pastel brands put pumice in the binder "to abrade the paper and create more tooth" [WIKI-P] [read].
- Grit-to-particle-size or grit-to-tooth figures for sanded pastel papers: nothing found. Queries: "pastel paper sanded grit equivalent tooth manufacturer 400 grit 320 pumice ground layers"; "pumice ground pastel 18th century paper preparation conservation; sanded pastel paper abrasive particle size microns UART grit specifications".

### B5. Where deposited particles sit

- Red chalk drawn dry on gelatin-sized rag and flax papers: "the mineral particles accumulated along the papermaking fibers" in all strokes. Wet application gave thick, even layers not oriented along the fibers, with lower roughness [PIR] [read].
- Smudging scattered coarse and fine chalks differently; see D1.
- Toner on rough paper: simulation and measurement indicate less toner transfers where the electric field is low, and paper roughness was the dominant source of variation in transferred toner amount in that case. A one-dimensional capacitor model with local layer thickness captured the essential variation [KALL] [read]. This is field-driven transfer, not abrasion.

### B6. Saturation and coverage

A measured load, mass per area, or number of passes at which a drawing surface accepts no more graphite, charcoal, pastel or chalk: nothing found. Queries: "pencil drawn graphite film on paper resistance thickness number of strokes saturation SEM paper roughness electrodes study"; "cosmetic pressed powder transfer to skin brush pick-up deposition amount load force study"; "pastel painting simulation physically based height field tooth capacity pigment layer rubbing tool". The nearest items are the resistance plateaus in A3.

## C. What holds dry particles

### C1. Contact and van der Waals adhesion

- Pull-off force of a sphere on a plane [HENRY] [read]: JKR, F = 3π Δγ r_p, "valid only for large and 'soft' particles"; DMT, F = 4π Δγ r_p, for "small or 'hard' particles". Δγ is surface energy, r_p particle radius. Plastic deformation needs other models (Maugis–Pollock).
- In Walton's notation, at contact: sphere–plane 4πγR, two equal spheres 2πγR; van der Waals force at separation s is F = A R*/(6s²), R* = R₁R₂/(R₁+R₂), A the Hamaker constant. The formulas from the two sources use different surface-energy conventions [WALT] [read].
- Van der Waals forces act over a very short range (order 10 nm). Real, non-smooth contacts adhere "substantially" less than predicted for smooth particles, and the over-prediction grows as particles get smaller. Large soft spheres agree almost exactly with JKR [WALT] [read].
- Roughness features smaller than or comparable to the particle hold the particle away from the rest of the surface and usually reduce adhesion sharply, producing a distribution of adhesion forces (Gaussian, Weibull, sometimes multimodal) [HENRY] [read].
- Roughness features comparable to or larger than the particle can shelter it from airflow or, depending on size ratio, make removal easier [HENRY] [read].

### C2. Particle size versus weight

- Weight scales with R³, drag at high Reynolds number with R², and contact adhesion and capacitance roughly with R, so adhesion dominates below some size [WALT] [read].
- In [SHAR] [read]: van der Waals force "is only significant at very small particle sizes" and can be neglected relative to other forces for particles much larger than 10 µm (the extracted text reads "mm", apparently a lost µ glyph). Powders are usually taken as particles below 100 µm; below that, air drag (1 m/s) exceeds weight. Its illustrative plot uses particle roughness 50 nm, Hamaker constant 6.5×10⁻²⁰ J and water surface tension 72 mN/m, and shows capillary and solid bridges exceeding weight for particles smaller than a few millimeters.
- Red chalk: the finest-grained natural chalk was disturbed least by smudging, "due to the greater adhesive forces between the small-sized particles"; the coarsest, a synthetic chalk with grains up to 20 µm, most [PIR] [read]. This is the authors' interpretation, not a force measurement.

### C3. Capillary bridges

- Sphere–sphere: F = 2πγR cos θ (γ surface tension, θ contact angle) [SHAR] [read]. Sphere–plate: F = 4π r_p γ_L cos θ (1 − h/(2 r_menisc cos θ)) [HENRY] [read] (sign and vector omitted here).
- Capillary adhesion matters especially at high relative humidity and low surface roughness, and forms more easily on hydrophilic surfaces [HENRY] [read].
- Adhesion force versus relative humidity with numbers for pigment, graphite or carbon particles on paper: nothing found. A search on this was refused by the search tool (see Gaps).

### C4. Electrostatic charge

- A typical toner particle (diameter 10 µm, 15 mC/kg) carries about 8 fC and has a calculated image force of about 10 nN. Measured centrifuge adhesion of toner exceeds the uniform-charge image model by factors of 5 to 50, and depends on charge, so van der Waals alone does not explain it [WALT] [read].
- Toner is usually dusted with ultrafine fumed silica to reduce van der Waals force to about 10 nN [WALT] [read].
- If particle charge scales linearly with size, image-force adhesion on conducting surfaces can dominate below some threshold size [WALT] [read]. In one AFM study cited there, van der Waals dominated over a charged-patch force only within 3–10 nm separation [read].
- Other toner studies conclude adhesion is dominated by van der Waals forces [secondary: search summary of *J. Imaging Sci. Technol.* articles], so the literature is not uniform.
- Soft pencil and friable media dust is described as sensitive to anything that holds static charge, such as acrylic glazing or polyester film [AIC-PCC] [read].

### C5. Mechanical interlocking and binders

- Natural red chalk sticks are mixtures of quartz, clay minerals (illite, kaolinite, dickite) and hematite in varying proportions [PIR] [read]. Natural samples are reported to have no organic binder, cohesion likely coming from clay minerals [secondary: search summary of the same paper].
- Pastel sticks: powdered pigment with a binder (gum arabic, gum tragacanth, methyl cellulose), often with chalk or gypsum; soft pastels have more pigment and less binder, hard pastels the reverse [WIKI-P] [read].
- A quantitative measure of fiber interlocking as a holding force: nothing found.

## D. Moving particles by force after deposition

### D1. Smudging and blending

- Red chalk, SEM after smudging [PIR] [read]:
  - Fine-grained chalk (Theley): "only a few grains scattered".
  - Coarse natural chalk (Frankenalb, grains to about 15 µm): some grains scattered between strokes, most stayed in place.
  - Synthetic chalk (quartz to 20 µm): scattered the most, "with particles accumulating in the valleys between fibers".
- The same paper notes that smudging, deliberate or from wear, lightens the color [PIR] [read].
- Wax crayon models move wax off texture peaks into lower neighbors and along the stroke direction (see F and G).
- Fraction of material moved, distance moved, and the effect of skin oil for stump, finger, chamois, brush or cloth: nothing found. Queries: "tape lift finger touch particle transfer efficiency surface roughness load measured fraction transferred dry powder contact transfer study" (refused by the search tool). Sibley's teaching statements on blending and flattening the tooth are in the deformation file.

### D2. Burnishing and graphite sheen

- A graphite drawing coated with fixative changes from "naturally shiny appearance to a velvety black" because the fixative saturates it [WEIR] [read].
- Art guides attribute sheen to flat graphite plates aligning under pressure, more with soft grades, and with repeated drawing over one area; some say fixatives can reorient flakes [secondary: search summaries].
- Gloss or goniophotometric measurement of graphite drawings, and measured flake orientation on paper: nothing found. Query: "gloss of graphite pencil drawing specular reflection flake orientation burnishing measurement study".

### D3. Compaction under a hard tool

- Cold compaction of natural graphite powder needs hundreds of MPa to approach crystal density: 2.05–2.07 Mg/m³ at 290 MPa (purified flake); up to 2.01 Mg/m³ at 860 MPa (Ceylon flake); 2.06 Mg/m³ at 550 MPa [PNL] [read, a 1981 review of earlier work]. Finer or moisture-exposed powders compacted differently; springback on unloading reduced density and strength [PNL] [read].
- These are die compacts of pure graphite, not a thin clay–graphite layer on paper.

### D4. Scraping and lifting

- Measured material removal by knife scraping (sgraffito), by kneaded eraser, bread or tape, for a drawing medium: nothing found beyond the eraser studies already recorded.
- Wax crayon wax can be carved off by a passing crayon and redeposited [RUD] [read] (a model description).

### D5. Removal by air and vibration

- Resuspension reviews list removal modes as rolling, sliding and lift-off, with rolling important, and treat adhesion as a statistical distribution, so the fraction removed rises gradually with air speed or force and not at one threshold [HENRY] [read]. A common summary quantity is the velocity at which 50% of particles are removed.
- Media may move or lift off during humidification, washing, or suction-table treatment; "compaction of media or pulling of media into the paper" is a stated concern, especially for fluffy pastel [AIC-PCC] [read].

### D6. Fixatives

- Fixatives "applied to reduce natural friability" are generally not recommended as conservation treatment: they "can cause compaction/saturation of media and blending of colors, possibly altering color value and characteristic 'fluffy' surface", and may be absorbed into the paper, causing discoloration, haloing and uneven aging [AIC-PCC] [read].
- Tests on graphite drawings with egg white, milk and isinglass [WEIR] [read]:
  - Brushed over graphite, all three left little or no smearing, except that a very soft absorbent brush moved some graphite in darker areas with milk.
  - Spraying foamed egg white and isinglass; milk sprayed in four passes, giving an incomplete coating.
  - A 1% isinglass solution "sealed the surface well" and was very hard to see once dry apart from minute sparkles; milk gave low sheen and a saturated look; egg white was a little glossier and yellowish.
- Resin mass per area, color difference (ΔE) or change in tooth after fixing: nothing found. Query: "fixative spray pastel colour change measurement Delta E amount of resin deposited grams per square metre". The Jackson's smudge test is recorded in the other files.

## E. Granular and powder mechanics

- Angle of repose is the largest stable slope of a powder's free surface. It is well defined for free-flowing powders but not for cohesive ones, which build to a large angle and then collapse. For cohesionless material it equals the internal friction angle [WASS] [read]. Example poured values given: sodium chloride 34°, sucrose 35°, lactose 38–41° [WASS] [read].
- More cohesion gives larger repose angles; the exact value depends on how the pile is made [SHAR] [read].
- The granular Bond number is adhesion force divided by particle weight. Bulk cohesion is expressed as a cohesive yield stress τ_c that must be exceeded before the assembly deforms [SHAR] [read].
- Shear-induced percolation: in a shear flow, smaller particles fall into gaps between larger ones. It is strongest in free-flowing materials, since particles must be able to move relative to each other [WASS] [read].
- Cohesive powders have higher Hausner ratios: below 1.25 for easily aerated (Geldart A), above 1.4 for cohesive (Geldart C) [WASS] [read].
- Compaction by tapping can be fitted by the Kawakita–Lüdde relation (originally developed for uniaxial compaction): n/C_n = n/a + 1/(ab) [WASS] [read].
- Graphite or charcoal angle of repose, Heckel yield pressure or Kawakita constants: nothing found in a source read. A table snippet gives about 35° (charcoal) and 40° (graphite flakes) [secondary, unverified]. Queries: "angle of repose graphite powder charcoal powder talc flow properties Carr index measured Heckel Kawakita graphite compaction yield pressure"; "graphite powder compaction Heckel yield pressure tap density Hausner ratio angle of repose natural flake graphite measured".
- A study measuring shear of a powder layer only a few particles thick on a rough substrate: nothing found.

## F. Dry–wet mixed cases

### F1. Wax crayon and oil pastel

- Oil pastel binder is wax with a non-drying oil (such as mineral oil); the oil "continues to permeate the paper", degrading paper and color, and the work never dries fully [WIKI-O] [read]. Oil pastels fill the grain, are harder to blend than soft pastels, need no fixative, and can be spread with turpentine [WIKI-P] [read].
- Both stearic acid and wax in oil pastels can effloresce ("wax bloom") [secondary: search summary of the same article].
- Rudolf, Mould & Neufeld model [RUD] [read] (also listed in other-media.md): see G1.

### F2. Colored pencil

- Four brands analyzed (XRF, ATR-FTIR): each lead held colorant, a long-chain fatty acid and a filler (talc and/or kaolin); three held paraffin or ester wax; one used dicarboxylic acids of saturated fatty alcohols instead of wax. All had colorless components soluble in organic solvents; the colorants did not dissolve [OPF] [read].
- Wax bloom is said to be more likely with softer pencils and heavy pressure [secondary: artist's guide].
- A 1999 volumetric model by Takagi, Fujishiro & Nakajima has three sub-models (paper microstructure, pigment distribution, pigment redistribution) [secondary].

### F3. Wetting dry media

- Wet application of red chalk abraded more chalk, gave a thicker coating, and "caking" reduced roughness; wet strokes look darker [PIR] [read]. Rubbed, wet and oiled applications were also tested; spectral results are in the source.
- Pencil leads with water-soluble waxy components (fatty acid polyglycol esters) appear in patents [secondary]. A measured account of how much dry deposit water or solvent redissolves or moves: nothing found.

### F4. Conté and sanguine

- Modern Conté sanguine is described as iron oxide, kaolin and a cellulose-gum binder [secondary]. Fabricated red chalk sticks are pigment and filler with binder, pressed into forms [PIR] [read].

### F5. Metalpoint

- The ground's slight tooth "takes a little of the silver" as the stylus crosses it; silverpoint is very light on uncoated paper and parchment; lines tarnish to warm brown over months; silver resists erasure. Traditional ground: rabbit-skin glue with bone ash, chalk and/or lead white [WIKI-S] [read].
- Historical and reconstructed recipes [MK] [read]:
  - Reconstruction basic ground: bone ash 1 g, rabbit-skin glue 1 g in 18 g water, two coats, burnished as desired.
  - Cennini: very finely ground bone ash (less than half a bean) with saliva spread on a boxwood panel; on parchment, sprinkled dry and dusted off; tinted paper grounds with glue and white lead, 4–5 coats, rubbed with a penknife blade to remove roughness.
  - Analyses of Italian drawings found grounds of lead white with bone white or chalk and colored pigments.
- Informal panel tests [UDEL] [read; a practitioners' forum, not peer reviewed]: all added fillers increased abrasion and darkened marks to some degree; silica and pumice (Mohs 7 and 6) gave the darkest marks, so hardness seemed to matter more than particle size; above about 20% abrasive the ground chipped more; harder, more pigment-rich grounds gave darker marks but chipped more; large pigment particles gave uneven marks.
- Raphael and Perugino drawings include bone ash preparations and lead and amalgam silver metalpoint [RAPH] [read].
- Mass of metal deposited per stroke: nothing found.

## G. Simulation and computer-graphics models

### G1. Wax crayon (Rudolf, Mould & Neufeld) [RUD] [read]

- **State:** paper height field; per cell, a column of wax layers (height, color, transmittance, scattering); a crayon 2D height mask that wears and can carry wax; per-cell area for anti-aliasing.
- **Rules per step:** (1) set crayon height so that the summed linear compression force λAΔL over cells matches the applied force; (2) reclaim some existing wax onto the crayon, carving in the stroke direction; (3) smear existing wax to the eight neighbors, weighted by downslope (flow) and heading (direction); (4) deposit new wax in proportion to friction, F_F = μF_N, with μ blended between paper and wax by how much wax is present.
- **Parameters used:** μ_wax 0.5, μ_paper 2, viscosity ν 0.5, flow factor α 0.2, directional factor β = 1 − α, reclaim factor γ 0.35, compression factor λ 0.0005, force tolerance λ/4.
- **Stated limits:** not a thorough physical simulation; friction coefficients and λ chosen by appearance; the height-map crayon cannot represent vertical concavities; optics is a "gross simplification" of Kubelka–Munk; 0.1–4 s per stroke on the authors' hardware.
- A fixed capacity per cell was not found in the passages read.

### G2. Pastel

- "From Dust till Drawn" (Van Haevre et al. 2007): real-time, bidirectional pigment transfer between tool and paper, with wear of both tip and paper surface; tip as a height field with a pigment pickup layer [secondary]. The full text was not obtained.

### G3. Toner transfer

- Electrostatic field model with layered dielectrics and a rough (Gaussian) interface; a one-dimensional local-thickness capacitor approximation was adequate for the case studied, with accuracy depending on the wavelength of the roughness [KALL] [read].
- A distinct-element-method model of toner scattering across a transfer gap agreed with experiment [secondary].

### G4. Powder and particle models

- Discrete-element models of cohesive powders use JKR or DMT contact laws [SHAR] [read]. Rough surfaces are modeled as measured topography, Fourier or fractal surfaces, or a plane with hemispherical asperities [HENRY] [read].
- A 2026 sand-painting reconstruction paper (Gaussian splatting) is image reconstruction, not a particle-mechanics model [SAND] [read, opening pages only].
- A discrete-element or continuum model of stick abrasion and deposition onto paper, or a height-field deposition model with a measured capacity limit: nothing found.

## Table of formulas

| Name | Formula | Symbols | Range of validity (per source) | Source |
|---|---|---|---|---|
| Archard (as used for pencil) | V/(F_N L) = K/σ_p | V wear volume; F_N load; L length; σ_p lead hardness; K coefficient | Empirical; graphite pencils on the tested substrates | [ARCH] |
| Persson contact area | A/A₀ = erf(1/(2√G)) ; small load A/A₀ ≈ p/(πG)^½ | A real, A₀ nominal area; p pressure (normalized); G roughness term | Elastic, randomly rough, no adhesion | [YP] |
| Persson separation | p ∝ exp(−ū/u₀) | ū mean gap; u₀ roughness length | Low pressure, no adhesion | [YP] |
| JKR pull-off | F = 3π Δγ r_p | Δγ surface energy; r_p radius | Large, soft particles; elastic | [HENRY] |
| DMT pull-off | F = 4π Δγ r_p | as above | Small, hard particles; elastic | [HENRY] |
| van der Waals, spheres | F = A R*/(6 s²), R* = R₁R₂/(R₁+R₂) | A Hamaker constant; s separation | Smooth spheres; magnitude, sign omitted | [WALT] |
| van der Waals with roughness | F = A_H (d/2)/(12 ε²) | d diameter; ε roughness | Order-of-magnitude illustration | [SHAR] |
| Capillary, sphere–sphere | F = 2πγR cos θ | γ surface tension; θ contact angle; R radius | Spheres in contact with a bridge | [SHAR] |
| Capillary, sphere–plate | F = 4π r_p γ_L cos θ (1 − h/(2 r_m cos θ)) | h gap; r_m meniscus radius | Smooth plate | [HENRY] |
| Charged contact | F_A = −σ²A_c/(2ε₀) − W A_c | σ charge density; A_c area in proximity; W work of adhesion | Charged patch near a conductor | [WALT] |
| Granular Bond number | Bo_g = F_adh/F_W | adhesion force; weight | Definition | [SHAR] |
| Kawakita–Lüdde | n/C_n = n/a + 1/(ab) | n taps; C_n compressibility; a, b fitted | Tapped powders (originally uniaxial) | [WASS] |
| Crayon compression | F = λAΔL | λ chosen constant; A area; ΔL compression | Graphics model, not a material law | [RUD] |

## Table of measured quantities

| Material | Quantity | Value | Units | Source |
|---|---|---|---|---|
| Graphite solid lubricant | Friction coefficient, ≤5% → 24% RH, 1 GPa | 0.14 → 0.10 | — | [MORS] |
| Graphite solid lubricant | Friction coefficient, 50 MPa, ≤5% RH | 0.28 | — | [MORS] |
| 10B trace on resin-backed print paper | Layer thickness (SEM) | ∼2 | µm | [KANE] |
| HB/8B automated strokes | Mean stroking force | 2.1 ± 0.05 | N | [STROKE] |
| Copier / Kent / recycled / HQ / print paper | Ra | 2.95 / 2.57 / 1.97 / 1.76 / 1.25 | µm | [KANE] |
| Linen / copy / premium / matte / gloss paper | Sa (50 mm scan) | 3.503 / 2.288 / 1.098 / 1.255 / 0.5904 | µm | [NANO] |
| Red chalk, natural (Frankenalb) | Grain size | <1 (hematite) to 15 (illite) | µm | [PIR] |
| Red chalk, synthetic | Grain size | 0.5–2 (hematite, clay); quartz to 20 | µm | [PIR] |
| Toner, 10 µm | Calculated image force | ∼10 | nN | [WALT] |
| Toner | Measured / uniform-charge model adhesion | 5 to 50 | ratio | [WALT] |
| Natural graphite powder | Compact density at 290 MPa | 2.05–2.07 | Mg/m³ | [PNL] |
| Lactose, sucrose, NaCl | Poured angle of repose | 34–41 | degrees | [WASS] |

## Glossary

- **Adhesion / cohesion:** attraction of a particle to a surface or neighbor / general stickiness of an assembly.
- **Angle of repose:** steepest stable slope of a heap.
- **Bond number (granular):** adhesion force over particle weight.
- **Burnishing:** polishing a deposit with pressure until it is flat and glossy.
- **Capillary bridge:** a small liquid neck, here from condensed humidity, joining two surfaces.
- **Hamaker constant:** material constant setting van der Waals strength.
- **JKR, DMT:** two elastic-contact adhesion models (soft/large versus hard/small).
- **Metalpoint:** drawing with a metal stylus on an abrasive ground.
- **Percolation (segregation):** small particles sifting down between large ones during shear.
- **Ra, Rz, Sa, Sq:** profile mean and peak-height roughness; areal mean and root-mean-square roughness.
- **Real contact area:** the part of the apparent area where surfaces actually touch.
- **Resuspension:** detachment of deposited particles by flow or disturbance.
- **Stick-slip / sprag-slip:** jerky sliding / jerky sliding with lift-off.
- **Tooth:** the texture of a surface that abrades and holds dry media.
- **Transfer film:** a layer of lubricant moved onto the opposing surface.
- **Turbostratic carbon:** carbon with stacked but rotationally disordered layers.

## Source list

| Key | Source | Status | URL |
|---|---|---|---|
| ALAZ | Alazizi et al., "Vapors in the ambient…", *Friction* 3(2): 85–114, 2015 | partial (carbon section and passages on humidity) | https://d-nb.info/1239975759/34 |
| AIC-PCC | AIC Book and Paper Group, Paper Conservation Catalog, "Media Problems", 1985 | partial (drawing and treatment passages) | https://cool.culturalheritage.org/coolaic/sg/bpg/pcc/03_media-problems.pdf |
| ARCH | Archambault, Domino & Bertin, "The physics of pencil drawing", preprint, 2026 | partial here (already covered in this folder) | https://www.researchsquare.com/article/rs-10448967/v1 |
| CHAMP | Champneys & Várkonyi, "The Painlevé paradox in contact mechanics", arXiv 1601.03545 | partial (chalk passages) | https://arxiv.org/pdf/1601.03545 |
| HENRY | Henry, Minier & Brambilla, "Particle resuspension: challenges and perspectives", arXiv 2212.10151 | partial (forces, adhesion, roughness sections) | https://arxiv.org/pdf/2212.10151 |
| KALL | Kallunki, Alava & Hellén, *J. Appl. Phys.* 100, 023528, 2006 | partial (introduction, results, discussion) | https://aaltodoc.aalto.fi/server/api/core/bitstreams/58bb0f61-44b9-49db-99ef-2219ae552f30/content |
| KANE | Kaneko et al., "Choice of paper for multigraphene growth on lead pencil drawing", arXiv 1604.01540 | full text | https://arxiv.org/pdf/1604.01540 |
| MK | Making and Knowing Project, metalpoint ground preparation recipes (table) | full text | https://teaching640.makingandknowing.org/documents/pdf/metalpoint-ground-preparation-recipes.pdf |
| MORS | Morstein et al., "Humidity-dependent lubrication…by graphite", *Nat. Commun.* 13, 2022 | partial | https://www.ncbi.nlm.nih.gov/pmc/articles/PMC9550797/ |
| NANO | Nanovea, "A better look at paper" | full text | https://nanovea.com/a-better-look-at-paper/ |
| OPF | Opferman, "Colored pencils: composition, solubility, and lightfastness" (poster), 2024 | full text | https://www.queensu.ca/art/sites/artwww/files/uploaded_files/2024%20Uploads/2023-24%20Posters/Opferman%20poster%202023-24.pdf |
| PIR | Red chalk drawings from Piranesi's workshop, *Heritage Science*, 2021 | partial (materials, SEM, smudging, wet application) | https://www.nature.com/articles/s40494-021-00578-1 |
| PNL | Morgan, *Graphite matrix materials for nuclear waste isolation*, PNL-3556, 1981 | partial (natural graphite compacts) | https://www.osti.gov/servlets/purl/6468330-HmIHHs/ |
| RAB | Rabinowicz, "Stick and slip", *Scientific American*, 1956 | partial (chalk passages) | http://www3.geosc.psu.edu/Courses/Geosc508/Rabinowicz1956SciAm.pdf |
| RAPH | Drawings by Raphael, Leonardo and Perugino, *Heritage Science*, 2025 | partial (overview) | https://www.nature.com/articles/s40494-025-02175-y |
| RUD | Rudolf, Mould & Neufeld, "A bidirectional deposition model of wax crayons", *CGF* 24(1), 2005 | partial (model sections) | https://people.scs.carleton.ca/~mould/papers/crayon-cgf.pdf |
| SAND | Wang et al., "SandSim", arXiv 2604.27572 | partial (opening pages) | https://arxiv.org/pdf/2604.27572 |
| SHAR | Sharma & Sauret, "Experimental models for cohesive granular materials", *Soft Matter* 21: 2193, 2025 | partial | https://sauretlab.umd.edu/publications/2025_Sharma_SoftMatter_CohesiveGranular_Experiments_Review.pdf |
| SINGH | Singh, "Paper smoothness evaluation methods", *BioResources* 3(2): 503–516, 2008 | partial | https://bioresources.cnr.ncsu.edu/BioRes_03/BioRes_03_2_0503_Singh_PaperSmoothnessEval_Methods.pdf |
| STROKE | Automated pencil-stroked paper electrodes (PMC7363794) | partial | https://www.ncbi.nlm.nih.gov/pmc/articles/PMC7363794/ |
| UDEL | University of Delaware, "Metalpoint experiments" (forum page) | partial | https://sites.udel.edu/cas-mitra/metalpoint-experiments/ |
| WALT | Walton, "Review of adhesion fundamentals for micron-scale particles", *KONA* 26: 129, 2008 | partial (most sections) | https://www.jstage.jst.go.jp/article/kona/26/0/26_2008012/_pdf/-char/en |
| WASS | Wassgren, *Introduction to Powder Storage and Flow* (course notes), 2024 | partial | https://engineering.purdue.edu/~wassgren/notes/Powder_Storage_and_Flow_Wassgren.pdf |
| WEIR | Weir, "Eggs, milk, and fish: artists' use of fixatives", *BPG Annual* 26, 2007 | partial (graphite tests) | https://cool.culturalheritage.org/coolaic/sg/bpg/annual/v26/bpga26-24.pdf |
| WIKI-O | Wikipedia, "Oil pastel" | partial | https://en.wikipedia.org/wiki/Oil_pastel |
| WIKI-P | Wikipedia, "Pastel" | partial | https://en.wikipedia.org/wiki/Pastel |
| WIKI-S | Wikipedia, "Silverpoint" | partial | https://en.wikipedia.org/wiki/Silverpoint |
| YANG | Yang et al., "The nature of atomic wear from molecular simulations", *Tribology Int.* 167, 2022 | partial (introduction) | https://jamming.research.yale.edu/files/papers/tribology.pdf |
| YP | Yang & Persson, "Contact mechanics: contact area and interfacial separation…", arXiv 0803.4146 | partial | https://arxiv.org/pdf/0803.4146 |
| — | Blau & Gardner, *Wear* 197: 233, 1996 | abstract only (via summary) | https://www.sciencedirect.com/science/article/pii/0043164896069529 |
| — | Van Haevre et al., *The Visual Computer* 23, 2007 | not accessible (server error) | https://documentserver.uhasselt.be/bitstream/1942/4048/1/3186.pdf |
| — | *J. Imaging Sci. Technol.* toner adhesion articles | not accessible (HTTP 403) | https://library.imaging.org/admin/apis/public/api/ist/website/downloadArticle/jist/43/3/art00017 |
| — | Conservation Wiki, "BPG Media Problems" | not accessible (HTTP 403) | https://conservation-wiki.com/wiki/BPG_Media_Problems |
| — | Chalk dust study, *Aerosol Air Qual. Res.* 15, 2015 | not accessible (HTTP 403) | https://aaqr.org/articles/aaqr-15-04-oa-0216.pdf |

## Gaps remaining

1. **Tooth capacity.** No measured mass per area, load, or pass count at which graphite, charcoal, pastel or chalk stops being accepted.
2. **Deposit versus load** for charcoal, pastel, chalk, conté, colored pencil: nothing found.
3. **Charcoal particles:** no size distribution or wear data for drawing charcoal. Queries: "charcoal drawing particles size distribution SEM conservation friable media fixative penetration study"; "charcoal stick microstructure vine charcoal willow SEM particle size artists drawing analysis Raman carbon black pigments study".
4. **Graphite sheen:** no gloss or orientation measurement.
5. **Blending and lifting:** no fraction moved or removed, distance, or skin-oil effect for stump, finger, chamois, brush, cloth, kneaded eraser, bread, tape or knife.
6. **Humidity** effect on deposit, or on adhesion of drawing particles to paper: nothing found.
7. **Contact mechanics of fiber networks** under a stick, and capture probability versus particle-to-roughness size ratio on paper: nothing found. Queries: "Persson contact mechanics paper surface real contact area toner transfer paper roughness adhesion xerography particle"; "paper surface contact area under pressure measured fraction nip load calendering newsprint optical contact study".
8. **Artists' and pastel paper roughness; sanded-paper grit equivalents:** nothing found.
9. **Thin-layer powder shear, and graphite or charcoal flow and compaction constants:** nothing found beyond die compaction of graphite.
10. **Fixative quantity, color shift, tooth recovery:** nothing measured.
11. **Forensic science on pencil traces:** no casework or transfer study found. Query: "forensic pencil traces graphite analysis SEM deposit particle size pencil grade transfer pressure study".
12. **Refused searches.** The search tool declined four queries, which were not run: "particle deposition capture rough surface roughness scale relative to particle diameter adhesion minimum experiments asperity valleys"; "discrete element simulation particle deposition rough surface powder layer adhesion valleys arXiv"; "tape lift finger touch particle transfer efficiency surface roughness load measured fraction transferred dry powder contact transfer study"; "relative humidity effect on adhesion force AFM particle measurement capillary onset nN micrometer particle open access". The literature behind these (B, D1, G) is therefore under-searched, not shown to be absent.
