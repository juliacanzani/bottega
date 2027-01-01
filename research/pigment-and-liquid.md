# Pigment particles in a liquid: research notes

Compiled 2027-01-01. A neutral collection of what sources say about how a
pigment and liquid mixture behaves depending on which liquid it is, how much
there is per unit of pigment, and what happens as it leaves or cures. No plan
and no recommendations. Graphics paint-simulation papers, viscoplastic thin
films and coatings leveling are covered in [fluid.md](fluid.md) and are not
repeated here.

Tags: `[read]` seen in the source itself (a number read from a PDF text
extraction counts); `[secondary]` from a search summary or snippet, not the
source; `[estimate]` only where the source calls it an estimate. Short keys such
as (Mari) point to the source list at the end. No values were computed here;
where a number is derived, the source derived it.

---

## A. Suspension rheology versus solids fraction

### A1. Dilute limit

- Einstein: η = η₀(1 + 2.5φ), for monodisperse spheres at very low
  concentration, about φ < 0.15. `[read]` (Gentile; Dörr)
- Batchelor adds a φ² term, η = η₀(1 + 2.5φ + (15.2/2)φ²), given for about
  0.15 ≤ φ ≤ 0.2. Other quoted values of the quadratic coefficient are 5.0 for
  random hard-sphere suspensions in shear and 6.0 with Brownian motion.
  `[read]` (Gentile) Dörr's table of second-order coefficients lists 5.2, 6.17,
  4.8, 5.00, 5.91, 5.08 and 7.03 from different authors. `[read]` (Dörr)
- The linear term generalizes to η = η₀(1 + [η]φ). [η] is 2.5 for spheres; the
  source gives 2.94, 3.43 and 7.00 for ellipsoids of aspect ratio 5:1, 10:1 and
  50:1. `[read]` (Gentile)

### A2. Concentrated: laws that diverge at a maximum packing fraction

Symbols: η_r = η/η₀ (suspension over liquid viscosity), φ solid volume
fraction, φ_m the fraction at which viscosity diverges, [η] intrinsic
viscosity.

- Krieger–Dougherty: η_r = (1 − φ/φ_m)^(−[η]φ_m). `[read]` (Dörr, He)
- Quemada: η_r = (1 − φ/φ_m)^(−2). `[read]` (Dörr)
- Maron–Pierce: the same exponent −2 form. He et al. state that the product
  [η]φ_m stays in the range 1.5 to 3 and that approximations covering aspect
  ratios up to 30, polydisperse and aggregated systems hold it constant at 2.
  For their own data the best fit was [η] = 2.5, so [η]φ_m = 2.15. `[read]`
  (He)
- Mueller, Llewellin and Mader 2010 report that the consistency of suspensions
  of particles of arbitrary aspect ratio can be predicted by the Maron–Pierce
  model. `[secondary]`
- Other forms tabulated by Dörr: Mooney exp([η]φ/(1 − φ/φ_m)); Eilers
  [1 + ½[η]φ/(1 − φ/φ_m)]²; Robinson 1 + [η]φ/(1 − φ/φ_m). `[read]` (Dörr)

### A3. Maximum packing fraction

- About 0.64 for random close packing of spheres; 0.74 for face-centered or
  hexagonal close packing. `[read]` (Gentile)
- Experiments on monodisperse systems give 0.605, 0.55–0.71, or 0.63. φ_m is
  not unique; it depends on size distribution and flow conditions. `[read]`
  (Dörr)
- Jamming is at φ_J ≈ 0.64 for monodisperse frictionless spheres. Friction and
  other constraints lower it; polydispersity raises it. The colloidal glass
  transition comes earlier, φ_G ≈ 0.58 for low-polydispersity rigid spheres.
  `[read]` (Mari)
- Near jamming, zero-shear viscosity diverges as (φ_J − φ)^(−β). More generally
  the limiting fraction depends on stress, φ_m(σ): φ_m rising with stress gives
  shear thinning, falling gives shear thickening. `[read]` (Mari)
- A polydisperse mix of low-aspect-ratio particles reached φ_m = 0.86, computed
  from the size distribution. `[read]` (He)
- Noncolloidal particles in a yield-stress paste fit φ_m = 0.57. `[read]`
  (Mahaut)

### A4. Yield stress and how it grows

- Flow laws: Bingham σ = σ_y + η_p γ̇; Herschel–Bulkley σ = σ_y + K γ̇ⁿ; Casson
  σ^½ = σ_y^½ + (η_p γ̇)^½, each for σ ≥ σ_y. `[read]` (Bonn)
- With attraction between particles, clusters can span the system and form an
  elastic network with a yield stress. `[read]` (Mari) In such gels the yield
  stress appears together with percolation. `[read]` (Bonn)
- For dense hard-sphere colloids the yield stress appears above a critical
  density and, approaching jamming, diverges as σ_y ∝ (φ_J − φ)^(−γ), γ ≈ 1.
  `[read]` (Bonn)
- One rough guide: shear thinning for 0.1 ≤ φ ≤ 0.5, a yield stress possible
  for φ > 0.5, shear thickening detectable for φ ≥ 0.6. `[read]` (Gentile)
- Noncolloidal particles added to a yield-stress paste (the particles act only
  mechanically): G′(φ)/G′(0) = (1 − φ/φ_m)^(−2.5φ_m) and
  τ_c(φ)/τ_c(0) = √[(1 − φ)(1 − φ/φ_m)^(−2.5φ_m)], φ_m = 0.57. `[read]`
  (Mahaut; restated in Ovarlez)
- Measured on filled silicone: yield stresses of 3.4 to 185 Pa for φ from 0.62
  to 0.78 (φ_m = 0.86). The Krieger–Dougherty collapse on φ/φ_m held well above
  yield; near yield, relative viscosity also depended on stress. Wall slip had
  to be corrected for. `[read]` (He)
- The Flatt–Bowen YODEL model expresses yield stress in terms of volume
  fraction, particle size and distribution, maximum packing, percolation
  threshold and interparticle forces. `[secondary]` Its equations: nothing
  found in an opened source.

### A5. Time dependence, particle size, shape, flocculation

- A thixotropic material's viscosity falls with time under shear and recovers at
  rest; it is often confused with plasticity. `[read]` (de Viguerie 2009)
- The yield stress of a thixotropic fluid depends on the rest time before
  shearing. One colloidal gel shown has a yield stress of about 5 Pa at rest
  and none measurable just after flow, when it has broken into flocs. `[read]`
  (Bonn)
- At equal volume fraction, smaller particles give higher viscosity, mainly at
  low shear rate, owing to higher surface area. Particles under 1 µm are
  sensitive to zeta potential. Broader size distribution raises maximum packing.
  `[read]` (Gentile)
- Flocculation forms loose aggregates that mild shear can redisperse;
  agglomerates cannot be readily redispersed. Flocculation adversely affects
  color development, gloss and hiding. Stabilization is by charge (mostly
  water-borne) or steric (mostly solvent-borne). `[read]` (UL-settle; UL-flood)
- Lead white in oil: such formulations become more fluid on standing within a
  short time, so the paints were measured immediately after preparation.
  `[read]` (de Viguerie 2018)

---

## B. Pigment volume concentration (PVC and CPVC)

### B1. Definitions and calculation

- PVC = P/(P + B), P and B the volumes of pigment and dry binder. `[read]`
  (Janas)
- CPVC: the point at which there is just enough binder to give a complete
  adsorbed layer on the pigment and fill the interstices of the close-packed
  particles. `[read]` (UL-CPVC)
- Oil absorption (OA): grams of linseed oil per 100 g pigment needed to form a
  stiff but spreadable paste. ASTM D281 and D1483 specify linseed oil. `[read]`
  (Sands 2016) The ASTM D281 document itself: nothing found (not opened).
- CPVC = 1 / (1 + ρ·OA/93.5), ρ pigment density, 93.5 = 100 × density of linseed
  oil. The result is a fraction. `[read]` (Abbott; also Sands 2016, printed
  there without the parentheses)
- The formula assumes OA measured on a non-flocculated dispersion. `[read]`
  (UL-CPVC) Machine milling disperses better than hand mulling and uses less
  oil; optimal packing of a blend differs from that predicted from its
  components. `[read]` (Sands 2016)

### B2. What changes above CPVC

- Above CPVC there are air voids and film density falls; below it the particles
  are separated. Adhesion, tensile strength and elongation, density, moisture
  resistance, blistering, stain resistance, hiding, gloss and tint strength
  change abruptly there. `[read]` (UL-CPVC)
- Below the needed binder, gloss, rub resistance and adhesion are lower than
  desired. Film density model: below CPVC ρ_c = ρ_p·x + (1 − x)ρ_f; above it
  ρ_c = CPVC·(ρ_p + (1 − x)ρ_f/x), x the pigment volume fraction, ρ_p particle
  and ρ_f matrix density. `[read]` (Abbott)
- Platelet pigments aligned with the surface reduce permeability. Finer
  pigments resist dense packing; halving diameter doubles surface area and
  raises vehicle demand. `[read]` (UL-CPVC)
- Glue-bound painting grounds have PVC of 85 to 95%. `[read]` (Janas)
- "Matte" as a function of PVC for artists' media specifically: nothing found
  beyond the gloss statements above.

### B3. Oil absorption, density, CPVC of artists' pigments

Average values for oil colors (Sands 2016, Table 3, read from the table image).
`[read]`

| Pigment | OA (g oil/100 g) | Density (specific gravity) | CPVC (%) |
|---|---|---|---|
| Prussian blue | 40 | 1.9 | 55 |
| Titanium white | 20 | 4 | 54 |
| Zinc white | 15 | 5.6 | 53 |
| Ultramarine blue | 38 | 2.3 | 52 |
| Flake (lead) white | 15 | 6.5 | 49 |
| Cadmium red dark | 20 | 5 | 48 |
| Mars black | 20 | 5 | 48 |
| Violet oxide | 20 | 5 | 48 |
| Phthalo green | 50 | 2.2 | 46 |
| Phthalo blue | 70 | 1.6 | 45 |
| Alizarin crimson | 75 | 1.5 | 45 |
| Raw sienna | 35 | 3.3 | 45 |
| Burnt sienna | 38 | 3.8 | 39 |
| Raw umber | 55 | 3.3 | 34 |
| Lamp black | 160 | 1.8 | 25 |

The same source gives average oil by volume at CPVC: Prussian blue 45%, titanium
white 46, zinc white 47, ultramarine 48, flake white 51, violet oxide, Mars
black and cadmium red dark 52, phthalo green 54, phthalo blue, alizarin and raw
sienna 55, burnt sienna 61, raw umber 66, lamp black 75. `[read]` (Sands, MITRA
thread)

Other values:

- Reconstructions of Van Gogh paints, literature OA (wt/100 wt): zinc white
  10–22; ultramarine 28–31; bone black 15–50; cobalt blue 18–35 and 37 ± 5;
  Prussian blue 40–53; barium sulfate 13. The study's own reconstruction values
  were higher: zinc white 60, ultramarine 70, bone black 94, cobalt blue 104,
  Prussian blue 127, barium sulfate 39, calcium carbonate 40. `[read]` (Van
  Gogh reconstruction table)
- Lead white (cerussite): oil absorption around 8 wt%, much higher for chalk
  (calcite). `[read]` (de Viguerie 2018)
- Ranges by group: lead white, ochres and iron oxides below 20 mL/100 g;
  cadmiums, cobalt blues, viridian, siennas and umbers 20–35 mL/100 g.
  `[secondary]` (Natural Pigments; page refused access)
- Cerulean blue 36–55 g/100 g. `[secondary]`
- Published OA values vary with particle size, moisture and surface treatment.
  `[read]` (Sands 2016)
- Ochres, cobalt blue, ivory black, viridian, cadmium yellow: no single average
  found in an opened source.

### B4. Pigment densities and particle sizes

Specific gravities used by one acrylic maker. `[read]` (Golden density)

| Pigment | SG | Pigment | SG |
|---|---|---|---|
| Zinc white | 5.60 | Burnt sienna | 3.10 |
| Titanium white | 3.90 | Burnt umber | 2.50 |
| Yellow ochre | 3.50 | Burnt umber light | 3.35 |
| Raw sienna | 3.51 | Raw umber | 4.42 |
| Cobalt blue | 4.30 | Bone black | 2.52 |
| Ultramarine blue | 2.35 | Carbon black | 1.80 |
| Cadmium yellow | 4.60 | Mars black | 4.60 |
| Cadmium red light / medium / dark | 5.40 / 5.17 / 5.03 | Chromium oxide green | 5.10 |
| Phthalo blue | 1.62 | Quinacridone red | 1.90 |
| Pyrrole red | 1.55 | Hansa yellow light | 1.30 |

Viridian and alizarin were not in the lines of this list that were read; lead
white is not listed in them.

Particle sizes:

- Lead white (three suppliers): hexagonal platelets, about 100 nm; 500 nm to
  5 µm; 100 nm to 5 µm. Chalk (Meudon white): 500 nm to 5 µm, including
  coccolith platelets. `[read]` (de Viguerie 2018)
- Watercolor inks by dynamic light scattering, size (share): Mars black 1528 nm
  (53.4%), 258 nm (43.3%), 5322 nm (3.3%); ultramarine 3810 nm (55.4%),
  1669 nm (44.6%); quinacridone rose 272 nm (83.8%), 99 nm (16.2%); madder
  (Rose Genuine) 164.5 nm (50.4%), 573 nm (49.6%). `[read]`
  (González-Gutiérrez)
- Zinc white and quinacridone red in watercolor: particle size about 0.1 µm,
  refractive index about 2.0. `[read]` (handprint mirror, machine-translated
  Dutch)
- Calcite can make up to 25 wt% (40 vol%) of the pigment in historical lead
  white samples. `[read]` (de Viguerie 2018, citing Gonzalez)

---

## C. How artists change the ratio

### C1. Tube oil paint

- A well-made tube paint is at about its CPVC and so "lean"; some makers stay
  close to it and others add binder for a looser feel. `[read]` (Sands 2016)
  This is one technical specialist's position; the thread shows it was argued.
  `[read]` (MITRA fat paints)
- Stabilizers and fillers make a given color fatter. Aluminum stearate gels oil
  with a relatively small amount; some low-grade paints use it to hold very
  little pigment. Calcium carbonate filler absorbs much oil and adds
  stringiness. `[read]` (MITRA fat paints)
- Average oil by weight per 100 g pigment: see the OA column in B3. `[read]`
- Reconstruction paints, average wt% oil: barium sulfate 28, calcium carbonate
  28, zinc white 37, eosin 37, ultramarine 41, bone black 48, cobalt blue 51,
  Prussian blue 56. `[read]` (Van Gogh reconstruction table)
- A lead white paint series held oil at 15.7 wt%, which ran from 58 vol% to
  45 vol% oil as calcite replaced lead white. Adding calcite raised elastic
  modulus and yield stress. `[read]` (de Viguerie 2018)
- A reference white oil paint of 40 vol% pigment and 60 vol% linseed oil, and
  yield stresses of about 120 Pa for high impasto and 7 Pa for a smooth
  surface. `[read]` (Salvant Plisson; full notes in
  yield-stress-and-leveling.md)
- Salvant Plisson et al.: lead and zinc white paints behave similarly with a
  solid-to-fluid transition; zinc white has much higher yield stress and
  elastic modulus at all concentrations studied, allowing higher impasto at
  equal oil content; both depend strongly on the nature, treatment and amount
  of oil. `[secondary]` The full text was not accessible (repository
  bot-protection; other copies refused).

### C2. Oils and media

- Pure oils (linseed, nut, poppy) are Newtonian, about 0.04 Pa·s; turpentine
  0.0015 Pa·s. `[read]` (de Viguerie 2009) One linseed oil measured 44 mPa·s
  over 0.01–100 s⁻¹. `[read]` (DePolo)
- Polymerized (stand) linseed oils: 57–63 dPa·s at 20 °C (Oleon page) `[read]`;
  ca. 5,000–5,500 mPa·s at 20 °C, density 0.95–0.97 g/cm³ (safety data sheet)
  `[read]`; commercial grades from about 50 to about 660 dPa·s `[secondary]`.
- Turpentine lowers viscosity without changing the Newtonian behavior, and
  reacts with oxygen in a way that accelerates oil oxidation. `[read]`
  (de Viguerie 2009)
- Mastic resin in oil: Newtonian, viscosity rising with resin; no flow above
  about 70 wt% resin; drying time stays similar. Mixtures of resin, oil and
  spirit are Newtonian. `[read]` (de Viguerie 2009)
- Oil heated with litharge (PbO): shear thinning and thixotropic; at 20 wt% or
  more, a yield stress around 200 Pa that had not recovered two years after
  shearing. A megilp (lead acetate, oil, mastic varnish) is gel-like and flows
  above about 40 Pa. Reproducibility between samples was within 30%. `[read]`
  (de Viguerie 2009)
- The same paper's shear-rate ranges for paint events: rest and settling
  10⁻³–10⁻² s⁻¹; leveling and sagging 10⁻²–10⁻¹ s⁻¹; brushing above 10² s⁻¹.
  Industrial targets: at most 0.2–0.5 Pa·s at high shear for brushability;
  under 0.2–0.3 Pa·s at low shear for leveling. `[read]` (de Viguerie 2009)
- Alkyd media: Gamblin Galkyd (alkyd resin in odorless mineral spirit) is
  touch-dry in thin layers in about 24 h; Galkyd Lite 24–30 h. Winsor & Newton
  Liquin is alkyd resin with petroleum distillates and speeds drying, improves
  flow and reduces brushstroke retention. Solids content: nothing found.
  `[secondary]`

### C3. Solvent thinning and "fat over lean"

- The rule as usually applied: lower oil-to-pigment paint underneath; solvent
  may be used to make an underlayer more matte. One conservator and one
  manufacturer specialist agreed that CPVC is a more useful basis, treating
  tube paint as lean and "fat" as added medium; dry time and film flexibility
  were named as the more critical factors. Ranking pigments by oil absorption
  (a weight ratio) misorders them compared with volume. `[read]` (MITRA fat
  paints; Sands 2016)
- Maximum solvent to paint dilution quoted as 1:1 to 2:1, beyond which the film
  is underbound; the vehicle can no longer envelop the pigment, and particles
  may flocculate. Solvent alone does not change the final PVC. These are forum
  opinions, not controlled data. `[secondary]`
- A measured relation between solvent fraction and dry-film binding strength
  for artists' oils: nothing found. Queries: "adding too much solvent to oil
  paint underbound film binder diluted", "thinning mineral spirits sunk-in".

### C4. Watercolor and gouache

From the handprint watercolor pages, read on a third-party mirror in machine
translation (Dutch); figures are the author's approximate ranges. `[read]`

- Pigment share of tube paint by total volume: under 10% to about 20% for finely
  divided strong pigments (phthalos, quinacridones, dioxazine, alizarin);
  20–30% for Prussian blue, carbon blacks, raw iron oxides, zinc and titanium
  white, most synthetic organics; 30–40% for yellow iron oxides, viridian,
  ultramarines, finer cobalts; 40–50% for cadmium yellows, cobalt violet, burnt
  iron oxides; 50% or more for cadmium orange and reds, manganese violet and
  blue.
- Binder vehicle is about 65% (by volume of the medium) gum arabic; glycerin or
  other plasticizer usually 20% or less of paint volume; honey or glucose syrup
  as humectant; tube paint about 15% water by volume.
- Glycerin reduces gum brittleness and cracking, speeds rewetting and slows
  hardening in the tube.
- Dilution consistencies, paint to water by volume: 1:0 raw; 1:1 syrupy (holds
  a streak's shape, groove closes very slowly); 1:3 creamy (streak contracts
  slowly and partly); 1:6 fluid, like milk; 1:9 and 1:12 watery; 1:24 and
  beyond. Color is most saturated at about 1:4 to 1:6; thicker than creamy,
  most paints dry with a dull or blackish "bronzing".

Recipes:

- Mixing solution by weight: 100 gum arabic, 55 glycerin, 55 honey, 333 boiled
  water (units printed as "gsm"); pigment to solution about 1:1 by volume,
  adding solution until the dry swatch no longer rubs off. `[read]`
  (Brighton)
- 100 g water, 50 g gum arabic, 17 g honey (many use two or three times the
  honey). Another quoted recipe: 100 g gum arabic, 333 g water, 130 g glycerin.
  `[read]` (Paintmakers)
- A patent example: gum arabic 18, glycerin 2, potassium sorbate 0.1, water 16
  parts by weight with a vermilion pigment. `[secondary]`
- Gouache: measured composition or rheology, nothing found. Opaque colors are
  said to carry more pigment and less gum. `[secondary]` Queries: "watercolor
  paint composition ... conservation study rheology thesis gouache".

### C5. Acrylic

- Acrylic paint is a polymer latex with pigment; film formation is water loss,
  particle packing, coalescence, then polymer interdiffusion (see D4). `[read]`
  (Vandezande, on unpigmented vinyl acrylic latex)
- Artists' acrylic pigment and solids content by volume: nothing found. Queries:
  "acrylic artist paint composition volume solids film formation ... Golden".

### C6. Drawing ink, India ink, sumi

- India ink is fine soot in water; no binder is necessary for the colloid;
  gelatin or more commonly shellac may be added. Some artist pens use an acrylic
  binder. `[read]` (Wikipedia India ink)
- Chinese ink is soot and animal glue; glue coats the particles and is important
  to the dispersion (isoelectric point and size fell after collagenase
  treatment). `[read]` (Swider, abstract only)
- Historical glue to carbon ratio from about 1:4 in the best inks to 1:1.
  `[secondary]` (Penn Museum)
- Soot particle size 10–150 nm: see fluid.md. Carbon or binder percentages for
  bottled drawing ink, and ink viscosity versus concentration: nothing found.

---

## D. What happens as the liquid leaves or cures

### D1. Evaporation

- Relative evaporation rates, n-butyl acetate = 1: mineral spirits about 0.1
  `[secondary]`; water 0.3 or 0.36 `[secondary]`; water 45 on the scale where
  butyl acetate = 100, at 0% RH `[secondary]`.
- Turpentine: gum and wood turpentine evaporate practically alike, and specified
  mineral spirits evaporate similarly. `[read]` (NBS 1937) A numeric rate for
  turpentine: nothing found.
- A 50 µL watercolor drop on dry cold-press paper took about 2500 s to
  evaporate at 22 °C and 35% RH. `[read]` (González-Gutiérrez)
- Water drops (4 mm nominal radius) on glass dried in about 800 s; loss followed
  vapor-diffusion-limited evaporation within 2%. `[read]` (Deegan 1997)
- A spirit varnish (resin in turpentine) loses weight and dries much faster than
  an oil varnish, which gains weight by taking up oxygen. `[read]`
  (de Viguerie 2009)
- Latex film at laboratory conditions: water loss rate 3.04 × 10⁻⁴
  g·min⁻¹·cm⁻², close to literature 2.5–2.9 × 10⁻⁴; constant until 93.5–95.5%
  solids for these latexes (others report a drop at 60–75% solids, where
  particles touch). `[read]` (Vandezande)

### D2. Oil curing

Stages and mechanism:

- Autoxidation then polymerization. Oils have an induction period attributed to
  natural antioxidants, then take up oxygen. `[read]` (DePolo) In one bulk linseed sample viscosity was constant for the first 1.5
  days, then rose from 40 mPa·s to 125 mPa·s after about 3 days. `[read]`
  (DePolo)
- Gel point of linseed oil at 65% conversion with PbO, 89% without (see
  fluid.md). DePolo also reports that films at times beyond 4 days converged to
  similar shear moduli regardless of lead content (high-frequency measurement,
  films about 0.7–6 µm). `[read]`
- All paints show rapid initial oxygen uptake followed by mass loss from
  volatile decomposition products. `[read]` (Janas; ion migration study)

Pigment effect (200 µm applicator gap; dry to touch by scribe test) `[read]`
(ion migration study):

| Paint | Dry to touch |
|---|---|
| Cobalt blue | 24 h |
| Earth colors | 48–72 h |
| Raw and burnt umber (contain Mn) | 48 h |
| Raw and burnt sienna, red iron oxide, yellow ochre | 72 h |
| Titanium white | 20 days |
| Zinc white | 21 days |

- The same paper's text also states that umbers were dry after 24 h and siennas,
  red oxide and ochre after 48 h "in SET 1"; the two statements differ.
- Beside a lead white film: earths 24 h faster; titanium white 14 days; zinc
  white 7 days; cobalt blue little affected. `[read]`
- Oxygen uptake began at once in cobalt blue and earth films and after 3 days
  in titanium and zinc films. Co, Mn and Fe ions act as primary driers; Zn as
  auxiliary; Ti behaves much like Zn. `[read]`
- Lead white speeds drying. `[read]` (de Viguerie 2018) A synthetic umber was
  reported to retard oxygen uptake. `[secondary]` Ivory black as a retarder:
  nothing found in a source.

Thickness and skin:

- Oils high in linolenic acid can oxidize fast enough to form a surface skin
  that limits oxygen diffusion into the layer below. `[secondary]`
- Glazes: at least two days between thin layers. `[read]` (de Viguerie 2009)
- Through-dry time versus thickness, and a wrinkling thickness threshold:
  nothing found. Queries: "drying oil paint film ... wrinkling thickness skin
  formation oxygen diffusion depth".

### D3. Shrinkage

- Cumulative drying shrinkage of oil paint films after about 30 years: 0% (red
  iron oxide) to 1.7% (verdigris); 0.3% for sap green and zinc oxide. Four
  paints approached or exceeded their strain at break. Lead white shrank
  moderately and had comparatively high strain at break. `[read]` (Janas)
- One historical paint's linear shrinkage after more than 400 years was
  estimated at 9% from crack coverage. `[estimate]` `[read]` (Janas)
- Volume shrinkage on drying of fresh artists' acrylic, watercolor or oil:
  nothing found.

### D4. Coalescence (latex, acrylic)

- Stages: particles mobile in bulk water; packing into an ordered array and
  coalescence; maturation by polymer diffusion across particle boundaries. The
  polymer's glass transition must be at or below film temperature to coalesce.
  `[read]` (Vandezande)
- Water plasticizes vinyl acrylic polymer. Coalescence was somewhat faster with
  smaller particles; larger-particle products dried faster without surfactant
  effects. Skinning (surface coalescing before bulk) occurs in poorly
  stabilized latexes. `[read]` (Vandezande)

### D5. Viscosity as solvent leaves

- The concentrated-suspension laws of A2–A4 relate viscosity and yield stress to
  φ, which rises as liquid evaporates. A source giving a measured viscosity
  versus time for an evaporating artists' paint film: nothing found.
- Fresh litharge-oil media recover viscosity too slowly to overpaint before
  drying. `[read]` (de Viguerie 2009)

---

## E. Particle motion in a drying film or drop

### E1. Coffee ring and hard edges

- A pinned contact line means liquid evaporating at the edge is replaced from
  the interior; the outward flow can carry virtually all dispersed material to
  the edge. Conditions: nonzero contact angle, pinned line, evaporating
  solvent. Surface-tension gradients, diffusion, electrostatics and gravity
  were negligible in ring formation in their experiments. `[read]` (Deegan
  1997, 2000)
- Evaporative flux J(r) ∝ (R − r)^(−λ), λ = (π − 2θ_c)/(2π − 2θ_c); early ring
  mass grows as t^(2/(1+λ)). At θ_c ≈ 0.25 rad the prediction is t^1.37;
  measured exponent 1.3 ± 0.1. About 90% of 10 µm spheres reached the contact
  line in one experiment. `[read]` (Deegan 1997)
- A higher starting concentration gives a wider ring. Circulating surface
  tension (Marangoni) flows can interfere with the outward flow. `[read]`
  (Deegan 1997)
- Watercolor on dry paper: ring stains for all pigments tested. Ring width rose
  with concentration for colloidal-size pigments but not significantly for the
  larger black and blue pigments, attributed to settling. `[read]`
  (González-Gutiérrez)
- Watercolor on wet paper: patterns depended on how the water was distributed
  (puddles, surface film, water within fibers), not on its amount; colloidal
  inks formed dendrites around a ring in the last stage, non-colloidal inks
  uniform dense deposits. `[read]` (González-Gutiérrez)

### E2. Marangoni flows

- Temperature or surfactant differences along a drop surface create
  surface-tension gradients and flow, opposite in direction to the capillary
  flow. `[read]` (Marin group, surfactant study)
- Hu and Larson 2006: in octane drops thermal Marangoni flow moves the deposit
  to the center; in water it is weak. `[secondary]`

### E3. Settling

- Stokes terminal velocity: v = (2/9)·((ρ_p − ρ_f)/μ)·g·R². `[read]`
  (Wikipedia Stokes' law)
- Settling speed scales with particle size squared and falls with liquid
  viscosity; thixotropes and polymer thickeners build a network that gives
  soft, redispersible settling. `[secondary]`; thixotrope point `[read]`
  (UL-settle)
- In watercolor drops, most particles of the black and blue pigments settle on
  the order of seconds; those of red and pink pigments stay suspended. `[read]`
  (González-Gutiérrez) Their computed velocities are in a supplement that was
  not opened. A stated settling speed for a pigment in oil: nothing found.
  Queries: "Stokes settling velocity pigment particles ... settling rate mm per
  day".

### E4. Flooding and floating

- Floating: mottled or streaked surface from horizontal separation of pigments.
  Flooding: uniform but off-shade surface from vertical separation. (A reader
  comment on the page disputes which is which.) `[read]` (UL-flood)
- Surface tension differences drive convection in hexagonal Bénard cells;
  smaller, less dense, more mobile particles deposit at cell perimeters and
  larger, denser ones stay away from them. Thinning a latex paint with water
  can cause floating by shifting dispersant off the pigment. `[read]`
  (UL-flood)

### E5. Granulation, flocculation, backruns

- Granulation: pigment pools in small groups as the paint dries, a flocculated
  or curdled look. Works best wet-on-wet; appears on any watercolor paper;
  smooth paper lets pigment settle anywhere, rough paper pools it in the
  texture. Typical: ultramarines (French most), cobalt blue and green, cerulean,
  raw sienna, green earth, gold ochre, oxide black. `[read]` (Royal Talens)
- Texture (flocculation in ultramarine, fine powdery texture in cadmium or
  naphthol reds) becomes visible in diluted mixtures and disappears when built
  up in many thin layers; later layers over dried gum dry more slowly, giving
  granulating mixtures more time to separate. `[read]` (handprint mirror)
- Finer particles granulate less. `[secondary]` (Daniel Smith)
- Backruns and blooms: water flowing back into an unevenly damp region.
  `[secondary]` Beyond the Curtis et al. model (fluid.md), a physics study of
  backruns or of watercolor granulation: nothing found. Queries: "watercolor
  granulation flocculation backruns blooms physics study".

### E6. Stratification in drying films

- Film Péclet number Pe = v_ev·H/D (evaporation velocity, film height, particle
  diffusivity). Pe < 1: profile stays almost uniform; Pe > 1: particles
  accumulate under the descending surface. `[read]` (Fortini)
- Mixtures with large-particle Pe > 1 and small-particle Pe < 1: large particles
  on top. With both Pe much larger than 1: small particles on top, driven by an
  osmotic pressure gradient; seen in simulation and experiment; hindered at
  high initial volume fraction. `[read]` (Fortini)
- Pigments of micrometer size that sediment rather than diffuse are outside the
  assumptions of these colloidal results; no source read treats the case.

---

## F. Simulations with particles plus carrier and variable concentration

- Stuyck thesis (oil paint on mobile): shallow-water height field where
  kinematic viscosity is linearly interpolated between ν_min and ν_max from
  local pigment density θ over α ≤ θ ≤ β, and gravity is scaled by (1 − Φ(θ)),
  Φ a smooth Hermite step. Low density behaves like watercolor, high density
  holds shape. The paint is an empirical single field, not two phases. `[read]`
  (Stuyck; paper version summarized in fluid.md)
- Wetbrush: hybrid particle and grid liquid; each representation carries pigment
  color, a dryness value and an "oil density" that controls viscosity and
  transparency. `[read]` (Chen et al.)
- Zhang et al. 2024: multiphase SPH with per-particle phase fractions; a
  polymer-phase volume fraction α scales rest viscosity by κ = (1 − α)^(−n),
  n = 1.2 set empirically, plus shear thinning and thickening. Not about paint.
  `[read]` (Zhang)
- You et al. 2013: SPH paint with pigment concentration advected on liquid
  particles; no concentration-dependent viscosity reported. `[secondary]`
- Fortini et al. simulate two sizes of Brownian particles in a film with a
  falling interface (Langevin dynamics, no hydrodynamic flow). `[read]`
- A painting or ink system that tracks pigment volume fraction and derives
  viscosity or yield stress from a suspension law (Krieger–Dougherty or
  similar): nothing found. Queries: "computer graphics paint simulation
  particles carrier fluid pigment concentration dependent viscosity two-phase
  mixture model SIGGRAPH ink".

---

## Formulas

| Name | Formula | Symbols | Range of validity (as sourced) | Source |
|---|---|---|---|---|
| Einstein | η = η₀(1 + 2.5φ) | η₀ liquid viscosity, φ solid volume fraction | φ < ~0.15, spheres | Gentile |
| Batchelor | η = η₀(1 + 2.5φ + 7.6φ²) | as above | ~0.15–0.2 | Gentile |
| Shape-general linear | η = η₀(1 + [η]φ) | [η] intrinsic viscosity | dilute | Gentile |
| Krieger–Dougherty | η_r = (1 − φ/φ_m)^(−[η]φ_m) | φ_m max packing | concentrated, φ < φ_m | Dörr, He |
| Quemada / Maron–Pierce form | η_r = (1 − φ/φ_m)^(−2) | | concentrated | Dörr, He |
| Jamming divergence | η ∼ (φ_J − φ)^(−β) | φ_J jamming fraction | near jamming | Mari |
| Bingham | σ = σ_y + η_p γ̇ | σ_y yield stress, γ̇ shear rate | σ ≥ σ_y | Bonn |
| Herschel–Bulkley | σ = σ_y + K γ̇ⁿ | K consistency, n flow index | σ ≥ σ_y | Bonn |
| Casson | σ^½ = σ_y^½ + (η_p γ̇)^½ | | σ ≥ σ_y | Bonn |
| Yield stress near jamming | σ_y ∝ (φ_J − φ)^(−γ), γ ≈ 1 | | hard-sphere colloids | Bonn |
| Particles in a paste: modulus | G′(φ)/G′(0) = (1 − φ/φ_m)^(−2.5φ_m) | φ_m = 0.57 | noncolloidal spheres, yield-stress matrix | Mahaut |
| Particles in a paste: yield stress | τ_c(φ)/τ_c(0) = √[(1 − φ)(1 − φ/φ_m)^(−2.5φ_m)] | φ_m = 0.57 | as above | Mahaut |
| PVC | P/(P + B) | pigment and dry binder volumes | any | Janas |
| CPVC from oil absorption | 1/(1 + ρ·OA/93.5) | ρ density, OA g oil/100 g | linseed oil, non-flocculated | Abbott, Sands |
| Film density | below: ρ_p x + (1 − x)ρ_f; above: CPVC(ρ_p + (1 − x)ρ_f/x) | x pigment volume fraction | model | Abbott |
| Stokes velocity | v = (2/9)(ρ_p − ρ_f)gR²/μ | R radius, μ viscosity | isolated sphere, viscous flow | Wikipedia |
| Edge evaporation flux | J ∝ (R − r)^(−λ), λ = (π − 2θ_c)/(2π − 2θ_c) | R drop radius, θ_c contact angle | thin pinned drop | Deegan 1997 |
| Early ring growth | M ∼ t^(2/(1+λ)) | M ring mass | early times | Deegan 1997 |
| Film Péclet number | Pe = v_ev H/D | v_ev evaporation velocity, H height, D diffusivity | colloidal | Fortini |

## Measured or stated quantities

| Material | Quantity | Value | Units | Source |
|---|---|---|---|---|
| Linseed, nut, poppy oil | viscosity | about 0.04 | Pa·s | de Viguerie 2009 |
| Linseed oil | viscosity | 44 | mPa·s | DePolo |
| Turpentine | viscosity | 0.0015 | Pa·s | de Viguerie 2009 |
| Stand oil (SDS grade) | viscosity, 20 °C | 5,000–5,500 | mPa·s | stand oil SDS |
| Stand oil LEM 577 | viscosity, 20 °C | 57–63 | dPa·s | Oleon |
| Litharge-cooked oil (≥20 wt%) | yield stress | about 200 | Pa | de Viguerie 2009 |
| Megilp | yield stress | about 40 | Pa | de Viguerie 2009 |
| White oil paint thresholds | yield stress | 120 and 7 | Pa | Salvant Plisson `[read]`; measured values in yield-stress-and-leveling.md |
| Lead white | oil absorption | about 8 | wt% | de Viguerie 2018 |
| Common oil pigments | OA, density, CPVC | table B3 | | Sands 2016 |
| Artists' pigments | specific gravity | table B4 | | Golden |
| Lead white, chalk | particle size | 0.1–5 | µm | de Viguerie 2018 |
| Watercolor pigments | particle size | 99–5322 | nm | González-Gutiérrez |
| Watercolor tube paint | water | about 15 | vol% | handprint mirror |
| Watercolor dilution, most saturated | paint:water | 1:4 to 1:6 | by volume | handprint mirror |
| Silicone suspensions, φ 0.62–0.78 | yield stress | 3.4–185 | Pa | He |
| Watercolor drop, 50 µL on paper | evaporation time | about 2500 | s | González-Gutiérrez |
| Water drop on glass | drying time | about 800 | s | Deegan 1997 |
| Vinyl acrylic latex | water loss rate | 3.04 × 10⁻⁴ | g·min⁻¹·cm⁻² | Vandezande |
| Oil paints | dry-to-touch | 24 h to 21 days | | ion migration study |
| Oil paint films, ~30 years | cumulative shrinkage | 0–1.7 | % | Janas |
| Glue-bound grounds | PVC | 85–95 | % | Janas |

## Glossary

- **Agglomerate**: particles stuck firmly together; not readily redispersed.
- **Bénard cells**: hexagonal convection cells in a drying film.
- **CPVC**: pigment volume concentration at which binder just fills the voids.
- **Drier**: metal compound that catalyzes oil oxidation.
- **Flocculation**: loose, shear-reversible clumping.
- **Granulation**: visible clumped or settled pigment texture in watercolor.
- **Induction period**: delay before an oil takes up oxygen quickly.
- **Jamming**: state where particle contacts block flow.
- **Lean / fat**: less / more binder relative to pigment.
- **Oil absorption**: grams of linseed oil to make 100 g pigment into a paste.
- **Percolation**: a connected network first spanning the material.
- **PVC**: pigment volume over pigment plus dry binder volume (here not
  polyvinyl chloride).
- **Thixotropy**: viscosity falling under shear and recovering at rest.
- **Underbound**: too little binder to hold the particles.
- **Yield stress**: stress below which the material does not flow.

## Sources

### Full text

Read in whole or in the relevant sections of a complete copy.

- (de Viguerie 2009) de Viguerie, Ducouret, Lequeux, Moutard-Martin, Walter, "Historical evolution of oil painting media: a rheological study", C. R. Physique 10. https://comptes-rendus.academie-sciences.fr/physique/item/10.1016/j.crhy.2009.08.006.pdf
- (de Viguerie 2018) de Viguerie et al., "Re-interpretation of the Old Masters' practices through optical and rheological investigation: the presence of calcite", C. R. Physique 19. https://comptes-rendus.academie-sciences.fr/physique/item/10.1016/j.crhy.2018.11.003.pdf
- (Sands 2016) S. Sands, "Volume, Weight, and Pigment to Oil Ratios", Just Paint (text and Table 3 image). https://justpaint.org/volume-weight-and-pigment-to-oil-ratios/
- (MITRA fat paints) "Fast Drying, Fat Paints", MITRA forum archive. https://sites.udel.edu/cas-mitra/fast-drying-fat-paints/
- (Abbott) S. Abbott, "Critical Pigment Volume Concentration". https://www.stevenabbott.co.uk/practical-coatings/CPVC.php
- (UL-CPVC) UL Prospector, "Pigment Volume Concentration Part II". https://ulprospector.ul.com/795/pc-pigment-volume-concentration-part-ii/
- (UL-flood) UL Prospector, "Avoid pigment flooding and floating". https://ulprospector.ul.com/1579/pc-hydrophobic-pigments-flooding-and-floating/
- (Golden density) "Pigment density of Golden Artist Colors". https://goldenartistcolors.com/static/c962d3bd77644c85c08397da66fd906f/pigment-density-of-golden-artist-colors.pdf
- (Deegan 1997) Deegan et al., "Capillary flow as the cause of ring stains from dried liquid drops" (author manuscript). https://jfi.uchicago.edu/~tten/Science%20topics/Coffee.drops/Nagel.7.4.pdf
- (González-Gutiérrez) "Pattern formation by droplet evaporation and imbibition in watercolor paintings". https://arxiv.org/pdf/1909.09098
- (Brighton) "Pigment into Paint". https://blogs.brighton.ac.uk/viscommtech/pigment-into-paint
- (Paintmakers) "Gum Arabic and Honey Binder for Watercolor Paint". https://www.paintmakers.org/wp-content/uploads/2025/04/Watercolor-Gum-Arabic-Binder.pdf
- (Royal Talens) "Granulating colours". https://www.royaltalens.com/blogs/watercolour-paint/granulating-colours
- (Wikipedia) https://en.wikipedia.org/wiki/India_ink ; https://en.wikipedia.org/wiki/Stokes%27_law
- Stand oil safety data sheet. https://www.farg.nu/wp-content/uploads/2022/01/Linseed-Stand-Oil-2021-11.pdf
- (Oleon) https://www.oleon.com/products-solutions/linseed-stand-oil-lem-577-60-p

### Partial

Opened; only the sections needed were read.

- (Gentile) Gentile and Amin, "Rheology primer for nanoparticle scientists". https://arxiv.org/pdf/2208.11651
- (Dörr) Dörr, Sadiki, Mehdizadeh, "A discrete model for the apparent viscosity of polydisperse suspensions". https://arxiv.org/pdf/1202.3804
- (He) He, Lee, Kalyon, "Shear viscosity and wall slip behavior of dense suspensions of polydisperse particles". https://arxiv.org/pdf/1806.01900
- (Mari) Ness, Seto, Mari, "The physics of dense suspensions". https://arxiv.org/pdf/2105.04162
- (Bonn) Bonn, Denn, Berthier, Divoux, Manneville, "Yield stress materials in soft condensed matter". https://arxiv.org/pdf/1502.05281
- (Mahaut) Mahaut, Chateau, Coussot, Ovarlez. https://arxiv.org/pdf/0810.3487
- (Ovarlez) bidisperse suspensions in yield stress fluids. https://arxiv.org/pdf/1006.4215
- (Fortini) Fortini et al., "Dynamic stratification in drying films of colloidal mixtures". https://arxiv.org/pdf/1602.01106
- (Deegan 2000) "Contact line deposits in an evaporating drop". https://public.websites.umich.edu/~rddeegan/PDF/Coffee_Rings_3_PRE.pdf
- (Marin group) "Surfactant-driven flow transitions in evaporating droplets". https://arxiv.org/pdf/1511.07350
- (DePolo) "Using the quartz crystal microbalance to monitor the curing of drying oils", Anal. Chem. 2024. https://par.nsf.gov/servlets/purl/10569320
- (ion migration study) "Ion migration mechanisms in the early stages of drying and degradation of oil paint films", npj Materials Degradation 2024. https://www.nature.com/articles/s41529-024-00472-8
- (Janas) Janas et al., "Shrinkage and mechanical properties of drying oil paints", Heritage Science 2022. https://www.nature.com/articles/s40494-022-00814-2
- (Van Gogh reconstruction table) Table 5 only of "Reconstructing Van Gogh's palette ...", Heritage Science. https://heritagesciencejournal.springeropen.com/articles/10.1186/s40494-018-0181-6/tables/5
- (Vandezande) Vandezande and Rudin, "Film formation of vinyl acrylic latexes", J. Coatings Technology 1996. https://www.paint.org/wp-content/uploads/2021/09/SEPT96_Film-Formation-of-Vinyl-Acrylic-Latexes.pdf
- (UL-settle) UL Prospector, "Factors that influence pigment settling". https://ulprospector.ul.com/6458/pc-settle-down-factors-that-influence-pigment-settling-and-stability/
- (handprint mirror) https://bertverhees.github.io/pigmt1.html ; https://bertverhees.github.io/pigmt3.html ; https://bertverhees.github.io/tech16.html
- (NBS 1937) "Technical information on building materials", TIM-U6. https://www.govinfo.gov/content/pkg/GOVPUB-C13-2f0de77e5fddecdf0c22b18727b863c2/pdf/GOVPUB-C13-2f0de77e5fddecdf0c22b18727b863c2.pdf
- (Stuyck) PhD thesis, KU Leuven. https://graphics.cs.kuleuven.be/publications/phdTuur/files/phdThesisTuurStuyck.pdf
- (Chen et al.) Wetbrush. http://www.zhilichen.com/research/wet_brush/2015-WB.pdf
- (Zhang) "Multiphase viscoelastic non-Newtonian fluid simulation", CGF 2024. https://research-portal.uu.nl/ws/files/247036716/Computer_Graphics_Forum_-_2024_-_Zhang_-_Multiphase_Viscoelastic_Non_Newtonian_Fluid_Simulation.pdf

### Abstract only

- (Swider) Swider, Hackley, Winter, "Characterization of Chinese ink in size and surface". https://www.nist.gov/publications/characterization-chinese-ink-size-and-surface

### Not accessible (search summaries only)

- Salvant Plisson et al. 2014, "Rheology of white paints". https://hal.sorbonne-universite.fr/hal-01516143
- Mueller, Llewellin, Mader 2010, Proc. R. Soc. A, DOI 10.1098/rspa.2009.0445
- Genovese 2012 review of suspension shear rheology
- Natural Pigments pages on oil absorption and pigment specifications. https://www.naturalpigments.com/artist-materials/oil-absorption-in-artists-pigments
- Original handprint.com pages (refused)
- MITRA forum threads on solvent dilution, e.g. https://www.artcons.udel.edu/mitra/forums/question?QID=675
- Flatt and Bowen YODEL papers
- Routh, "Drying of thin colloidal films"; Schulz and Keddie 2018 stratification review
- Hu and Larson 2006
- Schoff, "Convective flow related defects" (page opened without the article body)

## Gaps remaining

- Salvant Plisson et al. 2014 has since been read (see
  yield-stress-and-leveling.md); its figures, including the flow curves and the
  yield stress against volume fraction plot, were not viewed.
- A flow curve or yield stress versus PVC series for any artists' paint (oil,
  watercolor, gouache, acrylic, ink) measured on the same pigment.
- Any suspension law fitted to pigments in linseed oil or gum arabic solution,
  with φ_m and [η] for real pigment shapes.
- Measured thixotropic recovery times for artists' paints.
- Oil absorption averages for ochres, cobalt blue, ivory and bone black,
  viridian and cadmium yellow; densities for alizarin, viridian and lead white
  from the same list as the others; ASTM D281 text.
- Gouache composition; artists' acrylic solids and pigment loading; bottled ink
  composition and viscosity.
- Numeric evaporation rate for turpentine; evaporation time of thin solvent
  films.
- Oil through-dry time versus film thickness, skin growth, wrinkling threshold.
- Volume shrinkage of fresh films on drying, for any of the media.
- Viscosity versus time or solids for an evaporating paint film.
- Stated settling speeds for pigments in oil or water.
- Physics studies of backruns and of watercolor granulation.
- Particle motion for mixtures that both sediment and diffuse in a drying film.
- Any painting simulation that derives rheology from a pigment volume fraction
  through a suspension law.
