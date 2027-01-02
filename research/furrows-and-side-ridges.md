# Furrows and side ridges in wet, stiff paint

What is published on two things a brush does to a wet layer that has a yield stress: the furrows its hairs leave (spacing, depth, how much closes again), and the split of pushed paint between ahead of the tool and its sides.

## How to read this

Every claim carries a tag.

- `[read]`: read in the text, equations or tables of the source.
- `[read, from figure]`: read by eye from a plot. Approximate.
- `[abstract]`: from the abstract only, including abstracts seen through a search or repository page.
- `[secondary: <where>]`: what one source says about another that was not read.
- `[arithmetic]`: computed here from quoted values. Assumed inputs are named.

Each source is marked with its material: **paint**, **other yield-stress material**, **Newtonian liquid**, **dry grains**, or **computer graphics rule**. Results are also marked as measured or as theory. "Theory" includes numerical solutions.

Symbols: τY yield stress, ρ density, g gravity, σ surface tension, μ viscosity, U speed, h height or thickness, λ wavelength or spacing, Ca = μU/σ. Some sources use other letters for the same things; the letters here are made uniform where that changes nothing.

Not repeated, because the repo holds it already: the Van Gogh relief (Salvant Plisson 2014), the Orchard leveling law, paint yield-stress data, the US 9030464 ridge map, and Wetbrush.

After compilation these were re-checked against the saved texts and matched:
the clay yield-stress bands and the "too cohesive to fill the groove" passage
(McGowan et al.); the line spacings of Lock et al.; the two mound formulas of
Lister & Hinton; and the furrow passage of Hewitt, Balmforth & McElwaine.
Nothing read from a figure was re-checked.

## What was read

**End to end (4):** Bico et al. 2004; Werner et al. 2025; Lister & Hinton 2022; Ball, Balmforth & Hewitt 2019.

**In part (28):** McGowan et al. 2024; Lock et al. 2024; Vera et al. 2024 (nearly all); Hua et al. 2024; Ji et al. 2021; Mironova et al. 2020; van Hengstum et al. 2018 (keyword search); Abbott's leveling page; Jerome et al. 2025; Sasaki et al. 2015; Kern et al. 2025 (first third); Hester & Squire 1997 (leveling section); Ashland article in PCI (through an extraction tool); Taylor-West & Hogg 2024 (most); Ribinskas et al. 2024; Ball 2026 (most); Ball 2017 (most); Hewitt, Balmforth & McElwaine 2012 (most); Hewitt & Balmforth 2012 (abstract and introduction); Percier et al. 2011 (nearly all); Sauret et al. 2014; Hinton et al. 2023; Balmforth's viscoplastic lecture notes; van der Klok et al. 2022; Jalaal et al. 2021; Baxter, Wendt & Lin 2004 (IMPaSTo); Baxter, Liu & Lin 2004 (keyword search); Cockshott 1991 (flow-rule sections).

**Abstract only (7):** Pearson 1960; Varela López et al. 2002; Coussot 1999; Maillard et al. 2016; Hulme 1974; Singh & Grimaldi 2015; Muravleva 2013.

---

## Question 1. Furrows

### 1.1 Direct measurements of brushmarks in paint

No source found here gives a table of furrow depth and spacing against paint, brush or film thickness. What was found:

**Ji et al. 2021**, "Discerning the painter's hand: machine learning on surface topography", *Heritage Science*. doi:10.1186/s40494-021-00618-w, arXiv:2106.07134. Paint, measured, dry. Read in part.

- Scanned paintings by four artists with a chromatic confocal profilometer: 12 × 15 cm areas, 50 µm point spacing, 200 nm height repeatability. `[read]`
- Brush strokes and associated features are described as "on the scale of hundreds of microns". `[read]`
- The information that identified the artist sat at lengths of 0.2–0.4 mm. The authors compare this with the bristle diameters of the brushes used, 0.25 and 0.65 mm. `[read]`
- Height maps are shown over −200 to +300 µm, relative to a local mean over a 100-pixel radius. This is the display range for the whole surface, not a furrow depth. `[read]`
- No list of furrow depths or spacings was found in the parts read. `[read]`

**Werner, Hościło, Mrozek & Molski 2025**, "Digitalisation of painting path topography for numerical modelling of low-relief surfaces", *Acta Mechanica et Automatica* 19(3). doi:10.2478/ama-2025-0050. Paint, measured, dry. Read end to end.

- Blue-light scans (0.08 mm point spacing) of brush paths on linen: four brushes, paint to medium from 1:1 to 1:20, slow and fast, straight and curved. `[read]`
- The text gives no heights, depths or spacings. `[read]`

**Mironova et al. 2020**, "Digital Cultural Heritage Preservation in Art Painting: A Surface Roughness Approach to the Brush Strokes", *Sensors* 20:6269. PMC7663586. Paint, measured, dry. Most read.

- A surface-roughness method for brush strokes. No furrow depth or spacing was found in the text. `[read]`

**van Hengstum et al. 2018**, scanner for crack patterns of paintings. doi:10.2312/gch.20181336. Paint. Keyword search only.

- Measures cracks. No brushmark data found. `[read]`

**Hester & Squire 1997**, "Rheology of Waterborne Coatings", *Journal of Coatings Technology*, January 1997. Latex house paint; typical values, not a measurement. Leveling section read.

- "The wavelength of a brush mark varies but is about 0.1 cm." No source or measurement is given for this 1 mm. `[read]`
- With wet thickness 0.01 cm, yield stress 2 dyn/cm² (0.2 Pa), surface tension 25 dyn/cm and that 1 mm wavelength, the authors calculate a final brushmark depth of about 6 × 10⁻⁵ cm (0.6 µm). `[read]` The same inputs give 6.5 × 10⁻⁵ cm. `[arithmetic]`
- A TA Instruments application note gives 0.06 mm for 0.2 Pa and a 0.1 mm wet film. `[secondary: search extract]` That is 100 times deeper than Hester & Squire's figure from the same formula; the note's wavelength was not seen. The formula varies as λ³, so a wavelength about 4.6 times longer would account for the difference. `[arithmetic]` Both figures are calculated, not measured.

**Ashland article, *Paint & Coatings Industry***, line profiles of wet paint drawn down with a leveling bar. Paint, measured, but not brushed.

- Marks are made by a notched leveling bar at a nominal 200 µm film. Peak height is reported only as a normalized value over time. No brush is involved. `[read]`

### 1.2 Ribbing (printer's instability) and film splitting

**Pearson 1960**, "The instability of uniform viscous flow under rollers and spreaders", *J. Fluid Mech.* 7:481–500. doi:10.1017/S0022112060000244. Newtonian liquid; theory with an experiment. Abstract only.

- A film drawn through a small gap between a roller or spreader and a plate is often ribbed rather than uniform. `[abstract]`
- Surface tension stabilizes. The most unstable wavenumber depends on σ/(μU) and on the geometry. `[abstract]`
- Experiments with a wide-angled wedge spreader agree with the theory for σ/(μU) between about 10 and 0.1. `[abstract]`

**Jerome, Trontin & Matas 2025**, "Ribbing patterns in inertial rotary drag-out", arXiv:2501.03956. Newtonian liquid. Its review of earlier work was read, not the whole paper.

- Printer's-instability gaps are typically 10 µm to 1 mm, and rib spacings "a few hundreds of micrometers to a few millimetres". `[read; the paper's summary of others]`
- Rib spacing generally falls as Ca^(−1/2). At large Ca it stops falling and is set by the gap as λ ∝ (gap)^(2/3). The constant depends on liquid properties and nip geometry. `[secondary: Jerome et al., citing Adachi et al. 1988]` Exponents checked on the page image.
- The pattern is described as analogous to a directional Saffman–Taylor instability. `[read]`

**Sasaki, Miyake & Nakata 2015**, "Visualization study of flow stability in reverse roll coating", *ISIJ International* 55(4):863–869. Newtonian liquid (glycerin and water, 1.2–44 cP); measured, steel roll against a rubber-covered roll. Read in part.

- Rib spacing rises with wet thickness and falls with speed and with viscosity. `[read]`
- At 44 cP and top roll 120 m/min, with the bottom roll at 30 m/min: about 0.44 mm at 4 µm wet thickness, about 0.84 mm at 11 µm. At 70 m/min: about 0.35 mm at 7 µm, about 0.70 mm at 13 µm. `[read, from figure 7]`
- So the spacing is about 50–110 times the wet thickness in this series. `[arithmetic]`
- At 7 µm wet thickness, top 120 and bottom 30 m/min: about 0.73 mm at the lowest viscosity plotted (about 2 cP), about 0.45 mm at 44 cP. `[read, from figure 8]`
- At 1.2 cP the meniscus was stable up to a speed ratio of about 2.5. `[read]`

**Varela López, Rosen et al. 2002**, "Rheological effects in roll coating of paints", *Latin American Applied Research*. Industrial paints for steel; measured. Abstract only.

- Ribbing appears above a critical speed. Threshold and waveform depend on paint rheology and surface tension. `[abstract]`

**Coussot 1999**, "Saffman–Taylor instability in yield-stress fluids", *J. Fluid Mech.* 380:363–376. doi:10.1017/S002211209800370X. Other yield-stress material; theory. Abstract only.

- The dispersion equation resembles that for ordinary viscous fluids, but the viscous terms contain the yield stress. The fastest-growing wavelength can therefore be extremely small even as the speed goes to zero. `[abstract]`

**Kern, Olsen, Moura & Carlson 2025**, "Patterning surface textured plates with a viscoplastic fluid", arXiv:2506.23746. Other yield-stress material (Carbopol, 30 Pa); measured. First third read.

- Two plates of 25 mm radius, 0.1–5 mm apart, are pulled apart at 10–1000 µm/s. The fluid is left either as a single bump or as a fingered footprint. `[read]`
- A plate texture 500 µm high controls the footprint shape and has little effect on the pulling force. `[read]`

**Abbott, "Levelling"**, stevenabbott.co.uk. House paint and rollers; expert statement without data.

- Says many "brush strokes" and roller marks come from ribbing rather than directly from the brush. Small gaps, low speed and low viscosity give smoothness; higher speed gives closer lines. `[read]`
- Says of carrying the ribbing theory over: "I don't know a good way to translate that to paint brushes and rollers". `[read]`

### 1.3 Bristles clumping when wet

**Bico, Roman, Moulin & Boudaoud 2004**, "Elastocapillary coalescence in wet hair", *Nature* 432:690. doi:10.1038/432690a. Newtonian liquid (silicone oil, perfectly wetting) on a model brush of parallel polyester strips; measured, with theory. Read end to end.

- As the brush is drawn out of the liquid, neighboring bundles join in pairs, then pairs of pairs. `[read]`
- Joining length for a pair: L_dry⁴ = (9/2) d² L_EC². For a bundle of N: L_dry⁴ = (9/16) N³ d² L_EC². Here d is the strip spacing, L_EC = (κ/σ)^(1/2), and κ is the strip's bending stiffness per unit width. `[read]`
- So the largest bundle for strips of length L grows as N_max ∝ L^(4/3), and shrinks as stiffness or spacing rises. `[arithmetic]` (rearranged from the formula above)
- Smaller bundles occur too. The mean is 0.67 N_max. `[read]`
- Tests: strips 25 mm wide and 1 mm apart. L_EC was 47, 150 and 370 mm for strips 50, 100 and 170 µm thick. `[read]`
- Bundles held about 2 strips at 5–10 mm and up to about 28 at about 80 mm. `[read, from figure]`
- The authors say the process "should extend to different geometries (such as fibrous materials)". They did not test a round brush, a loaded brush, a yield-stress liquid, or the marks a brush leaves. `[read]`

Searches found no source that links bundle size to brushmark spacing.

### 1.4 A hair, needle or tool dragged through a yield-stress material: does the groove close?

**McGowan, Salian, Baas, Peakall & Best 2024**, "On the origin of chevron marks and striated grooves, and their use in predicting mud bed rheology", *Sedimentology* 71:687–708. doi:10.1111/sed.13148. Other yield-stress material (kaolinite clay in seawater); measured. Read in part.

Setup: a spiked ball, diameter 52 mm, mass 0.1185 kg, spikes 6.5 mm long and 5 mm wide, sinking under its own weight and dragged under water at 54 ± 16 mm/s. `[read]` Yield stresses were calculated from bed density, not measured on the beds. `[read]` The tool's load is fixed, so a stiffer bed is also penetrated less. Every trend below mixes the two effects.

| Yield stress | What was left |
|---|---|
| 50 Pa | No lasting mark `[read]` |
| 58.9–71.6 Pa | Clay moved sideways and over the top, and most of it filled the groove immediately. Groove no more than 5 mm deep and 6 mm wide. No fine lines, no side ridges. `[read]` |
| 71.6–82.8 Pa | Deepest grooves. Walls collapsed behind the tool as lumps. Side ridges up to 5 mm. The clay was too cohesive to fill the groove. `[read]` |
| 82.8–158 Pa | Narrower, shallower grooves; thinner ridges, about 2 mm; sharp parallel lines `[read]` |
| 158–274.7 Pa | Grooves 0.6–2.7 mm deep with sharp parallel lines. Side ridges absent at 274.7 Pa according to the text. `[read]` |

- Figure 8 gives a maximum depth of about 15.5 mm at about 75 Pa with side ridges averaging about 3.6 mm, and a depth of about 8 mm at 91 Pa with ridges of about 2 mm. `[read, from figure]`
- At 274.7 Pa the same figure plots about 0.8 mm of "maximum deposition", where the text says ridges are absent. `[read, from figure]`
- Groove width was about 56 mm near 75 Pa and about 19 mm at 275 Pa. `[read, from figure]`

**Lock, Reid, Baas & Peakall 2024**, "Preservation of groove mark striae formed by armoured mud clasts", *The Depositional Record*. doi:10.1002/dep2.309. Same clay; measured. Read in part.

Setup: a 50 mm, 0.15 kg ball with sand or gravel glued on, dragged at 74 ± 22 mm/s over beds of 74.4, 91.3 and 274.7 Pa. `[read]`

- Coarse points leave lines about one point apart: gravel of 4.16 mm gave 3.84–4.49 mm. `[read]`
- Fine points do not: coarse sand of 0.552 mm gave 0.65–0.83 mm, and fine sand of 0.123 mm gave about 0.6 mm (0.59 ± 0.20 mm at 91.3 Pa, 0.61 ± 0.11 mm at 274.7 Pa). `[read]` The fine-sand spacing is about five times the grain size. `[arithmetic]`
- In the softest bed, the clay could "partially or fully" restore a smooth groove "by infilling of the striae behind the moving tool". The authors attribute this to shear breaking bonds between clay particles and lowering the viscosity. `[read]`
- Continuity of fine-sand lines rose from under 10% to 89% as yield stress rose. For coarse sand it rose from 73% to 98%. `[read]`
- A smooth ball left a groove with no lines. `[read]`

**Vera et al. 2024**, "Optimization of the Rheological Properties of Fumed-Silica-Based Supporting Baths for Embedded Printing and Reduction of the Effect of Crevasse Formation", *Advanced Materials Technologies* 10(6). doi:10.1002/admt.202400533. Other yield-stress material (silica gels); simple criterion checked against images. Nearly all read.

- A needle 0.7 mm across, about 12 mm deep, moving at 15 mm/s, leaves an open slot. The slot collapses where hydrostatic pressure exceeds the yield stress. The height left standing is h = τY/(ρg). `[read]`
- Predicted heights were 0.8, 3 and 21 mm for 10, 37 and 248 Pa. `[read]` The images show none, a low one and a high one. No measured heights are given. `[read]`
- The criterion leaves out surface tension. `[read]`
- For paint at 4–540 Pa and an assumed density of 1500 kg/m³, the same expression gives 0.3–37 mm. `[arithmetic]` The source does not apply it to paint or to thin layers.

**Hua et al. 2024**, "Filament formation mechanisms in yield-stress fluid-enabled embedded ink writing", *Additive Manufacturing* 91:104353. Other yield-stress material (nanoclay and hydrogel baths); measured. Read in part.

- Whether the slot behind the needle fills depends on the recovery ("thixotropic") time. With a long one, the liquefied bath fills the slot. With a short one, it sets again before it can. `[read]`

**Hewitt, Balmforth & McElwaine 2012**, "Granular and fluid washboards", *J. Fluid Mech.* doi:10.1017/jfm.2011.523. Carbopol (30 ± 10 Pa), joint compound, syrup, glass beads; measured. Most read.

- A plate 5 cm wide, tilted at 30° and free to rise and fall, was towed over a 2.5 cm layer at 7–53 cm/s. Below a threshold speed it "dug out a shallow, uniform furrow in the substrate, displacing a small amount of the material to either side". `[read]`
- In syrup the furrow slowly leveled out. In the yield-stress and granular materials the pattern was permanent. `[read]`
- Above the threshold speed the plate bounces and leaves cross-ripples. `[read]`

No free-surface study of a thin cylinder (a hair) dragged along or through a thin yield-stress layer was found.

---

## Question 2. Spill at the sides

### 2.1 Closest theory: a blade with ends

**Lister & Hinton 2022**, "Using a squeegee on a layer of viscous or viscoplastic fluid", *Phys. Rev. Fluids* 7:104101. Accepted manuscript in the Cambridge repository (handle 1810/341385). Newtonian and Bingham liquids; theory only, no experiment. Read end to end.

Setup: a blade of length 2L touching the base, so nothing passes beneath it, moves at speed U through a layer of depth h∞. Flow is driven by gravity only, slopes are shallow, and surface tension is left out. `[read]`

- **Mechanism.** In steady motion all the fluid met by the blade goes around its ends. What drives it sideways is the slope of the mound, which is highest at the middle and falls toward the ends. `[read]`
- **Blade square to the motion, high yield stress.** With lengths scaled by h∞ and ρgh∞³/(μU), and B = τY h∞/(μU):
  - mound height along the blade: h0 ~ (15/2)^(1/5) B^(2/5) (ℒ² − y²)^(1/5) `[read]`
  - profile ahead of the blade: h² = h0² − 2Bx, reaching forward (h0² − 1)/(2B) `[read]`
- **In dimensional form** the mid-blade height is h0 = h∞ · 7.5^(1/5) · [τY L/(ρg h∞²)]^(2/5), and the forward reach is ρg(h0² − h∞²)/(2τY). **Speed cancels.** `[arithmetic]`
- **Newtonian:** h0 ~ [126(ℒ² − y²)]^(1/7). Speed does not cancel. `[read]`
- A yield stress makes the mound deeper and keeps it closer to the blade. `[read]`
- **Angled blade ("snow plough").** The mound is smaller, because fluid is carried along the blade. At high yield stress h0 ~ (3By/sin α)^(1/3), where y is the sideways distance from the leading end and α the tilt from square (α = 0 is a square blade); Newtonian h0 = [1 + 12y cot α]^(1/4). `[read]`
- The authors say the high-yield-stress results hold for any Herschel–Bulkley fluid. `[read]`
- Left open by the authors: a blade with a gap beneath it (leakage against side flow), and how the ridge shed at each end spreads into the cleared track. `[read]`
- **Size check at brush scale.** For τY = 100 Pa, L = 5 mm, h∞ = 0.2 mm and an assumed 1500 kg/m³, the formula gives a mound about 4.4 mm high reaching about 1.4 mm forward. `[arithmetic]` That is taller than it is long, so it breaks the theory's own shallow-slope assumption.

### 2.2 Scraping with no ends: what stays under and what goes ahead

**Taylor-West & Hogg 2024**, "Scraping of a thin layer of viscoplastic fluid", *Phys. Rev. Fluids* 9:053301. doi:10.1103/PhysRevFluids.9.053301. Hair gel (70 Pa); theory with preliminary experiments. Two-dimensional, so no side flow. Most read.

- Layers of 1 and 2 cm, gaps about 0.6–6 mm, speeds about 0.4–8.5 mm/s. `[read]`
- A roughly triangular mound grows ahead. Behind is a uniform layer about as thick as the gap. `[read]`
- Early on, mound height and length grow as the square root of time. `[read]`
- Slip at the base makes the mound lower and longer. `[read]`
- Ripples appeared behind the scraper at slow speed and narrow gap (gaps 3 and 0.6 mm, both at about 0.4 mm/s). Their wavelength seemed to be set by the gap. The mechanism is not known. `[read]`
- Surface tension is described as significant below the capillary length, at most 2.7 mm for their gel. `[read]`

**Maillard, Mézière, Moucheront, Courrier & Coussot 2016**, "Blade-coating of yield stress fluids", *J. Non-Newtonian Fluid Mech.* 237:16–25. doi:10.1016/j.jnnfm.2016.10.002. Carbopol; measured. Abstract only.

- The layer left is uniform and about 10% thicker than the gap, possibly from elastic recovery. `[abstract]`
- A heap of growing volume sits ahead, sheared in a band between two nearly undeformed blocks. `[abstract]`
- Mound height grows as the square root of its length. `[secondary: Taylor-West & Hogg]`

**Ribinskas, Ball, Penney & Neufeld 2024**, "Scraping of a viscoplastic fluid to model mountain building", *J. Fluid Mech.* doi:10.1017/jfm.2024.908. Ultrasound gel (99–109 Pa); theory and experiment, two-dimensional. Read in part.

- Layers 0.95–3.9 cm, speeds 0.25–4 mm/s. The wedge grows as predicted and its surface collapses onto one shape. `[read]`
- Creases formed on the surface at every speed and depth tried. `[read]`

**Ball 2026**, "Uniaxial compression of a yield stress fluid", *Phys. Rev. Fluids* 11:113301. doi:10.1103/x9t6-4324. Petroleum jelly (76.6 ± 3.2 Pa); 39 experiments. Most read.

- Compressing a 3–10 mm layer along its length wrinkles the surface. The wavelength is about equal to the layer thickness, whatever the Bingham number (130–340). Amplitude grows in proportion to Bingham number times thickness. `[read]`
- Troughs are sharp and crests smooth. A Newtonian fluid did not wrinkle. `[read]`

**Singh & Grimaldi 2015**, "Three-dimensional blade coating of complex fluid", APS Division of Fluid Dynamics, KP2.10. Carbopol. Abstract only.

- Spreads a finite volume against a blade and varies volume, blade height, blade angle and speed. The abstract gives no numbers. `[abstract]`

### 2.3 Flow around a fixed obstacle

**Hinton, Hewitt & Hogg 2023**, "Obstructed free-surface viscoplastic flow on an inclined plane", *J. Fluid Mech.* 964:A35. doi:10.1017/jfm.2023.389. Yield-stress liquid on a slope; theory. Read in part.

- The pond upstream deepens with yield stress and with obstacle width. `[read]`
- Stagnant zones form upstream and downstream. For a narrow obstacle at high yield stress the stagnant zone wraps the whole obstacle. `[read]`
- This flow is driven by gravity down a slope, not by a moving tool. `[read]`

### 2.4 Dry grains, for contrast

**Percier et al. 2011**, *Phys. Rev. E* 84:051302, arXiv:1107.5494. Dry sand, 300 µm. Nearly all read.

- Plough drag and lift are proportional to the mass of the wedge ahead and do not depend on speed. `[read]`
- Side fins stopped sideways escape, so there is no side-flow result. `[read]`

**Sauret et al. 2014**, *J. Fluid Mech.* 748:143. doi:10.1017/jfm.2014.181, arXiv:1405.0183. Dry grains. Read in part.

- Two stages: quick avalanching ahead of the blade, then a much slower sideways spread, modeled as drift plus diffusion. `[read]`

### 2.5 Levees

**Hulme 1974**, *Geophys. J. R. Astron. Soc.* 39:361–383. Lava as a Bingham liquid; theory. Abstract only.

- Yield stress sets the flow's dimensions, and levee width on a given slope reflects it. `[abstract]` The formula was not confirmed and is not quoted. The mechanism is a flow draining downhill under gravity, not a pushed paste.

### 2.6 Pressing down: squeeze flow and the dab

**Ball, Balmforth & Hewitt 2019**, "Indentation into a plastic fluid layer", *Proc. R. Soc. A* 475:20180747. doi:10.1098/rspa.2018.0747, PMC6501664. Theory, and Carbopol (about 38 Pa) in layers 0.6–6.2 cm deep. Read end to end.

- **Threshold in theory.** A flat plate does not sink until its load passes a threshold that rises as the layer gets thinner. For a shallow layer and a plate of contact length a and width W, with load m and starting depth h0, it sinks only if τY < 2mgh0/(Wa²). For a deep layer the critical load is (2 + π)τY a per unit width. `[read]`
- **Threshold in the experiments.** There was an abrupt increase in sinking at a load that depended on layer depth, but no true threshold below which the surface stayed undeformed. The abrupt sinking came at higher loads than the shallow theory gives. An edge correction, M ≈ 2(1 + 8.32h0/a), brings it much closer. `[read]`
- **Where it stops.** In the shallow theory with little gravity, a plate stops after sinking a fraction 1 − 2/M of the layer, where M = 4mgh0/(τY W a²), written here with the full contact length a. `[read]` A layer under a fixed load therefore thins to 2/M of its starting thickness. `[arithmetic]`
- **Where the paste goes.** It piles up just outside the contact. With little gravity the pile is a near-vertical face at the contact line. With gravity its profile is h² = h*² ± 2τY(x − x*)/(ρg). `[read]`
- **Time.** In one test the plate was still sinking by more than 1 mm over about a minute. `[read]`
- **Lifting off.** If no air gets under, suction pulls the piled material back. In Carbopol a filament stretched and pinched off, which "completely destroys the impression". If air does get in, the base of the print stays and its sides slump. `[read]`

**Ball 2017**, "Indentation of Deformable Plastic Layers", Woods Hole GFD report. Joint compound (35 ± 5 Pa, 1517 kg/m³), layers 1–4 cm. Most read.

- Treats three lift-off cases separately: reverse squeeze, avalanching and adhesion. `[read]`

**Balmforth, "Viscoplastic asymptotics and other analytical methods"** (lecture notes), and **Muravleva 2013**, arXiv:1306.6174. Bingham squeeze flow; theory.

- In the plastic limit the pressure gradient between closing plates is 2τY/h in size. `[read: Balmforth]` So pressure rises linearly from the edge inward, and more steeply as the gap closes. `[arithmetic]`
- The central region is a weakly yielded "pseudo-plug", not a rigid one. `[abstract: Muravleva]`

### 2.7 Rules used in paint programs

| Source | Rule for paint moved by the tool | Measured or invented |
|---|---|---|
| IMPaSTo: Baxter, Wendt & Lin 2004 | Paint moves at half the brush's tangential speed, plus a "squish" velocity −c∇p, where p is how deep the brush sinks into the height field. Speeds are clamped to one cell per step, and volume is conserved. `[read]` | Invented. The squish term is called a "simple heuristic", and transfer constants are values "found to work well". `[read]` |
| Viscous Paint Model: Baxter, Liu & Lin 2004 | 3D Stokes flow. Surface tension is not in the model; a smoothing filter stands in for it. No yield stress. `[read]` | Physical equations; no comparison with measured paint found `[read]` |
| Wet and Sticky: Cockshott 1991, thesis, theses.gla.ac.uk/78293 | Cells hold counts of paint particles. Surplus moves to a randomly picked left or right neighbor if that neighbor holds less paint, with a probability set by liquid content. Gravity moves surplus downhill. "Surface tension" is a count of sides touching dissimilar paint. `[read]` | Invented. The thesis calls its surface-tension values "just relative, not absolute". `[read]` |

- IMPaSTo's squish sends paint down the penetration gradient, so the front-to-side split follows from the brush footprint. `[read]` for the rule; the consequence is `[arithmetic]`. There is no yield-stress term. `[read]`
- No graphics paper found states a measured front-to-side split.

### 2.8 Edge names in the coatings trade

Nothing measured was found on a brush or knife under "fat edge", "picture framing", "edge bead" or "side leakage".

---

## Order of events and leveling

**What the tool leaves at once**

- A scraper leaves a uniform layer close to the gap height. After a short adjustment that layer is unyielded and changes very slowly (gel, 70 Pa). `[read: Taylor-West & Hogg]`
- In soft clay (58.9–71.6 Pa) the groove filled immediately behind the tool. From 71.6 Pa up it did not. `[read: McGowan et al.]` These values belong to that tool and scale.
- Filling just behind the tool depends on how fast the structure recovers, not only on yield stress. `[read: Hua et al.]`
- Lifting the tool is a separate event that can erase or reshape the print. `[read: Ball, Balmforth & Hewitt]`

**What relaxes afterward**

- In syrup the furrow and side ridges level out. In Carbopol and joint compound the pattern stayed. `[read: Hewitt, Balmforth & McElwaine]`
- **van der Klok, Tieman & Jalaal 2022**, "Viscoplastic Lines", arXiv:2212.13306. Carbopol, 4.0–102 Pa; measured and theory; read in part. A filament laid on a wetted surface spreads sideways under surface tension and stops at a finite width.
  - Theory: R/L = 1.59 J^(−1/5). Fit to measurements: R/L = 1.859 J^(−0.156). R is the final half-width, L the square root of the cross-section area, and J = τY L/σ. `[read]`
  - The authors put the capillary pressure of a millimeter-size filament at order 10 Pa. Materials near or below that yield stress spread easily; much stiffer ones keep their shape. `[read]`
- **Jalaal, Stoeber & Balmforth 2021**, "Spreading of viscoplastic droplets", arXiv:2010.02894. Carbopol; theory, simulation and experiment; read in part. Final droplet radius scales as J^(−1/7) when surface tension drives it. When gravity drives it, it scales as (ρgL/τY)^(1/5) and surface tension drops out. `[read]`

**Does either effect depend on leveling?**

- Neither the side-flow theory (Lister & Hinton) nor the slot criterion (Vera et al.) contains surface-tension leveling. `[read]`
- Ribbing does contain surface tension, as the force that resists it while the film splits. `[abstract: Pearson]`
- No source found follows one furrow in paint from the passing of the hair through to its final depth.

---

## Measured quantities

| Material | Quantity | Value | Conditions | Source |
|---|---|---|---|---|
| Dry paint | Length scale that identifies the artist | 0.2–0.4 mm | Bristles 0.25 and 0.65 mm | Ji 2021 `[read]` |
| Kaolinite clay | Groove that mostly refilled | ≤5 mm deep, 6 mm wide | 58.9–71.6 Pa, 52 mm spiked ball, 54 mm/s | McGowan 2024 `[read]` |
| Kaolinite clay | Greatest groove depth; mean ridge height | ~15.5 mm; ~3.6 mm | ~75 Pa, same tool | McGowan 2024 `[read, from figure]` |
| Kaolinite clay | Groove depth | 0.6–2.7 mm | 158–274.7 Pa, same tool | McGowan 2024 `[read]` |
| Kaolinite clay | Line spacing, 4.16 mm points | 3.84–4.49 mm | 74.4–274.7 Pa | Lock 2024 `[read]` |
| Kaolinite clay | Line spacing, 0.552 mm points | 0.65–0.83 mm | Same | Lock 2024 `[read]` |
| Kaolinite clay | Line spacing, 0.123 mm points | 0.59 ± 0.20; 0.61 ± 0.11 mm | 91.3; 274.7 Pa | Lock 2024 `[read]` |
| Glycerin–water, 44 cP | Rib spacing | ~0.44 to ~0.84 mm | Wet film 4 to 11 µm, rolls 120/30 m/min | Sasaki 2015 `[read, from figure]` |
| Silicone oil, polyester strips | Strips per bundle | ~2 to ~28 | Strip length 5–10 mm to ~80 mm, 1 mm apart | Bico 2004 `[read, from figure]` |
| Silicone oil, polyester strips | Mean bundle size | 0.67 N_max | Same | Bico 2004 `[read]` |
| Carbopol | Layer left / gap | ~1.1 | Blade coating | Maillard 2016 `[abstract]` |
| Petroleum jelly, 76.6 Pa | Wrinkle wavelength / thickness | ~1 | Layers 3–10 mm, 0.9–3.9 mm/s | Ball 2026 `[read]` |
| Carbopol, 4.0–102 Pa | Final filament half-width | 1.859 J^(−0.156) × L | σ taken as 0.072 N/m | van der Klok 2022 `[read]` |

Side-ridge height in paint: no measured value found.

## Formulas and criteria

| Name | Formula | Valid for | Source |
|---|---|---|---|
| Side-draining mound, square blade | h0 = h∞ · 7.5^(1/5) · [τY L/(ρg h∞²)]^(2/5) at mid-blade; L is the half-length | No gap, shallow slopes, high yield stress, steady, no surface tension; untested | Lister & Hinton 2022; dimensional form `[arithmetic]` |
| Mound profile ahead | h² = h0² − 2τY x/(ρg) | Same | Lister & Hinton 2022; dimensional form `[arithmetic]` |
| Angled blade | h0 = h∞ · [3τY y/(ρg h∞² sin α)]^(1/3) | Same | Lister & Hinton 2022; dimensional form `[arithmetic]` |
| Newtonian square blade | h0 ~ [126(ℒ² − y²)]^(1/7), scaled | No yield stress, long blade | Lister & Hinton 2022 `[read]` |
| Standing slot height | h = τY/(ρg) | Deep slot, no surface tension; checked by eye only | Vera 2024 `[read]` |
| Largest wet bundle | N_max³ = (16/9) L⁴/(d² L_EC²) | Parallel strips, perfectly wetting liquid | Bico 2004, rearranged `[arithmetic]` |
| Rib spacing, low Ca | λ ∝ Ca^(−1/2) | Newtonian film splitting | `[secondary: Jerome 2025]` |
| Rib spacing, high Ca | λ ∝ (gap)^(2/3) | Newtonian film splitting | `[secondary: Jerome 2025, citing Adachi 1988]` |
| Plate sinks if | τY < 2mgh0/(W a²), a the full contact length | Shallow layer, plastic limit; experiments needed higher loads | Ball 2019 `[read]` |
| Plate stops at | sunk fraction = 1 − 2/M | Shallow layer, low gravity | Ball 2019 `[read]` |
| Squeeze pressure gradient | 2τY/h in size | Thin gap, plastic limit | Balmforth notes `[read]` |
| Final filament half-width | R/L = 1.59 J^(−1/5) | Small J, surface tension only | van der Klok 2022 `[read]` |

## Not found

- Measured brushmark spacing against wet film thickness, for any paint.
- Measured depth of a furrow just behind the hair compared with its later depth, for any paint.
- Any link between bristle bundle size and brushmark spacing.
- A ribbing experiment with a brush. The ribbing sources here use rollers, spreaders or drums.
- A thin cylinder dragged through a thin free-surface layer of yield-stress fluid.
- An experiment on a finite-width blade or brush in a yield-stress layer that reports the front-to-side split.
- A theory of that split with both a gap under the tool and open ends. Lister & Hinton name it as open.
- Measured side-ridge height beside a brush or palette-knife stroke.
- A graphics paper whose side-ridge rule was fitted to measured paint.

## Not obtained

Paywalled, blocked to automated access, or no online text located:

- Smith, Orchard & Rhind-Tutt 1961, "The application of paint films". No text or abstract found.
- Pitts & Greiller 1961; Adachi et al. 1988; Coyle et al. 1990. Not obtained; Adachi and Coyle are known here only through Jerome et al.
- Pearson 1960, full text. Abstract in 1.2.
- Coussot 1999, full text. Abstract in 1.2.
- Varela López et al. 2002, *Latin American Applied Research* (dead link), and the companion paper, *J. Non-Newtonian Fluid Mech.* 103, doi:10.1016/S0377-0257(01)00165-3.
- Maillard et al. 2016, full text. Abstract in 2.2.
- Hulme 1974, full text. Abstract in 2.5.
- Engmann, Servais & Burbidge 2005, doi:10.1016/j.jnnfm.2005.08.007; Covey & Stanmore 1981; Scott 1931.
- Kim & Mahadevan 2006, on capillary rise between elastic sheets.
- Baxter's dAb paper (dead link).

Leads from the brief that were not followed up: Tokpavi, Magnin & Jay 2008; Chaparian & Frigaard; Duprat; Savage; tines in soil mechanics. Nothing is claimed about them. Okaichi et al. 2008 (virtual painting knife, doi:10.1007/s00371-008-0257-5) surfaced again and was not read.

## Sources

**Furrows**

- Bico et al. 2004: doi:10.1038/432690a
- Hester & Squire 1997: paint.org/wp-content/uploads/2021/09/jctJAN97-Hester.pdf
- Hewitt, Balmforth & McElwaine 2012: doi:10.1017/jfm.2011.523
- Hua et al. 2024: *Additive Manufacturing* 91:104353, par.nsf.gov record 10563384
- Jerome, Trontin & Matas 2025: arXiv:2501.03956
- Ji et al. 2021: doi:10.1186/s40494-021-00618-w
- Kern et al. 2025: arXiv:2506.23746
- Lock et al. 2024: doi:10.1002/dep2.309
- McGowan et al. 2024: doi:10.1111/sed.13148
- Mironova et al. 2020: PMC7663586
- Pearson 1960: doi:10.1017/S0022112060000244
- Coussot 1999: doi:10.1017/S002211209800370X
- Sasaki, Miyake & Nakata 2015: *ISIJ International* 55(4):863–869
- van Hengstum et al. 2018: doi:10.2312/gch.20181336
- Vera et al. 2024: doi:10.1002/admt.202400533
- Werner et al. 2025: doi:10.2478/ama-2025-0050
- Abbott: stevenabbott.co.uk/practical-coatings/levelling.php
- Ashland article: pcimag.com/articles/101065
- TA Instruments note RH059: search extract only

**Side flow, scraping and squeezing**

- Ball 2017: Woods Hole GFD report
- Ball, Balmforth & Hewitt 2019: doi:10.1098/rspa.2018.0747
- Ball 2026: doi:10.1103/x9t6-4324
- Balmforth: "Viscoplastic asymptotics and other analytical methods", lecture notes
- Hewitt & Balmforth 2012: doi:10.1016/j.jnnfm.2011.11.008. Two-dimensional bearing theory; its abstract says yield stress has a relatively weak effect on the washboard instability `[abstract]`
- Hinton, Hewitt & Hogg 2023: doi:10.1017/jfm.2023.389
- Hulme 1974: *Geophys. J. R. Astron. Soc.* 39:361–383
- Lister & Hinton 2022: *Phys. Rev. Fluids* 7:104101
- Maillard et al. 2016: doi:10.1016/j.jnnfm.2016.10.002
- Muravleva 2013: arXiv:1306.6174
- Percier et al. 2011: arXiv:1107.5494
- Ribinskas et al. 2024: doi:10.1017/jfm.2024.908
- Sauret et al. 2014: doi:10.1017/jfm.2014.181
- Singh & Grimaldi 2015: APS DFD abstract KP2.10
- Taylor-West & Hogg 2024: doi:10.1103/PhysRevFluids.9.053301

**Relaxation**

- Jalaal, Stoeber & Balmforth 2021: arXiv:2010.02894
- van der Klok, Tieman & Jalaal 2022: arXiv:2212.13306

**Paint programs**

- Baxter, Liu & Lin 2004: UNC technical report 04-006
- Baxter, Wendt & Lin 2004 (IMPaSTo): gamma.cs.unc.edu/IMPASTO
- Cockshott 1991: theses.gla.ac.uk/78293
