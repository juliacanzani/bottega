# Particle-laden liquid meeting a porous surface

Notes on how liquid enters pores and whether pigment goes with it, is filtered out on top, or is driven in by pressure. A collection of what sources say; no design content. Compiled 2027-01-01.

Companion to `surfaces.md` (Washburn basics, Cobb, canvas and wood structure) and `other-media.md`. Material already there is not repeated.

**Tags**

- `[read]` read in the source itself (the source list says whether in full or in part)
- `[secondary]` from an abstract, search snippet or search summary
- `[estimate]` the source itself calls it an estimate

Short keys such as `[Ström 2005]` resolve in the source list, with URLs. "Extraction" notes mark formulas or numbers that came out of the PDF text layer damaged.

---

## A. Capillary imbibition of suspensions

### Vehicle drainage and ink setting

- Offset ink "setting" is the fast separation of solvent from the ink film until it is touch-proof. It is selective: oil, diluent and low-molar-mass binder are absorbed, while pigment and binder stay as a film on top. `[read]` [Ström 2005]
- Absorption is fast for about the first 2 minutes, then slower (attributed to a gel layer and diffusion). At set time (2 min) the ink is about 50% depleted of oil. A break point near 100 s is cited from Schoelkopf. `[read]` [Ström 2005]
- SIMS showed ink pigment staying on top of the coating. `[read]` [Ström 2005]
- In coldset newsprint, mineral oil penetrated deeper than linseed oil or alkyl ester, and separation continued for days (Mattila 2003, as cited). Pigment penetration was negligible (Gregersen 1995, as cited). `[read]` [Ström 2005]
- **Filter-cake model (Xiang–Bousfield):** Darcy flow through a growing cake of ink solids; the pressure drop across the cake lowers the capillary pressure available; uptake goes as √t; with a very permeable cake it reduces to Lucas–Washburn. `[read]` [Ström 2005]
- **Disagreement:** Ström argues a true filter cake is unlikely because the solids-to-binder ratio is well below 1, and proposes a gel phase instead. Diffusion of pigment in binder solution is negligible; oil can be transported back osmotically. `[read]` [Ström 2005]
- Bousfield and Sonn compare three descriptions of setting: thickening, two-phase and filter cake. In the filter-cake version the remaining film gets thinner at constant viscosity; cake and substrate have separate permeabilities. The literature does not make clear which mechanism actually occurs. `[read]` [Bousfield & Sonn 2016]

### Water-based inks on paper

- Pigment inkjet inks are described as coagulating into a filter cake on the surface. `[secondary]` (search summary attributed to Soucemarianadin; source not opened)
- Uncoated inkjet paper does not necessarily hold pigment on top: aqueous pigment ink reached average depths of 43–69 µm in handsheets. `[read]` [Li et al. 2015]
- UV-curable ink under a press reached 24.07 µm average pigment depth in uncoated paper, against 9.72 µm (kaolin coat) and 16.10 µm (CaCO₃ coat); pigment adhered to fiber surfaces inside the sheet. `[read]` [Li & He 2011]
- Dye inkjet drops on commercial papers: none of the systems penetrated in agreement with Lucas–Washburn. Reasons given: sharp fiber edges, tortuosity, trapped air in dead-end pores, breakdown of supply, fiber swelling. `[read]` [Oliver 1981]
- Water into uncoated paper showed two regimes (capillary, then diffusion/wetting). The fitted contact angle started near 90° and then fell; water moved along pore walls leaving pores partly unfilled. `[read]` [Yang et al. 2013]

### Suspensions in capillaries

- Concentrated suspensions imbibing into capillaries keep Washburn (√t) behavior, but with a smaller prefactor than an effective-viscosity prediction, attributed to axial variation of volume fraction from shear-induced migration. `[secondary]` [Holloway et al. 2011]
- Emulsion in a microchannel with droplet diameter near the channel height (d/h = 1.2): droplets lag the average flow and a droplet-free region forms behind the meniscus. At d/h = 0.65 droplets run ahead and pile up near the meniscus. (Droplets, not solid particles.) `[read]` [Norouzi Darabad et al. 2021]
- In nylon membranes, higher iron-oxide nanoparticle concentration gave deeper particle penetration but slower imbibition (NMR and SEM). `[secondary]` [TU/e study]

### Chromatographic separation: dyes versus pigments

- Dye fronts lag the water front in paper. The retardation factor Rf (dye travel over water travel) depends on initial concentration, adsorption and desorption rates, and sorption capacity; it differed by an order of magnitude between an anionic and a cationic dye. The paper was loaded with CaCl₂, which precipitated the anionic dye. `[read]` [Venditti et al. 2021]
- Adsorption timescales for dyes on cellulose are typically 5–100 min; sorption capacities 0.5–100 mg/g. `[read]` [Venditti et al. 2021]
- Offset-ink oils separate inside a pigment coating: the more polar linseed oil is held back relative to mineral oil, in proportion to pigment surface area within a family of similar pigments. `[read]` [Rousu et al. 2001]
- Nothing found: a measurement of pigment particles and vehicle running side by side in a paper chromatogram. Query tried: "dye pigment separation paper chromatography pigment particles remain at origin colloidal suspension imbibition".

### Oil paint and oil-based ink

- The fastest-absorbing fraction is the oil; surface tension over viscosity ratios quoted for ink oils: rapeseed 0.54, linseed 0.75, aromatic mineral 1.94, TOFA ester 3.93, low-aromatic mineral 4.73 m/s. `[read]` [Ström 2005]
- Color-field paintings in oil on unsized, unprimed canvas "often show a discoloured halo around the paint on the exposed canvas, which is caused by the oil medium spreading". Size "isolates and protects the absorbent support" from acidic components of the oil medium. `[read]` [CCI]
- Nothing found: measured rate or radius of an oil halo on paper or canvas. Query tried: "oil halo around oil paint unsized paper canvas oil migration".

---

## B. Filtration regimes

### Regimes

- Pores in a paper sheet either take the whole suspension or separate the aqueous phase from the solids, depending on pore size against pigment or aggregate size, and on pressure. `[read]` [Engström 2005]
- **Straining (size exclusion):** particle too large for a throat. **Deep-bed (depth) filtration:** particle passes throats but contacts and sticks to collector surfaces. **Cake filtration:** particles accumulate at the face and later flow passes through the deposit. In micromodels a cake formed at the inlet in the straining cases. `[read]` [Auset & Keller 2006]

### Size-ratio rules

| Criterion | Behavior | Source |
|---|---|---|
| throat/colloid < 1.8 | straining dominates | [Auset & Keller 2006] `[read]` |
| throat/colloid 1.8–2.5 | straining plus interception/attachment | same |
| throat/colloid > 2.5 | interception/attachment only; classical filtration theory works | same |
| colloid ≥ 5% of grain diameter | straining may occur (older rule: Sakthivadivel 1969 and others) | cited in [Auset & Keller 2006] |
| colloid/median grain > 0.005 | straining observed (Bradford) | cited in [Auset & Keller 2006] |
| grain/particle below about 120.5 (Xu 2006) or 200 (Bradford 2004) | mechanical blockage matters | cited in [Ikni et al. 2013] `[read]` |
| bridging particles about 1/3 of throat size, ≥ 5% by volume (Abrams 1977) | bridging and cake onset (drilling fluids) | `[secondary]`, source not opened |
| D90 = largest throat, D75 < 2/3 of it (Vickers) | bridging design rule (drilling fluids) | `[secondary]` |

- A "1/7" rule: nothing found. Query tried: "particle to pore size ratio 1/3 1/7 filtration rule cake bridging".
- Micromodel data (throats 7–9 µm, porosity 0.38): retention over the first 50 pore volumes was 95% and 99% for 5 and 7 µm colloids, 51% for 4 µm, 6% for 3 µm. Straining happened within the first 1–2 throats, attachment over the first 6–10, and straining did not depend on flow rate. `[read]` [Auset & Keller 2006]
- In broad particle mixtures, larger particles blocking openings increased straining of smaller ones. `[read]` [Ikni et al. 2013]
- A broadly graded sand (narrower pores) filtered more; retention kinetics fell with increasing flow velocity. `[read]` [Ikni et al. 2013]

### Colloid filtration theory (clean bed)

- Removal rate: k_f = [3(1−θ)^(1/3) / (2 d_c)] · v · η, with θ water content, d_c collector diameter, v pore velocity, η collector efficiency. At steady state with no dispersion or detachment, ln(C/C₀) = −(k_f/v)·x. (Exponent read from a broken layout.) `[read]` [Johnson et al. 2007]
- Transport equation: ∂(Cθ)/∂t = −v θ ∂C/∂x + D θ ∂²C/∂x² − k_f C θ + k_r C_s ρ_b. (Reassembled from extraction; C aqueous concentration, C_s retained concentration, D dispersion coefficient, k_r reverse rate, ρ_b bulk density.) `[read]` [Johnson et al. 2007]
- Filtration coefficient λ = K_dep / U_p (deposition rate coefficient over pore velocity). `[read]` [Ikni et al. 2013]
- Tufenkji–Elimelech single-collector efficiency, terms in order diffusion, interception, gravity (as given in [Auset & Keller 2006] `[read]`):

  η = 2.4 A_S^(1/3) N_R^(−0.081) N_Pe^(−0.715) N_vdW^(0.052) + 0.55 A_S N_R^(1.675) N_A^(0.125) + 0.22 N_R^(−0.24) N_G^(1.11) N_vdW^(0.053)

  N_R = d_p/d_g; N_Pe = U d_g/D∞; N_vdW = A/(kT); N_A = A/(12πμ a_p² U); N_G = (2/9) a_p² (ρ_p−ρ_f) g/(μU); A_S = 2(1−γ⁵)/(2−3γ+3γ⁵−2γ⁶); γ = (1−porosity)^(1/3). d_p particle diameter, a_p particle radius, d_g grain diameter, U approach velocity, A Hamaker constant, μ viscosity.

### Attachment and clogging

- The theory works when there is no electrostatic repulsion between particle and surface, and fails with an energy barrier. Particles are then retained by wedging at grain contacts or in secondary energy minima. `[read]` [Johnson et al. 2007]
- Higher ionic strength increased attachment; surface roughness raised collision efficiency 2–3 times. `[read]` [Auset & Keller 2006]
- Numerical simulation (cited) has coating pigment aggregating at pore entrances and clogging them, even where particles are smaller than the pores. `[read]` [Engström 2005]
- Clogging slowed flow in micromodels: 60→27 m/d (5 µm colloids), 60→19 m/d (7 µm). `[read]` [Auset & Keller 2006]
- Nothing found: a law for permeability decline versus deposited mass in paper, gesso or canvas. Query tried: "McDowell-Boyer Hunt Sitar ratio cake clogging".

---

## C. Pore structure of artists' supports

### Paper

- Typical paper pore diameter 5–10 µm. Pigment is smaller, so penetration is often assumed, but cross-section studies do not support that. `[read]` [Engström 2005]
- Pores in uncoated paper are spaced about 30 µm apart (fiber width). `[read]` [Parker 1973]
- Lateral permeability of machine-made paper exceeds transverse by about a factor of two, and machine direction exceeds cross direction. `[read]` [Lyne 1993], citing Lindsay
- A washi/xuan model takes porosity 0.5–0.8 (Xuan 0.66–0.80 cited), in-plane/through-plane permeability 1.5–20, thickness 40–200 µm, capillary pressure 2–30 kPa. `[read]` [Ishimoto 2026]
- Commercial unprocessed Xuan: most probable pore diameter 14.29 µm, porosity 75.5% (mercury porosimetry). `[secondary]` [Xuan nanocomposite study] (full page did not load)
- Handsheets (80 g/m²) for inkjet: porosity 9.55% with no PCC, 14.69–15.49% with 25% PCC filler, 11.62% after calendering at 3 MPa. `[read]` [Li et al. 2015]
- Liquid porosimetry with water versus hexadecane isolates swelling: water expands the sheet, mostly by releasing fiber bonds and to a minor degree by fiber swelling. `[read]` [Kettle et al. 1997]
- Ra roughness: uncoated base 539.1 nm, CaCO₃ coat 167.9 nm, kaolin coat 100.3 nm. `[read]` [Li & He 2011]
- Nothing found: pore distribution or permeability for watercolor paper, washi (measured) or cardboard. Queries tried: "Xuan paper washi pore size distribution porosity mercury porosimetry permeability measured pdf"; "Xuan paper OR washi average pore diameter µm porosity mercury porosimetry measured open access heritage science". No cardboard-specific query was run.

### Gesso grounds

- One craquelure study used rabbit-skin glue and chalk at a pigment volume concentration of 92%. `[secondary]` [Smithsonian craquelure study] (full text not accessible)
- A FIB-SEM study of two gessoes exists; the abstract gave no numbers. `[secondary]` [Cambridge MRS abstract]
- Nothing found: porosity, pore size or permeability of chalk-glue or acrylic gesso. Queries tried: "gesso chalk glue ground porosity pore size distribution mercury porosimetry painting ground measurement"; "ground layer porosity mercury intrusion animal glue chalk gesso panel painting water vapour study"; "gesso ground porosity percent pore diameter mercury intrusion chalk animal glue measured µm panel painting study".

### Wood (softwood pits; lumens and vessels are in `surfaces.md`)

- Tracheids are 1.2–7.5 mm long, diameter about 1% of length; more than 90% of softwood volume is longitudinal tracheids. Earlywood has large lumens and thin walls. `[read]` [Therning 2016]
- Bordered pit diameter 6–30 µm (Siau) or 6–20 µm (Hacke); torus 33–50% of pit diameter; aperture about 50% of torus; margo about 0.025–0.5 µm thick. `[read]` [Therning 2016]
- Average margo pore radius in grand fir: 0.12 µm (Petty). Pits can aspirate, the torus sealing against the border. `[read]` [Therning 2016]
- Nothing found: measured penetration of pigment particles into wood. Query tried: "softwood bordered pit membrane opening diameter particle penetration pigment into wood".

### Woven fabric

- Fabric has two pore classes, inter-yarn and inter-fiber. `[read]` [Kostajnšek et al. 2021]
- Thin, light-transmitting cotton woven fabrics, 24 yarns/cm, about 160–166 g/m², 0.33–0.36 mm thick (not artist canvas): porosity 63% (plain) to 69% (basket and rib); inter-yarn pore diameters 120–293 µm (plain), 133–437 µm (rib), 126–469 µm (basket); pores under 0.01 mm² (attributed to inter-fiber, about 62 µm) were 25% of pores by number and 2.3% of area. Air permeability at 100 Pa: 21.8 (plain), 51.5 (basket), 43–44 (rib) cm³/cm²/s. `[read]` [Kostajnšek et al. 2021]
- Nothing found: pore data for primed or unprimed linen or cotton artist canvas. Query tried: "cotton canvas linen fabric pore size distribution inter-yarn intra-yarn pores µm porosimetry".

### Pigment particle sizes

Average particle sizes from [MacEvoy, handprint] `[read]` (aggregates and agglomerates may be 5–50 times larger):

| µm | Pigments |
|---|---|
| 50 | cobalt violet, manganese blue |
| 10 | cobalt green, cobalt turquoise, cerulean, manganese violet, black iron oxides |
| 5 | ultramarine (red shade), viridian, cobalt blue, violet/brown iron oxides, yellow iron oxides |
| 1 | ultramarine (green shade), red iron oxides, cadmium red, cadmium orange, diarylides, pyrroles, naphthols |
| 0.5 | chromium oxide green, cadmium yellow, bismuth yellow, titanium white, transparent iron oxides |
| 0.1 | zinc white, Prussian blue, quinacridones, phthalocyanines |
| 0.05 | carbon black |

- A second page by the same author groups them: over 5 µm coarse, 5–1 medium (including yellow ochre), 1–0.5 fine, under 0.5 very fine. `[read]` [MacEvoy, handprint]
- Offset ink pigments 0.01–0.5 µm. `[read]` [Ström 2005]
- Watercolor pigments about 0.05–0.5 µm. `[read]` [Curtis 1997]
- Colloids in coffee and ink: radius about 100 nm taken as typical. `[read]` [Ishimoto 2026]
- Royal Talens grinds pigments to a maximum of about 25 µm. `[secondary]` [Royal Talens]
- Nothing found: measured sizes for sumi ink carbon or lead white. Query tried: "sumi ink carbon particle size measured dynamic light scattering nikawa ink stick nanometers"; also "pigment particle size table µm ultramarine cadmium ochre".

---

## D. Sizing and priming

### How sizing acts

- Resistance to water requires lowering the surface free energy of the paper. Bare cellulose gives low contact angles because of hydrogen bonding. An internal size needs a hydrophobic group (about C16 or longer) that is dispersed, retained, spread over fiber surfaces and anchored. `[read]` [Hubbe 2006]
- AKD surface sizing raised base-paper contact angle from 88° to 136° (static angle at 5 ms). `[read]` [Stankovská et al. 2014]
- Contact angle of about 85° or more is suggested as needed to markedly reduce capillary penetration. `[secondary]` (search summary of a review of internal sizing)
- A sized sheet took up water solely by fiber sorption, an unsized one by both pore flow and sorption (Bristow, as cited). `[read]` [Engström 2005]
- Handsheets: contact angle 32° (unsized), 95° (AKD 0.1%), 14° (PCC filler), 52° (both); corresponding ink depths 68.6, 59.7, 63.1, 57.7 µm. `[read]` [Li et al. 2015]
- Lower-surface-tension ink defeats sizing. Wetting of repeat drops depends on the moisture already there. `[read]` [Oliver 1981]
- Fifteen copy papers tested with water–isopropanol drops: all but three showed a broad concentration range of patchy penetration, showing uneven sizing. `[read]` [Lyne 1993]
- Water can penetrate a surface whose flat-film contact angle exceeds 90°, because surface pores in a fiber network are generally converging. `[read]` [Lyne 1993]
- Converging and diverging pore shapes can matter more to penetration rate than pore size (five pigment coatings, oil, Bristow). `[read]` [Lyne 1993]

### Holdout

- Surface sizing reduced coating penetration (CMC especially; Adams), but Lepoutre found neither sizing nor pretreatment had an effect. `[read]` [Engström 2005]
- Holding colorant near the surface ("holdout") is a stated aim of sizing for inkjet. `[read]` [Hubbe 2006]
- Under pressure (0.5 atm) hydrophobicity still influenced water uptake, though surface tension did not. `[read]` [Eklund 1989]
- Moisture content raises zero-pressure water transport in hydrophilic paper and lowers it in hydrophobic paper; negligible under pressure. `[read]` [Eklund 1989]

### Swelling: why water and oil differ

- Mineral oil uptake agrees with Lucas–Washburn; water does not, because of fiber sorption and swelling. `[read]` [Engström 2005]
- 4 g/m² of water entered the pore system within 20 µs and took 3 s to move into fibers (Ketoja, as cited); roughening was already seen at 56 ms dwell. `[read]` [Engström 2005]
- Water penetrates amorphous regions of the fiber wall and swells them; swelling is mainly radial (length changes about one thirtieth as much as cross-section). Hexadecane is used as the non-swelling comparison. `[read]` [Lyne 1993]

### Gelatin, starch, alum-rosin, rabbit-skin glue, dosa, acrylic size

- Nothing found with contact angle, penetration rate or depth for gelatin, alum-rosin (alone), rabbit-skin glue, dosa or acrylic size. Queries tried: "gelatin sizing paper contact angle water absorption time penetration depth conservation study"; "paper sizing gelatin AKD contact angle water penetration depth measured comparison unsized sized handmade paper conservation study open access". One conservation paper on gels and gelatin, alum-rosin and AKD sized papers reports color, pH and conductivity, not penetration. `[read]` [Muratore & Carter 2022]

---

## E. Pressure-driven penetration

### Laws

- **Darcy:** Q/A = K ΔP/(η l), valid until a filter cake forms. `[read]` [Engström 2005]
- **Lucas–Washburn with external pressure:** h = √[(r²/4η)(2γcosθ/r + ΔP) t]. `[read]` [Engström 2005]
- At high external pressure, uptake goes as √t and is set by viscosity and pore structure. At zero pressure it was linear in time. At 0.5 atm surface tension had no influence and viscosity did; at 0 atm viscosity had none. `[read]` [Eklund 1989]
- Factors left out of the simple law: dynamic capillary pressure, air counter-pressure, network expansion, vapor transport, external pressure. `[read]` [Eklund 1989]
- Compression shrinks the apparent pore radius. `[read]` [Eklund 1989] Compressing paper lowers permeability strongly nonlinearly. `[read]` [Lyne 1993]
- Darcy's law cannot describe printing paper with a single permeability because it is anisotropic. `[read]` [Lyne 1993]
- Polymer solutions penetrate less at high pressure than extrapolation from low pressure predicts (polyacrylamide, woven fabric). `[read]` [Lyne 1993], citing Miller

### Printing nips

- **Darcy rolling-nip model:** penetration B satisfies B² ≈ 2kL/(E η u), with k permeability, L line load, E porosity, η viscosity, u speed. (Reconstructed from a garbled equation; treat the form as uncertain.) `[read]` [Parker 1973]
- **Walker–Fetsko ink transfer:** Y = A(X)·[b·B(X) + f·(X − b·B(X))], A = 1−e^(−kX), B = 1−e^(−X/b). X ink on plate, Y transferred, b immobilized by the paper, f split fraction, k smoothness. `[read]` [Mangin & Geoffroy 1989]
- The immobilized amount b hardly changes with η·u although Darcy predicts a factor of six; f changed from 0.116 to 0.522 (Karttunen, as cited). `[read]` [Parker 1973]
- During impression some ink is forced unchanged into the larger pores; afterwards vehicle drains into smaller pores and leaves large pores open. Uncoated letterpress/offset ink film thickness is similar to mean pore diameter. `[read]` [Parker 1973]
- Ink that penetrates as a whole carries pigment and contributes to print-through. Platen tests down to 0.01 s dwell behaved as laminar flow (Hsu 1963; pressure value garbled in extraction). `[read]` [Parker 1973]
- Printing tests: 1.79–4.4 MPa, 1–5 m/s, nip dwell 0.8–4 ms. Newsprint ink penetration is usually 20 µm or more (discussion remark by Mangin). `[read]` [Mangin & Geoffroy 1989]
- Newsprint pigment penetration measured optically: 5–9 g/m² depth equivalent at 2 g/m² ink, over more than 40 papers. Vehicle tends toward nearly even distribution through the sheet. Print-through splits as PT = show-through + pigment penetration + vehicle separation. `[read]` [Larsson & Trollsås 1973]
- Coldset pigment penetration ≤ 5 µm in all samples, less with more fines (Eriksen & Gregersen). `[secondary]` (source not accessible) This and the 20 µm figure above do not agree.
- IGT test print at 625 N, 0.2 m/s: depths in section A. `[read]` [Li & He 2011]

### Blade and knife coating

- At 1000 m/min: about 3 ms in the applicator nip and 0.035 ms under the blade tip; about 100 kPa at the applicator, 1000 kPa at the blade tip, 400 kPa in a metering size-press nip. `[read]` [Engström 2005]
- Lepoutre found migration into the base sheet insignificant. `[read]` [Engström 2005]
- Long-chain polymers are added to inks and coating colors to increase resistance to pressure penetration. `[read]` [Lyne 1993]
- Screen printing: higher squeegee pressure deepens dye-paste penetration into cloth and leaves less on the face. `[secondary]` (search summary of patents)

### Baren, knife and brush on artists' supports

- Baren pigment depth of "about one-half the thickness" is already in `other-media.md`/`surfaces.md`; baren pressure was not found there.
- Palette knives are said to push paint into the canvas weave, and also said to skim the surface; neither claim has measurements. `[secondary]` (art-instruction pages)
- Nothing found: pressures, depths or times for a baren, painting knife or stiff brush. Query tried: "palette knife OR brush pressure forcing paint into canvas weave measured force pressure penetration study painting application".

---

## F. Lateral spread inside the sheet

- Drops spread on the surface first; lateral spreading then diminishes quickly as bulk capillary forces take over. Also seen: spreading under the surface with re-emergence ahead of the drop, channeling along single fibers, and spreading after drying. `[read]` [Oliver 1981]
- Uncoated paper spreads anisotropically (machine versus cross direction); coated paper spreads circularly. Effective pore size ranks r_MD < r_CD << r_thickness. `[read]` [Oliver 1981]
- Liquids impressed into paper tend to spread into an ellipse along the machine direction. `[read]` [Lyne 1993]
- Infiltration of drops (100–600 pL) into isotropic controlled-pore glass scaled with exponent 0.7, not 0.5, because of the combined radial and normal front. `[read]` [Oko et al. 2013]
- Moisture front versus dye front in drying paper: at low moisture permeability is much smaller, so fronts travel less before drying finishes. Inkjet-deposited lines: wet width ∝ ṁ^0.81; dye width ∝ ṁ^0.59 (anionic) and ṁ^0.81 (cationic), ṁ being mass deposition rate. Strike-through visibility coincided with the limit where ink fills the thickness. `[read]` [Venditti et al. 2021]
- Maximum holding capacity of that 104 µm paper: about 94 g/m². `[read]` [Venditti et al. 2021]
- Intercolor bleed of inkjet drops increases with initial spot radius and surface tension and decreases with viscosity; an exponent of 0.34 led the authors to say it may not be modeled as Fickian diffusion. `[read]` [Carreira et al. 1996]
- A particle-laden drop on permeable paper can form a deposit ring inside the wet area: liquid enters mostly near the contact line, carries particles there, and the water front runs on beyond. `[read]` [Ishimoto 2026] (simulation and one table-top test with calligraphy ink on washi)
- Smaller pigment particles are more prone to backruns; dispersant makes pigment diffuse aggressively wet-in-wet. `[read]` [MacEvoy, handprint]
- Nothing found: measured wicking distance versus time for artists' inks along and across fibers, or diffusion coefficients of pigment versus dye in wet paper. Queries tried: "inkjet feathering wicking along fibers anisotropic spreading paper fiber orientation wicking distance time measurement open access"; "paper wet-on-wet moisture content effect on ink spreading diffusion of dye vs pigment".

---

## G. Staining versus lifting

- Smaller pigment particles give higher tinting strength and are "more staining, because the smaller pigment particles more easily penetrate into the spaces between paper fibers". `[read]` [MacEvoy, handprint]
- Also said there: wetting agents cause staining, especially on absorbent papers; humectants may increase it; much gum arabic holds paint on the surface; heavier surface and internal sizing seals fibers; coarser pigments reduce staining. Dyes dissolve as molecules. `[read]` [MacEvoy, handprint]
- Settling depends on both specific gravity and size; listed specific gravities include phthalo blue 1.6, carbon black 1.8, ultramarine 2.3, titanium white 4.0, cadmium reds 5.0. `[read]` [MacEvoy, handprint]
- A ranked "Residual-Color Index" measured on filter paper: under 30% non-staining, 30–55 low, 55–75 medium, over 75% high. `[secondary]` [Natural Pigments] (page refused automated access)
- Model parameters per pigment, density ρ, staining power ω, granularity γ, from [Curtis 1997] `[read]` (column assignment recovered from extraction; check against the paper's table):

| Pigment | ρ | ω | γ |
|---|---|---|---|
| Quinacridone Rose | 0.02 | 5.5 | 0.81 |
| Indian Red | 0.05 | 7.0 | 0.40 |
| Cadmium Yellow | 0.05 | 3.4 | 0.81 |
| Hooker's Green | 0.09 | 1.0 | 0.41 |
| Cerulean Blue | 0.01 | 1.0 | 0.31 |
| Burnt Umber | 0.09 | 9.3 | 0.90 |
| Cadmium Red | 0.02 | 1.0 | 0.63 |
| Brilliant Orange | 0.01 | 1.0 | 0.14 |
| Hansa Yellow | 0.06 | 1.0 | 0.08 |
| Phthalo Green | 0.02 | 1.0 | 0.12 |
| French Ultramarine | 0.01 | 3.1 | 0.91 |
| Interference Lilac | 0.06 | 1.0 | 0.08 |

- Nothing found: a study that measures lifting against particle size under controlled conditions. Query tried: "watercolor pigment staining lifting particle size ranked measurements handprint staining test".

---

## H. Simulation and computer-graphics models

### Curtis et al. 1997, watercolor `[read]`

- **State:** pigment in water (g) and deposited (d) per pigment per cell; paper height h; water velocity and capillary saturation.
- **Rules:** g is advected to neighbors by outflow. Transfer per step: δ_down = g(1 − hγ)ρ; δ_up = d(1 + (h − 1)γ)ρ/ω; d += δ_down − δ_up; g += δ_up − δ_down (clamped so d and g stay ≤ 1).
- **Parameters:** ρ, ω, γ (table in G).
- **Limits:** backruns and wet-in-wet are handled as separate processes; the capillary layer carries only water. "Pigments can penetrate into the paper, but once in the paper they tend not to migrate far."

### Lenaerts et al., porous flow in SPH `[read]` (thesis chapter)

- **State:** porous particles with porosity φ, saturation S = m_p/(ρφV), scalar permeability K, absorbed fluid mass.
- **Rules:** capillary pressure P_c = k_c(1 − S)^α, 0 < α < 1; pore pressure P_p = k_p S((ρ/ρ₀)^γ − 1); pore velocity v_p = −(K/(φμ))(∇P_p − ∇P_c − ρg); mass diffuses between neighboring porous particles along v_p, weighted by S^β; explicit Euler; fluid particles are deleted on absorption and created on emission.
- **Parameters used:** k_c = 15,000 Pa; permeabilities 1e−12 and 2e−15 m²; cloth porosity 70%.
- **Limits:** no particle or pigment transport. The 2008 journal paper (doi 10.1145/1360612.1360648) was not accessed.
- A follow-up on sand and water also has no solute or particle transport. `[read]` [Lenaerts & Dutré 2009]

### Venditti et al. 2021, dye in paper `[read]`

- **State:** water in pores Θ_w and in fibers Θ_f (dual porosity), dye in pore water c, in fiber water c_f, adsorbed C_ad, temperature.
- **Rules:** Darcy flow ∂Θ_w/∂t − (ρ_w/μ_w)∇·(t_p K_w ∇p_w) = −j_ev − exchange; advection–diffusion for dye; Langmuir kinetics s_ad = k_ad c (1 − C_ad/C_∞) − k_de c_ref C_ad/C_∞; viscosity rising exponentially with concentration.
- **Base values:** k_ad 1e−4 and k_de 1e−6 m³/(kg·s); C_∞ 1 mg/g.
- **Limits:** in-plane only (thickness assumed already equilibrated); dissolved dye, not particles; adsorption reversible.

### Ishimoto 2026, particle drop on a porous sheet `[read]` (preprint)

- **State:** drop height h, sheet saturation S ∈ [0,1], particle concentration in drop c_d and sheet c_p, deposited density σ.
- **Rules:** thin-film drop coupled to 2D Richards flow φh_p ∂S/∂t = ∇·((h_p K∥/μ) k_r(S)∇p_p) + j, k_r = S^m; injection j = Λ[p_f − p_p]₊ under the drop, Λ = αK⊥/(μh_p), α = π²/4; advection–diffusion of particles; irreversible deposition ∂σ/∂t = k_a c_p.
- **Finding:** center-to-edge deposit contrast follows (1 − e^(−κ))/κ, κ = k_a t_d.
- **Limits:** dilute, passive particles; no size effect, filtering or pore clogging; deposition never reverses; thickness-averaged.

### Others

- Lattice Boltzmann simulation of ink particles in paper on confocal and X-ray geometries; one test series matched experiments, another did not. `[secondary]` [JYU thesis 2012]
- Pore-network model of droplet penetration into coatings. `[secondary]` [Transport in Porous Media 2018]
- Bosanquet fits to water uptake in paper. `[read]` [Yang et al. 2013]
- Nothing found: a model in which particle size against pore size decides straining or passage in a paper fiber network, in a form read directly. Query tried: "lattice Boltzmann particle deposition porous fibrous paper inkjet pigment penetration simulation pore network coating consolidation".

---

## Formulas

| Name | Formula | Symbols | Validity | Source |
|---|---|---|---|---|
| Lucas–Washburn | h = √(rγcosθ t/(2η)) | r pore radius, γ surface tension, θ contact angle, η viscosity | capillary only, no swelling | [Engström 2005] |
| LW with pressure | h = √[(r²/4η)(2γcosθ/r + ΔP) t] | ΔP external pressure | idealized capillary | [Engström 2005] |
| Darcy | Q/A = KΔP/(ηl) | K permeability, l thickness | before a filter cake forms | [Engström 2005] |
| Kozeny–Carman | K = d_eff² Φ³/(36κ(1−Φ)²), κ ≈ 5 | d_eff particle diameter, Φ porosity | packed beds; poor for machine paper [Lyne 1993] (formula garbled in both extractions) | [Engström 2005] |
| Nip penetration | B² ≈ 2kL/(Eηu) | see E | rolling nip; reconstructed from garble | [Parker 1973] |
| Walker–Fetsko | Y = A[bB + f(X − bB)] | see E | empirical ink transfer | [Mangin & Geoffroy 1989] |
| Clean-bed removal | k_f = 3(1−θ)^(1/3) vη/(2d_c) | see B | no repulsive barrier | [Johnson et al. 2007] |
| Log-linear profile | ln(C/C₀) = −(k_f/v)x | x distance | steady state, no detachment | [Johnson et al. 2007] |
| Filtration coefficient | λ = K_dep/U_p | K_dep deposition rate, U_p pore velocity | first-order deposition | [Ikni et al. 2013] |
| Collector efficiency | see B | see B | Tufenkji–Elimelech correlation | [Auset & Keller 2006] |
| Capillary pressure (SPH) | P_c = k_c(1−S)^α | S saturation | graphics model | [Lenaerts thesis] |
| Pigment transfer | δ_down = g(1−hγ)ρ; δ_up = d(1+(h−1)γ)ρ/ω | see H | graphics model | [Curtis 1997] |
| Dye adsorption | s_ad = k_ad c(1−C_ad/C_∞) − k_de c_ref C_ad/C_∞ | see H | reversible Langmuir | [Venditti et al. 2021] |
| Particle deposition | ∂σ/∂t = k_a c_p | σ deposit | irreversible, dilute | [Ishimoto 2026] |
| Retardation factor | R_f = (R_c,max − R₀)/(R_w,max − R₀) | colorant, water and drop radii | drop or line tests | [Venditti et al. 2021] |

## Measured and quoted quantities

| Material | Quantity | Value | Units | Source |
|---|---|---|---|---|
| Offset coating | composition pigment / latex / void | about 60 / 15 / 25 | vol% | [Ström 2005] |
| Offset ink film | thickness | about 1 (1 g/m²) | µm wet | [Ström 2005] |
| Offset ink | pigment plus filler | 15–22 | % | [Ström 2005] |
| Offset ink on coated paper | oil depleted at 2 min | about 50 | % | [Ström 2005] |
| Handsheet, unsized / AKD / PCC / both / calendered | pigment ink depth | 68.62 / 59.68 / 63.06 / 57.68 / 43.25 | µm | [Li et al. 2015] |
| Same | contact angle (first four) | 32 / 95 / 14 / 52 | ° | [Li et al. 2015] |
| Uncoated / CaCO₃ / kaolin paper | UV ink pigment depth | 24.07 / 16.10 / 9.72 | µm | [Li & He 2011] |
| Newsprint | pigment penetration depth | 5–9 | g/m² | [Larsson & Trollsås 1973] |
| Newsprint | ink penetration (remark) | ≥ 20 usually | µm | [Mangin & Geoffroy 1989] |
| Coldset print | pigment penetration | ≤ 5 `[secondary]` | µm | Eriksen & Gregersen |
| Paper | typical pore diameter | 5–10 | µm | [Engström 2005] |
| Xuan, unprocessed | modal pore diameter; porosity | 14.29; 75.5 `[secondary]` | µm; % | [Xuan nanocomposite study] |
| Paper coating | applicator / blade / size-press pressure | 100 / 1000 / 400 | kPa | [Engström 2005] |
| Paper coating | applicator / blade dwell | about 3 / 0.035 | ms | [Engström 2005] |
| Press | pressure; dwell | 1.79–4.4; 0.8–4 | MPa; ms | [Mangin & Geoffroy 1989] |
| Paper | water into pores / into fibers (4 g/m²) | 20 µs / 3 s | time | [Engström 2005] |
| Base paper, AKD sized | contact angle before / after | 88 / 136 | ° | [Stankovská et al. 2014] |
| Margo, grand fir | mean pore radius | 0.12 | µm | [Therning 2016] |
| Conifer | pit diameter | 6–30 | µm | [Therning 2016] |
| Cotton plain weave (thin) | inter-yarn pore diameter; porosity | 120–293; 63 | µm; % | [Kostajnšek et al. 2021] |
| Micromodel | retention, 3 / 4 / 5 / 7 µm colloids | 6 / 51 / 95 / 99 | % | [Auset & Keller 2006] |
| Dye on cellulose | adsorption timescale | 5–100 | min | [Venditti et al. 2021] |
| Inkjet paper, 104 µm | maximum holding capacity | about 94 | g/m² | [Venditti et al. 2021] |

## Glossary

- **Vehicle:** the liquid carrier of an ink or paint (water, oil, solvent, with dissolved binder).
- **Ink setting:** loss of enough vehicle into the substrate that the film becomes touch-proof.
- **Filter cake:** layer of particles left at a porous face as liquid passes through.
- **Straining:** capture because a particle cannot fit through a pore throat.
- **Deep-bed (depth) filtration:** capture on internal surfaces of particles small enough to pass.
- **Attachment:** sticking by surface forces (van der Waals, electrostatic; DLVO theory).
- **Collector:** grain or fiber that particles deposit on.
- **Throat:** narrowest passage between pores.
- **Permeability:** ease of pressure-driven flow through a porous medium (Darcy's K).
- **Holdout:** keeping ink, coating or colorant at the surface.
- **Size:** agent reducing paper or canvas absorbency.
- **Strike-through / print-through:** visibility from the back; show-through is the purely optical part.
- **Imbibition:** spontaneous capillary uptake.
- **Lumen, pit, margo, torus:** wood cell cavity; opening between cells; the pit membrane's porous rim and solid center.

## Sources

### Read in full

- [Ström 2005] G. Ström, "Interaction between offset ink and coated paper – a review", 13th Fundamental Research Symposium, 1101–1137. https://bioresources.cnr.ncsu.edu/wp-content/uploads/2020/07/2005.2.1101.pdf
- [Oliver 1981] J. F. Oliver, "New insights into structural properties of paper used in new marking technologies". https://bioresources.cnr.ncsu.edu/wp-content/uploads/2022/01/1981.2.851.pdf
- [Li & He 2011] BioResources 6(3):2690. https://bioresources.cnr.ncsu.edu/BioRes_06/BioRes_06_3_2690_Li_He_Char_Ink_Pentrat_Dist_Topogr_Confocal_LSM_1362.pdf
- [Li et al. 2015] BioResources 10(4):8135. https://bioresources.cnr.ncsu.edu/BioRes_10/BioRes_10_4_8135_Ink_Penetration_Uncoated_Inkjet_Paper_7740.pdf
- [Curtis 1997] Curtis et al., "Computer-generated watercolor", SIGGRAPH 97. https://grail.cs.washington.edu/projects/watercolor/paper_small.pdf
- [Auset & Keller 2006] Water Resources Research 42, W12S02. https://www.physics.purdue.edu/rockphys/docs/publications/micro-model/Keller2006Colloid.pdf
- [Lenaerts & Dutré 2009] "Mixing fluids and granular materials", Computer Graphics Forum 28(2). https://lirias.kuleuven.be/retrieve/58368

### Read in part

- [Engström 2005] "Interactions between coating colour and base sheet in pigment coating". https://bioresources.cnr.ncsu.edu/wp-content/uploads/2020/07/2005.2.1011.pdf
- [Eklund 1989] "Review of surface application". https://bioresources.cnr.ncsu.edu/wp-content/uploads/2020/02/1989.2.833.pdf
- [Parker 1973] "Fundamental paper properties in relation to printability". https://bioresources.cnr.ncsu.edu/wp-content/uploads/2022/03/1973.2.517.pdf
- [Larsson & Trollsås 1973] "Print-through as an ink/paper interaction effect in newsprint". https://bioresources.cnr.ncsu.edu/wp-content/uploads/2022/03/1973.2.600.pdf
- [Mangin & Geoffroy 1989] "Printing roughness and compressibility". https://bioresources.cnr.ncsu.edu/wp-content/uploads/2020/02/1989.2.951.pdf
- [Lyne 1993] "On the interaction of liquids with paper under dynamic conditions". https://bioresources.cnr.ncsu.edu/wp-content/uploads/2020/03/1993.2.885.pdf
- [Kettle et al. 1997] "Investigation of the pore structure of paper by novel porosimetric techniques". https://doi.org/10.15376/frc.1997.2.1355
- [Rousu et al. 2001] "Influence of coating pigment chemistry and morphology on the chromatographic separation of offset ink constituents". https://doi.org/10.15376/frc.2001.2.1115
- [Yang et al. 2013] "Detailed insights to liquid absorption and liquid-paper interaction". https://bioresources.cnr.ncsu.edu/wp-content/uploads/2019/04/2013.2.585.pdf
- [Oko et al. 2013] "Infiltration and dimensional scaling of inkjet droplets on thick isotropic porous materials". https://bioresources.cnr.ncsu.edu/wp-content/uploads/2019/04/2013.2.619.pdf
- [Bousfield & Sonn 2016] "Updated understanding of print gloss", TAGA. https://library-files.taga.org/2016-proceedings/T20160253.pdf
- [Venditti et al. 2021] "Chromatographic effects in inkjet printing", Langmuir 37:11726. https://doi.org/10.1021/acs.langmuir.1c01624
- [Ishimoto 2026] "Imbibition-driven ring formation", preprint. https://arxiv.org/abs/2612.10033
- [Norouzi Darabad et al. 2021] "Capillary imbibition of monodisperse emulsions in confined microfluidic channels". https://arxiv.org/abs/2102.02774
- [Johnson et al. 2007] Water Resources Research 43, W12S13. https://wpjohnsongroup.utah.edu/pdf/colloid_nanoparticle_transport/JohnsonetalWRR2007.pdf
- [Ikni et al. 2013] Comptes Rendus Geoscience 345:392. https://comptes-rendus.academie-sciences.fr/geoscience/item/10.1016/j.crte.2013.09.001.pdf
- [Lenaerts thesis] T. Lenaerts, PhD thesis, KU Leuven, 2009. https://graphics.cs.kuleuven.be/publications/LenaertsPhD/LenaertsPhD_paper.pdf
- [Therning 2016] MSc thesis, Chalmers, diffusion in conifer bordered pits. https://publications.lib.chalmers.se/records/fulltext/238753/238753.pdf
- [Kostajnšek et al. 2021] Polymers 13:408. https://mdpi.com/2073-4360/13/3/408
- [Hubbe 2006] "Paper's resistance to wetting", BioResources 2(1):106. https://bioresources.cnr.ncsu.edu/BioRes_02/BioRes_02_1_106_145_Hubbe_Sizing_of_Paper_Review.pdf
- [Stankovská et al. 2014] Wood Research 59(1):67. https://www.woodresearch.sk/wr/201401/06.pdf
- [Carreira et al. 1996] "The effect of drying rate on inter-color bleed", IS&T. https://www.imaging.org/common/uploaded%20files/pdfs/Papers/1996/RP-0-66/2164.pdf
- [Muratore & Carter 2022] AIC Book and Paper Group Annual 41:85.
- [MacEvoy, handprint] https://www.handprint.com/HP/WCL/pigmt3.html and https://www.handprint.com/HP/WCL/pigmt1.html
- [CCI] Canadian Conservation Institute, "Know your paintings: deterioration". https://www.canada.ca/en/conservation-institute/services/conservation-preservation-publications/canadian-conservation-institute-notes/know-your-paintings-deterioration.html

### Abstract, snippet or search summary only

- [Holloway et al. 2011] "Imbibition of concentrated suspensions in capillaries", Physics of Fluids 23:081701. https://collaborate.princeton.edu/en/publications/imbibition-of-concentrated-suspensions-in-capillaries/
- [TU/e study] particle concentration and penetration depth. https://research.tue.nl/en/publications/increasing-particle-concentration-enhances-particle-penetration-d/
- [Xuan nanocomposite study] https://pmc.ncbi.nlm.nih.gov/articles/PMC9076287/
- [Smithsonian craquelure study] https://repository.si.edu/server/api/core/bitstreams/16c8f7c3-9406-4337-be41-268f15c99ca2/content
- [Cambridge MRS abstract] fine pore structure of two gessoes by FIB-SEM. https://www.cambridge.org/core/journals/mrs-online-proceedings-library-archive/article/abs/fine-pore-structure-characterization-in-two-gessoes-using-focused-ion-bean-scanning/B9FCBD6A55C3D43BBD44AAAD43BE0E42
- [JYU thesis 2012] https://jyx.jyu.fi/jyx/Record/jyx_123456789_40411
- [Transport in Porous Media 2018] https://link.springer.com/article/10.1007/s11242-018-1116-0
- [Royal Talens] https://www.royaltalens.com/blogs/watercolour-paint/differences-in-drying-of-watercolour-colours
- [Natural Pigments] https://www.naturalpigments.com/artist-materials/watercolor-staining

### Wanted but not accessible

- Lenaerts, Adams, Dutré, "Porous flow in particle-based fluid simulations", ACM TOG 2008. https://doi.org/10.1145/1360612.1360648
- Appita 2010 paper reporting Eriksen & Gregersen. https://estudogeral.uc.pt/bitstream/10316/15556/1/PJF%20-%20Appita%20-%202010.pdf
- Koivula thesis. https://www.doria.fi/bitstream/10024/73907/2/koivula_hanna.pdf
- Bradford et al. papers on straining (USDA ARS copies refused automated access).

## Gaps remaining

1. **Gesso:** no porosity, pore size or permeability for chalk-glue or acrylic grounds.
2. **Artist canvas:** no inter- and intra-yarn pore data for linen or cotton canvas, raw, sized or primed.
3. **Watercolor paper, washi, cardboard:** no measured permeability; washi and watercolor pore distributions missing; Xuan figure is secondary only.
4. **Traditional and artists' sizes:** nothing quantitative for gelatin, rabbit-skin glue, dosa, acrylic size.
5. **Hand pressure:** nothing on baren, knife or brush pressures, depths or times.
6. **Particle sizes:** sumi carbon and lead white not found; handprint values are nominal averages, without distributions or method.
7. **Suspension imbibition with solid pigment into fibrous media:** no read-in-full measurement of how far particles travel relative to the liquid as a function of size and concentration.
8. **Clogging:** no permeability-decline law for these supports; filtration data here are from sands and micromodels.
9. **Wet-on-wet:** no diffusion coefficients for pigment or dye in wet paper.
10. **Lifting:** no controlled study of lifting or staining against particle size and sizing; the ranked index is secondary.
11. **Oil:** halo extent and rate not quantified.
12. **Conflict:** newsprint pigment penetration depth (≤ 5 µm versus ≥ 20 µm for ink) unresolved; the two may not measure the same thing.
