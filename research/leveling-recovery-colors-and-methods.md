# Leveling of wet oil paint: recovery after shear, colors other than white, and height-map methods

Compiled 2027-01-01. A neutral collection of what the sources say. It fills
three gaps in [yield-stress-and-leveling.md](yield-stress-and-leveling.md) and
does not repeat it. No plan and no recommendations.

## How to read this

- `[read]`: read in the full text.
- `[read, from figure]`: read by eye from a plotted curve on a page image.
  Approximate.
- `[as extracted]`: the text or table was damaged in extraction; the most direct
  reading is given and may be wrong.
- `[abstract]`: abstract only.
- `[secondary: where]`: reported by another source or a search result.
- `[code]`: read in source code. `[project notes]`: from a project's own notes,
  not its code.
- `[arithmetic]`: computed here from the values quoted beside it.
- Conversions are marked "converted": 1 dyne/cm² = 0.1 Pa; 1 poise = 0.1 Pa·s.
- "Maker claim" marks a figure from a company that sells the product or the
  instrument.

No value was cross-checked against a second source. After compilation, these
were re-checked against the saved texts or code and matched: the three
ultramarine yield stresses of Ranquet et al. 2023; the two ink recovery times
(619 s, 544 s); the carbon black slopes and exponents of Wei et al. 1993; the
Thermo Fisher V274 table; and claude-paint's `level_band` formulas, band radii,
set time, surface tension and yield mapping. Nothing read from a figure was
re-checked.

## What was read

**End to end**

- Balmforth, Ghadge & Myers 2007 (viscoplastic film fingering)
- Schwartz & Eley 2012 (3D coating flow with thixotropy; 4-page extended abstract)
- Livescu et al. 2004 (1-page conference abstract)
- Thermo Fisher note V291
- claude-paint, `crates/paint/src/surface.rs` (the leveling code)

**In part: full text open, relevant sections read**

- Amari & Watanabe 1981 (creep), 1982 (ink review); Watanabe, Nakane & Amari
  1988; Wei, Fukuyama & Amari 1993. The Japanese papers were read through
  figures, equations, English captions and abstracts, plus part of the text.
- Mahajan & Arulmozhi (offset inks); Kindernay, Panák & Mikula 2001
- Ranquet et al. 2023; Ranquet, KIT dissertation
- Hester & Squire 1997; Eley & Schwartz 2002; Thermo Fisher note V274
- Hewitt & Balmforth (thixotropic gravity currents); Shemilt et al. 2022;
  Jalaal, Stoeber & Balmforth; van der Kolk et al.; Hinton & Hogg 2022
- Carbon black review 2023 and Moolman 2008, by keyword only
- claude-paint `drying.rs` (part) and its notes (by keyword)

**Abstract only**

- Seeler et al. 2017; Cohu & Magnin 1995; Amari & Watanabe 1990; the 2025
  lead-tin yellow emulsion paper; Amari, Oguma & Watanabe 1981 (abstract and
  captions); one leveling paper of unidentified authorship (section 1.11)

---

## Gap 1. Recovery after shearing

No measurement was found of yield stress against time after shear for an
artists' tube oil paint. The closest material with real recovery curves is
carbon black in linseed oil varnish (a printing ink model).

Salvant Plisson et al. 2014 measured the elastic modulus of their oil paints
after waits of 10, 100, 1000 and 10,000 s following a fluidizing step. That
figure was not seen in this pass; it was read afterward from a supplied copy
and its values (about 390 Pa rising to about 1,110 Pa) are in
[yield-stress-and-leveling.md](yield-stress-and-leveling.md), section 1. It is
a modulus, not a yield stress.

### 1.1 Amari & Watanabe 1981: creep after rest, carbon black in linseed oil

T. Amari, K. Watanabe, "Creep Behavior of Carbon Black-Linseed Oil Suspension",
*J. Soc. Rheol. Japan* 9(3), 134 (1981). DOI 10.1678/rheology1973.9.3_134.
Read: two main pages with figures, English abstract and captions.

- Material: 16.5 wt% furnace black (#50, acidic) in No. 4 linseed oil varnish,
  three-roll milled. [read]
- Test: shear, then rest 0 to 720 min, then creep at 731 dyne/cm² (73.1 Pa,
  converted). Compliance falls as rest time rises. [read]
- A rest of only 30 s to 5 min already lowers the short-time compliance
  markedly. [read, from figure]
- Creep viscosity 10 s after loading, by rest time [read, from figure; converted]:

| Rest | Creep viscosity |
|---|---|
| 10 min | about 3.7 kPa·s |
| 30 min | about 11 kPa·s |
| 60 min | about 32 kPa·s |
| 210 min | about 500 kPa·s |

- That is a rise of more than 100 times between 10 and 210 min. [arithmetic]
- Apparent retardation time over the same rests: about 2, 3, 6 and 13 s.
  [read, from figure]
- After about 10³ s of creep all curves converge, whatever the rest: about
  10⁻⁴ s⁻¹, creep viscosity about 3.5 × 10⁴ Pa·s (converted). [read]
- The structure re-forms easily and is broken by a stress as small as
  346 dyne/cm² (34.6 Pa, converted). [read]
- Inconsistency in the source: one caption gives 210 min of rest where the text
  says 12 h. [read]

### 1.2 Watanabe, Nakane & Amari 1988: modulus recovery and a kinetic model

"Time-Dependent Viscoelastic Properties of Carbon Black-Linseed Oil
Suspension", *J. Soc. Rheol. Japan* 16, 15 (1988).
DOI 10.1678/rheology1973.16.1_15. Read: pages 2–6.

- Material: 15 wt% furnace black (#50, 28 nm) in No. 4 linseed varnish, 30 °C.
  Pre-sheared at 6 s⁻¹ for 30 min, then oscillated at 0.628 rad/s. [read]
- At 0.5% strain [read, from figure]:

| Time after shear | G′ |
|---|---|
| start | about 500 Pa |
| 10 min | about 1,100 Pa |
| 100 min | about 2,100 Pa, still rising |

- η′ over the same test: about 400–450 to about 950 Pa·s. [read, from figure]
- After 30 or 60 min of complete rest, G′ starts at about 1,700–1,900 Pa.
  [read, from figure]
- Larger strain stops the recovery. At 1% strain G′ peaks at about 1 h (about
  1,550 Pa) and then falls; at 2% it peaks at about 10 min (about 900–950 Pa).
  [read, from figure]
- In-phase stress peaks at about 17.5 Pa (2% strain) and 16 Pa (1%), described
  as "close to the yield stress of the system". [read; values from figure]
- Kinetics, with Q the degree of network structure (0 to 1) [read]:
  - simple form: dQ/dt = N₀·k_f·(1−Q)²/2 − k_b·Q
  - with a delayed strain breakdown:
    dQ/dt = N₀·k_f·(1−Q)²/2 − k_b·Q − k_t·Q·[1 − exp(−t/λ)]
  - modulus: G = Φ·G₀·N₀·Q
- Constants: formation and breakdown 5 × 10⁻¹⁴ and 1 × 10⁻¹³, *chosen* by the
  authors, units not stated. Fitted [read]:

| Strain | k_t | λ |
|---|---|---|
| 0.5% | 1 × 10⁻⁴ | 8 × 10⁴ s |
| 1% | 1.5 × 10⁻² | 1 × 10⁵ s |
| 2% | 1 × 10⁻¹ | 1 × 10⁵ s |

- For comparison, γ-iron oxide in silicone oil is given a network formation time
  of about 10⁴ s, described as shorter. [read]

### 1.3 Wei, Fukuyama & Amari 1993: stress overshoot against rest time

"Relation between Particle Size and Rheological Properties in Carbon
Black-Linseed Oil Suspensions", *Shikizai* 66(1), 8–13 (1993).
DOI 10.4011/shikizai1937.66.8. Read: pages 2–5.

- Method: shear at 5 s⁻¹ to equilibrium, rest for a time t_s, restart at 5 s⁻¹.
  The overshoot Δσ (peak minus equilibrium stress) measures the structure
  rebuilt. 25 °C, No. 5 linseed varnish. [read]
- **√Δσ is linear in √t_s up to 1800 s, with no plateau.** Slopes at 20 wt%,
  in Pa^½/s^½: 0.431 (15 nm), 0.249 (24 nm), 0.235 (40 nm). Finer particles
  rebuild faster. [read]
- 15 wt%, 40 nm black: peak about 38, 44 and 55 Pa after 60, 600 and 1800 s;
  equilibrium about 31–34 Pa. [read, from figure]
- 20 wt%, 40 nm black: Δσ about 13, 48 and 93 Pa after 60, 600 and 1800 s. These
  do not match the paper's other figure exactly. [read, from figure]
- The peak comes about 1.5 s after restart, whatever the concentration. [read]

### 1.4 Printing inks

**Amari & Watanabe 1982**, "Rheological Properties of Printing Inks", *J. Soc.
Rheol. Japan* 10(4), 147. DOI 10.1678/rheology1973.10.4_147.

- The apparent stress relaxation time after flow stops scales as shear
  rate^−1.2. [read]

**Amari, Oguma & Watanabe 1981**, "Creep Behavior of Printing Ink".
DOI 10.11413/nig1958.20.55.

- Elastic slope 560 Pa; nonlinearity begins at about 70 Pa, close to the Bingham
  yield value (both converted). [abstract, captions]

**Mahajan & Arulmozhi**, "Rheological characterization of offset lithography
inks and their impact on dot gain", *Multidisciplinary Science Journal*.
DOI 10.31893/multiscience.2026343.

- Three model inks in mineral oil with rheology modifiers including fumed
  silica. [read]
- Yield values by Carreau extrapolation: 166.7, 454.0 and 815.9 Pa. [read]
- After 30% strain, then 0.01%: G′ overtakes G″ again after **619 s** (sample 2)
  and **544 s** (sample 3). Sample 1 had not recovered when the test ended. [read]

**Kindernay, Panák & Mikula 2001**, "Rheoviscometry of Offset Inks", *Chem. Pap.*
55(1), 15–22.

- Loop areas only; no recovery times. [read] Yield values are in section 2.6.

### 1.5 Ranquet: oil paints with a little water-based phase

KIT dissertation, "Rheology, Chemistry and Microstructure of Oil and Tempera
Paints". https://publikationen.bibliothek.kit.edu/1000162025/151394380

- For paints that are capillary suspensions, "structural recovery after shear
  happens quickly (within seconds) and thixotropic phenomena are of minor
  relevance". The statement cites another work; no recovery curve is shown in
  the parts read. [read]
- A 3 min wait preceded tests "to ensure structural recovery". Yield values "did
  not vary substantially" with measuring time. [read]

### 1.6 Thermo Fisher V274 and V291: wall paint, primer, lacquer (maker claims)

V274, "Investigating the thixotropic and shear recovery behavior of paints and
coatings". V291, "Investigating shear flow and thixotropic behavior of paints
and coatings".

V274: 20 °C; low stress 8 Pa, then 100 s⁻¹, then 8 Pa again. [read]

| Paint | Viscosity at 8 Pa before | At 100 s⁻¹ | Recovered after 90 s | Casson yield |
|---|---|---|---|---|
| Lacquer | 21.5 Pa·s | 2.4 Pa·s | 98% | 9.2 Pa |
| Wall paint | 431 Pa·s | 1.2 Pa·s | 68% | 15.1 Pa |
| Primer | 4.3 Pa·s | 1.1 Pa·s | 84% | 5.2 Pa |

- The apparent recovery depends on the test: the wall paint recovered quickest
  under a controlled shear rate of 0.1 s⁻¹, and more slowly under controlled
  stress. [read]
- V291, a water-based wall paint: about 10,000 Pa·s before, 3 Pa·s at 100 s⁻¹,
  above 100 Pa·s at once on release, full recovery within 90 s. Casson yield
  35 Pa. [read]
- The chemistry of the V274 paints is not stated in the parts read.

### 1.7 Hester & Squire 1997: target values for latex leveling

"Rheology of Waterborne Coatings", *J. Coat. Technol.* 69(864) (1997).
https://www.paint.org/wp-content/uploads/2021/09/jctJAN97-Hester.pdf

- Leveling stops when the capillary stress drops to the yield stress, using the
  same brushmark formula as the existing note. [read]
- Just after high shear the yield stress should be below 0.25 Pa; in storage
  above 1 Pa, with viscosity above 50 Pa·s (converted). [read]
- Leveling time is usually 30–300 s. [read]
- A high-solids enamel: dynamic viscosity stabilizes at about 120 Pa·s
  (converted) after about 300 s. [read]

### 1.8 Cohu & Magnin 1995: paints for roll coating

"Rheometry of paints with regard to roll coating process", *J. Rheol.* (1995).
DOI 10.1122/1.550656.

- Paints are nearly Newtonian at high shear and "frequently behave as
  thixotropic yield-stress fluids". Recovery rate varies considerably between
  paints. [abstract]
- Recovery times above 20 s, one paint recovering ten times faster than another.
  [secondary: search result text]

### 1.9 Amari & Watanabe 1990

*J. Rheol.* 34, 207–221. DOI 10.1122/1.550124.

- After a step down in shear rate the viscosity of the carbon black suspension
  "keeps increasing" with time. Viscosity rises exponentially with
  concentration. [abstract]

### 1.10 Structure models used for paint flow

**Schwartz & Eley 2012**, "A Mathematical Model for Three-dimensional Coating
Flow with Thixotropy", 16th International Coating Science and Technology
Symposium. https://www.iscst.com/wp-content/uploads/2015/05/1-isc_extabs-12.pdf

- One layer-averaged structure value λ per point of the height field. It is
  carried with the flow, diffuses, builds at rate A(1−λ) and breaks at rate
  Bλ|τ|, with τ the shear stress on the substrate (Moore's form). [read]
- Viscosity: µ = µ₀(|τ|) · exp[a(λ − λ*)]. [read]
- Values used for one architectural paint: λ₀ = 0.8, λ* = 0.3, a = 4,
  A = B = 2. Units not stated. [read]
- With those values the viscosity factor is e² ≈ 7.4 at the start and
  e^−1.2 ≈ 0.30 when fully broken down. [arithmetic]
- Without thixotropy the model got the shapes right and the timing wrong for
  this paint; with it, agreement is "much better". [read]
- Viscosity is shear-thinning with no yield stress in the equations given. [read]

**Hewitt & Balmforth**, "Thixotropic gravity currents", *J. Fluid Mech.*
https://personal.math.ubc.ca/~njb/Research/thixo.pdf

- dλ/dt = (λ₀ − λ)/(λ₀·T) − α·λ·γ̇, with viscosity
  µ(λ) = µ₀·λ₀ / [(1−λ)(λ₀−λ)]. [read]
- Produces two yield stresses: flow starts above τ_A = 1/(Γ·λ₀(1−λ₀)) and stops
  below τ_C = 4/Γ, with Γ = α·T/µ₀. They coincide at λ₀ = 1/2. [read]
- Ageing timescale: "several minutes or even hours". Compared with bentonite
  experiments; no paint constants. [read]

**Livescu, Roy, Schwartz & Eley 2004**, "Thin-layer flow modeling of thixotropic
liquids". https://www.iscst.com/wp-content/uploads/2015/05/Livescu_ISCST04.pdf

- Moore's structure variable; gives a generalization of Orchard's law. "Neither
  elastic nor yielding liquids are taken into account". [read]

**Seeler, Hager, Tiedje & Schneider 2017**, *J. Coat. Technol. Res.*
DOI 10.1007/s11998-017-9934-5.

- Predicts leveling of thixotropic paints "with simultaneous recovery of the
  viscous and elastic properties from rheological measurements using discrete
  relaxation time spectra". Four ways of modeling thixotropy are compared.
  [abstract]

### 1.11 A leveling study with structure recovery, authorship not established

An Elsevier record on surface-tension-driven leveling of thixotropic,
non-evaporative paint films. The record page returned 404, so authors, journal
and year are not known here.
[all secondary: search result text quoting the abstract]

- Stepwise calculation on Orchard's analysis, with structure recovery. Five
  rheological parameters describe the paint.
- The steady-state viscosity is "irrelevant" to the leveling flow, because
  application breaks the structure down so far.
- Checked with a laser displacement transducer; agreement satisfactory.

---

## Gap 2. Colors other than white, and thinned paint

Measured values were found for ultramarine, carbon black and, as printing inks,
several organic and inorganic colors. None was found for earths, cadmiums or
phthalocyanines in artists' oil paint.

### 2.1 Ranquet et al. 2023: ultramarine

O. Ranquet et al., *Nature Communications* 14, 1534 (2023).
DOI 10.1038/s41467-023-36859-5. Read: the wet-paint rheology section.

Synthetic ultramarine (x50 2 µm, density 2.35 g/cm³) at 32 vol% in cold-pressed
linseed oil [read]:

| Paint | Yield stress | Roughness Rz |
|---|---|---|
| Oil only | 10 ± 1 Pa | 59 ± 6 µm |
| Pigment coated with 2 vol% dried yolk | 21 ± 5 Pa | 66 ± 4 µm |
| With 2 vol% fresh yolk (capillary suspension) | 3075 ± 392 Pa | 350 ± 29 µm |

- Humidity did not change the ultramarine paint's yield stress. Lead white's
  rose by almost two orders of magnitude with 0.6 wt% water (76% relative
  humidity). [read]
- Interfacial tension: oil/water about 11 mN/m, oil/yolk about 2 mN/m. [read]

### 2.2 Ranquet, KIT dissertation: loading, and seven ultramarines

Link in 1.5. 20 °C; yield stress by vane creep test, 10⁻² to 10⁴ Pa in 600 s.

**Yield stress and high-stress viscosity against pigment volume**
[read, from figure]:

| Pigment | vol% | Yield stress | Viscosity at high stress |
|---|---|---|---|
| Ultramarine | 18 | about 0.7 Pa | about 0.2 Pa·s |
| Ultramarine | 32 | about 10 Pa | about 0.55 Pa·s |
| Ultramarine | 48 | about 130 Pa | about 6 Pa·s, before sample spill |
| Lead white | 18 | about 6–7 Pa | about 0.38 Pa·s |
| Lead white | 32 | about 250 Pa | about 2.4 Pa·s |
| Lead white | 42 | about 450 Pa | about 36 Pa·s |

- Lead white viscosities are at 1000 Pa. Highest workable loading: 48 vol%
  ultramarine, 42 vol% lead white. [read]
- This lead white is far stiffer than the lead white mixtures in the existing
  note (4–7 Pa at 40 vol%). [comparison of the two sources]

**Same color, same loading, different product** (32 vol%) [read, from figure]:

| Ultramarine | Dried pigment | Lab-stored pigment | Oil absorption (maker claim) | x50 |
|---|---|---|---|---|
| UB0 (the one in 2.1) | 10 Pa | 16 Pa | 35–37 | 2.0 µm |
| UB1 (Kremer 45000) | 150 Pa | 210 Pa | 32 | 3.2 µm |
| UB2 (45020) | 230 Pa | 230 Pa | 35 | 2.9 µm |
| UB3 (45030) | 4500 Pa | 2200 Pa | 40 | 1.5 µm |
| UB4 (45040) | 250 Pa | 90 Pa | 37.5 | 4.2 µm |
| UBS (45010, silica-coated) | 260 Pa | 750 Pa | 45 | 2.8 µm |
| UBCC (45080, with chalk) | 620 Pa | 950 Pa | 31 | 1.5 µm |

- At one volume fraction the yield stress spans more than two orders of
  magnitude. [arithmetic]
- **High-shear viscosity is about 0.7 Pa·s for all seven**; the author concludes
  it depends only on volume fraction. [read]
- Neither particle size nor size distribution sets the yield stress; surface
  treatment is given as the likely cause. [read]
- Oil absorption does not order the yield stresses in this table: 31 gives
  620 Pa and 45 gives 260 Pa. [observation from the table]
- Measured maximum solids 38–55 vol%, against 47–56 vol% estimated from oil
  absorption. [read, from figure]

### 2.3 Wei, Fukuyama & Amari 1993: carbon blacks

Citation in 1.3. Linseed varnish, 25 °C.

| Black | Particle | Structure | Surface | Oil absorption |
|---|---|---|---|---|
| #25 | 40 nm | 181 nm | 48 m²/g | 68 ml/100 g |
| #95 | 40 nm | 112 nm | 53 m²/g | 64 ml/100 g |
| #44 | 24 nm | 78 nm | 112 m²/g | 76 ml/100 g |
| #2300 | 15 nm | 40 nm | 320 m²/g | 64 ml/100 g |

- **Casson yield stress ∝ concentrationⁿ**: n = 2.86 (40 nm), 4.02 (24 nm), 4.20
  (15 nm). [read]
- Yield stress ∝ particle size to a power between −2 and −4. [read]
- Casson yield stress [read, from figure]:

| wt% | 15 nm | 24 nm | 40 nm |
|---|---|---|---|
| 5 | about 1 Pa | about 0.5 Pa | about 0.1 Pa |
| 10 | about 23 Pa | about 5 Pa | about 0.8 Pa |
| 15 | about 90 Pa | about 50 Pa | about 5 Pa |
| 20 | about 500 Pa | about 200 Pa | about 17 Pa |

- Viscosity at 20 wt% for the same three: about 4000, 2300 and 290 Pa·s at
  0.1 s⁻¹, falling to about 12, 8 and 7 Pa·s at 100 s⁻¹. [read, from figure]
- These are furnace blacks. Bone black and vine black were not measured.

### 2.4 Amari & Watanabe 1982: chrome yellow, lake red, carmine, Milori blue

Citation in 1.4. Dispersions in heat-polymerized linseed varnish.

- 16.5 wt% carbon black: Bingham yield about 65 Pa, modulus about 550 Pa
  (converted). [read]
- Stress relaxation compared at 66.6 wt% chrome yellow, 25 wt% lake red C and
  15.6 wt% carbon black. The lake and the black reach a lasting equilibrium
  modulus at long times; chrome yellow does not. The authors link this to active
  particle surfaces. [read]
- log G′ is linear in log volume fraction for chrome yellow and Milori
  (Prussian) blue; for lake red and carmine 6B it steepens at high loading.
  [read]
- No yield stress table for these colors was found in the pages read.

### 2.5 Lead-tin yellow in oil and yolk emulsions, 2025

"Rheological and structural characterization of emulsion-based paints", *Soft
Matter* (2025). DOI 10.1039/d5sm00157a.

- A higher dispersed fraction gives higher yield stress, consistency and
  viscosity. [abstract]

### 2.6 Process-color inks

Kindernay, Panák & Mikula 2001 (citation in 1.4), 25 °C. Tables damaged in
extraction.

- Newspaper inks about 12–22 Pa·s at 60 s⁻¹; heatset inks about 15–33 Pa·s at
  120 s⁻¹. Flow index n about 0.53–0.90. [as extracted]
- Casson yield: cyan newspaper 676 Pa, yellow heatset 332 Pa, black heatset
  274 Pa. [as extracted]
- The pigments are not identified in what was extracted. These are inks, not
  artists' paint.

### 2.7 Added oil, medium or solvent

- **Oil:** the loading tables in 2.2 and 2.3 are the only measurements found.
  Going from 48 to 32 vol% ultramarine lowers yield stress about 13 times and
  high-stress viscosity about 11 times. [arithmetic, from figure values]
- **Painting mediums:** "Comparison of the rheological properties of artists'
  oil-based mediums manufactured by Natural Pigments and Winsor and Newton"
  (20 °C, RS1 rheometer). All are strongly shear-thinning with a yield stress.
  Oleogel and Impasto Medium are highest, Liquin Light Gel lowest. G′ recovered
  by about 30% for Liquin Light Gel and 20–30% for Oleoresgel and Liquin
  Original; over what time is not given. [secondary: search result text]
  The mediums alone were tested, as far as that text shows.
- **Solvent:** no measurement found of a pigmented oil paint thinned with
  turpentine or mineral spirits.

---

## Gap 3. Leveling stiff paint on a height map

### 3.1 claude-paint

https://github.com/aliceisjustplaying/claude-paint, MIT license. Commit
`1aa656777c8cc961821748d09154ba02342dafcc`, 2026-12-25. Leveling is in
`crates/paint/src/surface.rs`. Nothing was built or run. Everything here is
`[code]` unless marked.

#### What kind of method it is

A single closed-form step, not a time-stepped flow. The surface is split into
three scales by blurring. Each of the two finer scales is shrunk by the amount
Orchard-type leveling would achieve in a fixed time, but never below the relief
the yield stress can hold. There is no gravity term.

#### Paint properties

From a stiffness s between 0 and 1:

- viscosity η = 10^(0.3 + 3s), so about 2 to 2000
- yield stress τ_y = 5 · Bˢ, with B = 60 before engine 4 and 600 from engine 4,
  so 5 to 300 or 5 to 3000

Units are not written in the code. Used with heights in meters and surface
tension 0.035, they act as Pa·s and Pa.

#### The two bands

At a pixel size of p mm:

| | Blur radius | Nominal wavelength |
|---|---|---|
| Fine band | r1 = round(0.15/p), at least 1 px | λ1 = 1.5·(2·r1+1)·p, at least 0.25 mm |
| Coarse band | r2 = round(0.9/p), at least r1+1 px | λ2 = 1.5·(2·r2+1)·p, at least 1.5 mm |

- s = old surface + new film
- l1 = s box-blurred twice at r1; l2 = l1 box-blurred twice at r2
- fine band = s − l1; coarse band = l1 − l2; remainder = l2
- **The remainder l2 is kept whole**, so relief broader than the coarse band
  never levels.

#### Decay time and yield limit per band

h is the film thickness at that pixel, λ the band's wavelength.

| | Decay time τ | Smallest amplitude that can move, a_c |
|---|---|---|
| Thin, h < λ/6 | 3η(λ/2π)⁴ / (σh³) | τ_y·λ³ / (8π³·σ·h) |
| Deep, h ≥ λ/6 | 2ηλ / (2πσ) | τ_y·λ² / (4π²·σ) |

- Below h = 0.05 µm nothing moves.
- At h = λ/6 the two forms nearly meet: τ is 0.42 against 0.32 ηλ/σ, and a_c is
  0.0242 against 0.0253 τ_yλ²/σ. [arithmetic]
- The thin a_c is the existing note's brushmark formula with mark depth
  d = 2·a_c. [arithmetic]

#### How the yield stress gates the flow

Each band value d becomes

`sign(d) · max( |d|·exp(−t/τ), min(|d|, a_c) )`

- Relief at or below a_c is left alone. Relief above it decays at the full
  viscous rate and stops at a_c.
- **The yield stress acts only as a floor.** It does not slow the decay above
  the floor.
- New film = max(l2 + both shrunk bands − base, 0).

#### Time and recovery

- t is `SET_TIME` = 900 s. Viscosity and yield stress do not change during it,
  so there is no recovery curve.
- Paint worked again gets t = 900 · (1 − smoothstep(0, 0.15, cure)), so paint
  that has begun to set levels less. Leveling happens once, when the painting's
  clock advances.
- The project's notes say of the 900 s: "which is thixotropic recovery". No
  source is given for the number. [project notes: `notes/drying.md`]

#### Keeping volume

- The result is first scaled so that its blur at r2 matches the blur of the film
  laid down.
- Engines before 9: one global scale factor then fixes the total.
- Engine 9 on, for wet paint: the result becomes a target. Paint is moved from
  pixels above it to pixels below, along rows then columns, at most 2·r2 pixels,
  never across a pixel with no liquid paint. Each move is recorded, so pigment
  travels with it.
- Optionally each pixel splits into liquid, which levels, and packed paint,
  which stays.
- Engines 4–8 also fade fine canvas relief under thick paint by
  1 − exp(−depth/40 µm).

#### Thin glaze over dry relief (`settle_film`)

- Uses the same bands, taken from the old surface. Film on peaks thins to
  h₀/√(1 + rate), where rate sums 2·(amplitude above a_c / h₀)·(t/τ) over the
  bands.
- Peaks keep at least 1 µm, or the whole film if less was laid. Hollows gain at
  most up to twice the film laid. Total volume is conserved.

#### Constants and stated sources

| Constant | Value | Source stated |
|---|---|---|
| Surface tension σ | 0.035 N/m | none in code; linseed about 33–36 mN/m [project notes] |
| Set time | 900 s | none found |
| Viscosity 10^(0.3+3s) | about 2–2000 Pa·s | none found |
| Yield 5·600ˢ | 5–3000 Pa | stiff tube paint "above 1000 Pa and up to about 3000 Pa" [project notes: `notes/engine-4.md`] |
| Thin-film τ | formula above | S. Abbott, Practical Coatings [project notes] |
| Thin-film a_c | formula above | Hester, JCT 1997 [project notes] |
| Deep a_c | formula above | marked there as the project's own estimate [project notes] |
| Bridging depth 40 µm; peak film 1 µm; pool limit 2× | — | none in code |

The notes give lead white from the tube a stiffness of 0.8, hence "about
835 Pa". [project notes] Medium scales stiffness by (1 − medium)². [code]
The notes list stiffness 0.7 for yellow ochre, red earth and bone black, and
0.35 for green earth. [project notes] These are model inputs; no measurement is
cited for them in what was read.

### 3.2 Balmforth, Ghadge & Myers 2007: yield stress and surface tension in 2D

"Surface tension driven fingering of a viscoplastic film", *J. Non-Newtonian
Fluid Mech.* 142, 143–149 (2007). DOI 10.1016/j.jnnfm.2006.07.011.
https://personal.math.ubc.ca/~njb/Research/finger.pdf

- Equation for h(x, y, t) on an incline, with surface tension and a yield
  stress. Dimensionless Bingham form [read]:
  - pressure p = h − z − C∇²h
  - driving slope Γ = √((1 − p_x)² + p_y²)
  - yield surface Y = max(h − Bn/Γ, 0)
  - h_t + ∂x[(Y²/6)(3h−Y)(1−p_x)] − ∂y[(Y²/6)(3h−Y)·p_y] = 0
- The "1" is downslope gravity. Below Y the paint shears; where Y = 0 there is
  no flow. A Herschel–Bulkley version is also given. [read]
- Numerics: because mobility vanishes at Y = 0, the law is regularized as
  τ = (1 + Bn/(γ̇+ε))·u_z with ε = 10⁻³. Where h < Bn/Γ this leaves a creeping
  mobility of about ε·h³/(3Bn). [read] The full regularized mobility formula was
  garbled in extraction and is not given here.
- Results converge as ε → 0 but not as the precursor film thickness → 0. [read]
- Solves advancing fronts and their linear stability. It is not a brushmark
  leveling calculation. [read]

### 3.3 Shemilt et al. 2022: capillary flow with a yield stress, 1D

"Surface-tension-driven evolution of a viscoplastic liquid coating the interior
of a cylindrical tube", *J. Fluid Mech.* 944, A22 (2022).
DOI 10.1017/jfm.2022.479, arXiv 2202.11070. Read: introduction, §2.3–2.4, start
of §3.

- H_t + ∂z[p_z·Y²(Y − 3H)/6] = 0, with Y = max(0, H − B/|p_z|). [read]
- Regularization is a floor on the yield surface: Y = max(10⁻⁶, …). Errors scale
  with the floor. Second-order centered finite differences, method of lines,
  stiff solver. [read]
- Y decays roughly as 1/time, so the film approaches rest gradually. Final
  shapes satisfy |p_z|·H = B everywhere ("marginally yielded"). [read]

The same floor of 10⁻⁶ is used by Jalaal, Stoeber & Balmforth (arXiv
2010.02894). Van der Kolk et al. (arXiv 2212.13306) solve the capillary-only 1D
form by finite differences. [read]

### 3.4 Eley & Schwartz 2002, Schwartz & Eley 2012: paint on a height map in 2D

"Interaction of Rheology, Geometry, and Process in Coating Flow", *J. Coat.
Technol.* 74(932), 43–53 (2002).
https://www.paint.org/wp-content/uploads/2021/09/jctSEPT02-Eley.pdf
The 2012 paper is cited in 1.10.

- h over an M × N grid on an uneven substrate, with surface tension, gravity and
  measured shear-thinning viscosity (Ellis model). **No yield stress.** [read]
- Semi-implicit alternating-direction scheme: second order in space, first order
  in time. Nonlinear factors use the previous step. [read]
- An explicit scheme needs a time step below about the fourth power of the grid
  spacing; the implicit one is "faster by several orders of magnitude". [read]
- Example values: 36.5 dyne/cm, 1.34 g/cm³, film 0.0216 cm, Ellis α 2.6,
  190 poise at 50 dyne/cm². [read]
- Flow curves were taken on the way down from high shear, to approximate paint as
  just applied. [read]
- 2012 version: h_t = ∇·[(h³/3µ)∇p], p = −σ∇²h + ρgx, plus the structure field
  of section 1.10 with its own transport equation. Solved by the same kind of
  method. [read]

### 3.5 Height-field yield-stress solvers without surface tension

- **Hewitt & Balmforth** (1.10): thixotropic height field in 2D and 3D; centered
  finite differences, second-order midpoint in time. [read]
- **Hinton & Hogg 2022**, *J. Non-Newtonian Fluid Mech.* 299, 104696: Bingham
  flow over mounds. Surface tension is neglected as "unimportant at
  environmental scales". [read, by keyword]

---

## Table of measured quantities

Values marked † were read by eye from a figure.

| Material | Quantity | Value | Conditions | Source |
|---|---|---|---|---|
| Carbon black 15 wt% in linseed varnish | G′ after shear | 500 → 1,100 → 2,100 Pa † | 0, 10, 100 min; 30 °C; 0.5% strain | Watanabe 1988 |
| Carbon black 16.5 wt% in linseed varnish | creep viscosity after rest | 3.7 → 11 → 32 → 500 kPa·s † | 10, 30, 60, 210 min; 73.1 Pa | Amari 1981 |
| Carbon black 20 wt%, 40 nm | stress overshoot | 13, 48, 93 Pa † | rest 60, 600, 1800 s; 5 s⁻¹; 25 °C | Wei 1993 |
| Offset inks, mineral oil | G′ = G″ recovery time | 619 s; 544 s | after 30% strain | Mahajan & Arulmozhi |
| Offset inks, mineral oil | yield stress | 166.7; 454.0; 815.9 Pa | Carreau extrapolation | Mahajan & Arulmozhi |
| Lacquer; wall paint; primer | viscosity recovered in 90 s | 98; 68; 84% | 8 Pa after 100 s⁻¹; 20 °C | Thermo V274 (maker claim) |
| High-solids enamel | time to stable viscosity | about 300 s, to about 120 Pa·s | — | Hester & Squire 1997 |
| Ultramarine 32 vol% in linseed oil | yield stress | 10 ± 1 Pa | — | Ranquet 2023 |
| Same, 2 vol% fresh yolk added | yield stress | 3075 ± 392 Pa | — | Ranquet 2023 |
| Ultramarine 18; 32; 48 vol% | yield stress | 0.7; 10; 130 Pa † | 20 °C | Ranquet dissertation |
| Lead white 18; 32; 42 vol% | yield stress | 6–7; 250; 450 Pa † | 20 °C | Ranquet dissertation |
| Seven ultramarines, 32 vol% | yield stress | 10 to 4500 Pa † | dried pigment; 20 °C | Ranquet dissertation |
| Seven ultramarines, 32 vol% | high-shear viscosity | about 0.7 Pa·s | 20 °C | Ranquet dissertation |
| Carbon black 20 wt%; 15, 24, 40 nm | Casson yield stress | 500; 200; 17 Pa † | 25 °C | Wei 1993 |
| Carbon black 16.5 wt% | Bingham yield stress | about 65 Pa | — | Amari & Watanabe 1982 |
| Cyan newspaper ink | Casson yield stress | 676 Pa [as extracted] | 25 °C | Kindernay 2001 |

## Table of formulas

| Name | Formula | Symbols | Validity | Source |
|---|---|---|---|---|
| Overshoot growth at rest | √Δσ = m·√t_s (linear; any intercept not recorded) | Δσ overshoot; t_s rest; m = 0.235–0.431 Pa^½/s^½ | 20 wt% carbon black in linseed; up to 1800 s | Wei 1993 [read] |
| Yield stress against loading | τ_y ∝ cⁿ | c concentration; n = 2.86–4.20 | carbon black in linseed | Wei 1993 [read] |
| Network kinetics | dQ/dt = N₀k_f(1−Q)²/2 − k_bQ − k_tQ[1−exp(−t/λ)] | Q structure; k rate constants; λ time constant | small oscillation, carbon black in linseed | Watanabe 1988 [read] |
| Modulus from structure | G = Φ·G₀·N₀·Q | Φ, G₀, N₀ constants of the suspension | as above | Watanabe 1988 [read] |
| Moore structure rate | dλ/dt = A(1−λ) − Bλ\|τ\| (transport terms omitted) | λ structure; τ wall shear stress | layer average; no yield stress | Schwartz & Eley 2012 [read] |
| Viscosity from structure | µ = µ₀(\|τ\|)·exp[a(λ−λ*)] | a, λ* fitted | as above | Schwartz & Eley 2012 [read] |
| Structure rate with yield | dλ/dt = (λ₀−λ)/(λ₀T) − αλγ̇; µ = µ₀λ₀/[(1−λ)(λ₀−λ)] | T ageing time; α breakdown | quasi-steady, shallow | Hewitt & Balmforth [read] |
| Yield surface in a film | Y = max(h − τ_y/\|∇p\|, 0) | h thickness; p pressure | slow, shallow Bingham film | dimensional form of Balmforth 2007 and Shemilt 2022 [arithmetic] |
| Bingham film flux | q = −(1/η)·(Y²/6)(3h−Y)·∇p | η plastic viscosity | as above; h³/3η when τ_y = 0 | as above [arithmetic] |
| claude-paint decay, thin | τ = 3η(λ/2π)⁴/(σh³) | λ band wavelength | h < λ/6 | [code] |
| claude-paint decay, deep | τ = ηλ/(πσ) | as above | h ≥ λ/6 | [code] |
| claude-paint floor, thin | a_c = τ_yλ³/(8π³σh) | a_c amplitude held | h < λ/6 | [code] |
| claude-paint floor, deep | a_c = τ_yλ²/(4π²σ) | as above | h ≥ λ/6 | [code] |
| claude-paint band update | d → sign(d)·max(\|d\|e^(−t/τ), min(\|d\|, a_c)) | d band value; t = 900 s | one step | [code] |
| claude-paint yield stress | τ_y = 5·600ˢ | s stiffness, 0–1 | engine 4 on | [code] |

## Not found

- Yield stress or viscosity against time after shear for artists' tube oil
  paint. The Salvant Plisson modulus figure noted under Gap 1 is the nearest
  measurement.
- Recovery constants for an alkyd paint or plain linseed house paint.
- A measured yield stress *during* recovery. The sources measure modulus,
  viscosity or overshoot instead.
- Yield stress or flow curves for earth, cadmium, cobalt or phthalocyanine
  artists' oil paint, or for bone or vine black in oil.
- The effect of turpentine or mineral spirits on the yield stress of pigmented
  oil paint.
- A rheology data page from a paint maker.
- A general relation between yield stress and oil absorption. The two data sets
  here show no clear one.
- Open-source code for a yield-stress height field with surface tension, other
  than claude-paint's band method.
- A published solver joining a 2D height field, surface tension, a yield stress
  and structure recovery.
- An augmented Lagrangian method for leveling on a height field.
- A paper that levels by splitting relief into wavelength bands with a yield
  cutoff.

## Not obtained

No block was bypassed.

| Work | What happened | What is known |
|---|---|---|
| Salvant Plisson et al. 2014, DOI 10.1016/j.colsurfa.2014.02.055 | open copy returned a bot-check page | read afterward from a supplied copy; see the existing note |
| Cohu & Magnin 1996, "The levelling of thixotropic coatings", *Prog. Org. Coat.* 28(2), 89–96, DOI 10.1016/0300-9440(95)00556-0 | blocked | a yield stress does not in itself prevent good leveling; the balance of recovery and leveling rates matters [secondary: search result text] |
| Livescu, Roy & Schwartz 2011, "Leveling of thixotropic liquids", *J. Non-Newtonian Fluid Mech.* 166, 395–403, DOI 10.1016/j.jnnfm.2011.01.010 | paywalled | structure computed at every point in the film [secondary: search result text] |
| Seeler et al. 2017, DOI 10.1007/s11998-017-9934-5 | paywalled | see 1.10 |
| Thixotropic leveling study, authorship unknown | record page 404 | see 1.11 |
| Lim & Ahn 2013, "Rheological properties of oil paints and their flow instabilities in blade coating", *Rheol. Acta* 52(7), 643, DOI 10.1007/s00397-013-0717-3 | blocked; no abstract seen | title only |
| Natural Pigments and Winsor & Newton mediums comparison | blocked | see 2.7 |
| Lead-tin yellow emulsion paints 2025, DOI 10.1039/d5sm00157a | blocked | see 2.5 |
| Crushed glass in lead white paint, *J. Cult. Herit.* 2023, DOI 10.1016/j.culher.2023.05.001 | CAPTCHA | yield-stress fluid, Herschel–Bulkley fits [secondary: search result text] |
| Rheology and SAXS of lead-treated oils, DOI 10.1016/j.jcis.2022.11.089 | CAPTCHA | — |
| 19th-century gumtion gels, *Angew. Chem.* 2017, DOI 10.1002/anie.201611136 | blocked | — |
| Saramito et al., shallow viscoplastic flow on topography | 404 | — |
| TA Instruments paint notes AAN036e and RH106 | did not download | — |

## Sources

1. Amari & Watanabe 1981. DOI 10.1678/rheology1973.9.3_134
2. Amari, Oguma & Watanabe 1981. DOI 10.11413/nig1958.20.55
3. Amari & Watanabe 1982. DOI 10.1678/rheology1973.10.4_147
4. Watanabe, Nakane & Amari 1988. DOI 10.1678/rheology1973.16.1_15
5. Amari & Watanabe 1990. DOI 10.1122/1.550124
6. Wei, Fukuyama & Amari 1993. DOI 10.4011/shikizai1937.66.8
7. Mahajan & Arulmozhi. DOI 10.31893/multiscience.2026343
8. Kindernay, Panák & Mikula 2001. *Chem. Pap.* 55(1), 15–22
9. Ranquet et al. 2023. DOI 10.1038/s41467-023-36859-5
10. Ranquet, KIT dissertation. https://publikationen.bibliothek.kit.edu/1000162025/151394380
11. Hester & Squire 1997. https://www.paint.org/wp-content/uploads/2021/09/jctJAN97-Hester.pdf
12. Eley & Schwartz 2002. https://www.paint.org/wp-content/uploads/2021/09/jctSEPT02-Eley.pdf
13. Schwartz & Eley 2012. https://www.iscst.com/wp-content/uploads/2015/05/1-isc_extabs-12.pdf
14. Livescu et al. 2004. https://www.iscst.com/wp-content/uploads/2015/05/Livescu_ISCST04.pdf
15. Seeler et al. 2017. DOI 10.1007/s11998-017-9934-5
16. Cohu & Magnin 1995. DOI 10.1122/1.550656
17. Thermo Fisher V274. https://assets.thermofisher.com/TFS-Assets/MSD/Application-Notes/V274-e-Investigating-the-thixotropic-and-shear-recovery-behavior.pdf
18. Thermo Fisher V291. https://assets.thermofisher.com/TFS-Assets/CAD/Application-Notes/investigating-shear-flow-and-thixotropic-behavior-of-paints-and-coatings-ppa-v291-en.pdf
19. Balmforth, Ghadge & Myers 2007. DOI 10.1016/j.jnnfm.2006.07.011
20. Shemilt et al. 2022. DOI 10.1017/jfm.2022.479
21. Hewitt & Balmforth. https://personal.math.ubc.ca/~njb/Research/thixo.pdf
22. Hinton & Hogg 2022. https://people.maths.bris.ac.uk/~maajh/PDFPapers/JNNFMTopo.pdf
23. Jalaal, Stoeber & Balmforth. arXiv 2010.02894
24. van der Kolk et al. arXiv 2212.13306
25. Emulsion-based paints 2025. DOI 10.1039/d5sm00157a
26. claude-paint. https://github.com/aliceisjustplaying/claude-paint, commit 1aa6567
27. Read by keyword, no paint recovery data taken: carbon black review, *Front.
    Phys.* 2023, DOI 10.3389/fphy.2023.1245847; Moolman, "Rheological model for
    paint properties", Stellenbosch 2008, http://hdl.handle.net/10019.1/1110
    (three-step recovery data for decorative paints)
