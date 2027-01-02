# Yield stress, leveling and thin films: notes from papers read directly

Compiled 2027-01-01 from six PDFs supplied for reading. A neutral collection of
what the sources say; no plan and no recommendations.

These notes fill items that [fluid.md](fluid.md) lists as not accessible
(Salvant Plisson et al. 2014, Weidner 2020, Orchard's leveling solution,
Balmforth et al. 2014) and add one paper not previously found (Herson et al.
2026). A sixth paper, on pencil cores, is noted at the end.

A later pass on recovery after shear, colors other than white, and height-map
methods is in
[leveling-recovery-colors-and-methods.md](leveling-recovery-colors-and-methods.md).

## How to read these notes

- `[read]`: seen in the paper's text.
- `[read, reconstructed]`: the formula was garbled by text extraction and has
  been rebuilt; the entry says how it was checked. None remains: both such
  formulas were later confirmed on the typeset page.
- `[as extracted]`: a value or table cell whose layout was damaged in
  extraction; the reading given is the most direct one and may be wrong.
- No figure in any of these papers was viewed when the notes were compiled.
  Some pages were viewed later as images: figures 3 to 6 and equations 1 and 2
  of Salvant Plisson et al.; the derivation and numerics of Weidner; one
  figure and one equation of Balmforth et al.; the equations of Herson et al.
  Values tagged `[read, from figure]` were read by eye and are approximate.
  Formulas tagged `[read, from page]` were read from the typeset page.
  Values that appear only in other figures are not recorded.
- Unit conversions (dyne/cm² to Pa, cm to µm) are marked "converted".

---

## 1. Salvant Plisson et al. 2014: rheology of white oil paints

J. Salvant Plisson, L. de Viguerie, L. Tahroucht, M. Menu, G. Ducouret,
"Rheology of white paints: How Van Gogh achieved his famous impasto",
*Colloids and Surfaces A* 458 (2014) 134–141. DOI 10.1016/j.colsurfa.2014.02.055.
Open copy: https://hal.sorbonne-universite.fr/hal-01516143

Read: full text of the HAL copy. Supporting information not read. Tables 1 and
2 were partly damaged in extraction.

**What was made.** Reconstructions of 19th-century oil paints, ground by hand
with a muller on glass (each third ground 120 s, recombined, then 40 s), 10–20 g
per batch. [read]

- Pigments: zinc white (Kremer 46300), lead white (Natural Pigments, mainly
  hydrocerussite, Dutch stack process), cobalt blue (Kremer 45710). Densities
  listed as 5.6, 6.5 and 4.3 in that order. [as extracted]
- Oils: linseed "cat. A" (cold-pressed, purified, Laverdure); linseed "cat. B"
  (cold-pressed, refined, Laverdure); poppy (refined, Kremer). Oil viscosity
  "measured and estimated at c.a. 5 × 10⁻² Pa·s". Linseed oil density taken as
  0.93 g/cm³. [read]
- Pigment content: zinc white paints 19.9–48.5 vol%; lead white paints
  35–59.1 vol%. Two-pigment mixtures were fixed at 60 vol% oil, "estimated as
  the usual concentration in Van Gogh white paints" by PIXE and RBS. [as extracted]
- "Some formulations were unstable over few days and released oil." Some lead
  white formulations "get spontaneously more fluent within a short time" at
  rest; not seen for zinc white or cobalt blue. Paints were measured the day
  they were made. [read]

**Method.** Rheometry at 25 °C, rough or serrated geometries. Yield stress from
shear-rate sweeps, 0.001 to 200 s⁻¹. [read]

**General behavior.** [read]

- "All the paints studied exhibit viscoelastic properties, characteristic of
  pastes suspensions." Below a critical strain the paint is elastic; beyond it
  "the paint flows".
- "The evolution of the stress in function of shear rate follows the
  Herschel-Bulkley model."
- A slow sweep (about 80 min) is reversible. A fast sweep (about 6 min) shows
  hysteresis, "a slight thixotropic behaviour".
- Reproducibility: "a dispersion of about 20% for all the formulations
  (except linseed oil A)".
- Ageing: after a fluidizing step, the elastic modulus rises with waiting time
  (tested at 10, 100, 1000 and 10,000 s). Values are in a figure.

**Ageing figure (Fig. 4).** [read, from figure]

- Protocol: oscillatory strain of 100% at 1 Hz for 100 s, then a wait t_w, then
  a step strain of 0.2%. The modulus plotted is the maximum stress divided by
  the strain. [read]

| Waiting time | Elastic modulus |
|---|---|
| 10 s | about 390 Pa |
| 100 s | about 580 Pa |
| 1000 s | about 820 Pa |
| 10,000 s | about 1,110 Pa |

- The rise is close to a straight line against the logarithm of time, about 190
  to 290 Pa per tenfold increase in waiting time, with no plateau at 10,000 s.
  Over the whole range the modulus rises about 2.8 times. [arithmetic]
- The caption says "paint samples" and does not name the formulation. [read]
- This step-strain modulus is far below the G′ at 1 Hz in Table 3 (15,300 to
  108,000 Pa); the two are different measurements. [comparison]
- The text adds that the stress relaxes after 0.05 s, with the same profile at
  every waiting time but more slowly after longer waits. The yield stress
  itself was not measured against waiting time. [read]

**Fast and slow sweeps (Fig. 3; zinc white at 32 vol% in linseed oil).**
[read, from figure]

- Stress axis is in arbitrary units.
- Slow sweep (about 80 min): ramp-up and ramp-down nearly coincide, with a
  plateau of about 40–45 units below 1 s⁻¹.
- Fast sweep (about 6 min): at 0.6 s⁻¹ the ramp-up reads about 90 units and the
  ramp-down about 40; the two meet near 10 s⁻¹. The stress just after shearing
  is a little under half the stress before it. [arithmetic]

**Yield stress against pigment volume fraction (Fig. 5).**
[read, from figure; log axis, coarse]

| Pigment | vol% | Yield stress |
|---|---|---|
| Zinc white | about 20 | about 4 Pa |
| Zinc white | about 25 | about 15 Pa |
| Zinc white | about 31 | about 65 Pa |
| Zinc white | about 37–39 | about 100–170 Pa |
| Zinc white | about 42 | about 220 Pa |
| Zinc white | about 48 | about 850 Pa |
| Lead white | about 35 | about 2 Pa |
| Lead white | about 39 | about 6 Pa |
| Lead white | about 45 | about 10 Pa |
| Lead white | about 51 | about 30 Pa |
| Lead white | about 56–59 | about 75–90 Pa |

- The figure marks two bands: "High impastos" above 120 Pa and "Smooth
  surfaces" below 7 Pa. [read]

**Effect of the oil** (zinc white at 37 vol%, Table 3). [read]

| Oil | G′ at 1 Hz (Pa) | Yield stress (Pa) |
|---|---|---|
| Linseed cat. A (purified) | 108,000 | 430 |
| Linseed cat. B (refined) | 15,300 | 155 |
| Poppy (refined) | 52,000 | 540 |

The oils alone have similar viscosities; the paints differ widely. The authors
say the effect of oil type and treatment "is particularly true in the case of
lead white and much less important for pigments such as vine black or umber".

**Effect of pigment and concentration.** [read]

- "At all studied concentrations, the yield stress and the elastic modulus at
  1 Hz are much higher in the case of zinc white based paints."
- Both follow power laws in pigment volume fraction. Exponents: zinc white 5.6
  (elastic modulus) and 5.5 (yield stress); lead white 4.1 and 7.3.
- At 40 vol%, "the yield stress is about 30 times higher for zinc white than
  for lead white. Zinc white paint is pasty while lead white paint is fluid."
- Particle shape: lead white "hexagonal platelet shaped pigments of about
  1–2 µm"; zinc white "more isotropic grains of smaller size (<1 µm)".

**Effect of a second pigment** (40 vol% pigment, 60 vol% linseed oil). [read]

- Zinc white alone: 210 Pa. With 1 vol% of the pigment replaced by cobalt blue:
  110 Pa. The high yield stress of zinc white "is not preserved when zinc white
  is mixed with another pigment, even when present in minor amount".
- Lead white mixtures: "around 4–7 Pa" whatever the cobalt blue content.
- Fig. 6, all at 40 vol% pigment; the fraction is cobalt blue's share of the
  pigment [read, from figure]:

| Paint | Yield stress |
|---|---|
| Lead white alone | about 5 Pa |
| Lead white with 1/40, 1/8, 1/4 cobalt blue | about 4, 7, 5 Pa |
| Cobalt blue alone | about 40 Pa |
| Zinc white with 1/4 cobalt blue | about 47 Pa |
| Zinc white with 1/8 cobalt blue | about 90 Pa |
| Zinc white with 1/40 cobalt blue | about 110 Pa |
| Zinc white alone | about 210 Pa |

- On the oil's influence, citing earlier literature: "it is particularly true
  in the case of lead white and much less important for pigments such as vine
  black or umber". [read]
- Pigment densities used (Table 1): zinc white 5.6, lead white 6.5, cobalt
  blue 4.3 (g/cm³); linseed oil 0.93 g/cm³. [read]

**Leveling estimate.** [read, from page]

- The paper's Eq. 1 is Orchard's general expression for the decay of roughness
  amplitude: `a = a₀ · exp[ −(π·γ/λ) · f(2πh/λ) · ∫(1/η) dt ]`, with λ the
  wavelength, h the layer thickness, γ the surface tension and η the
  viscosity. The integral over time allows a viscosity that changes with time.
- Its Eq. 2 gives the maximum shear stress, which is the yield stress that
  leaves a brushmark of depth d: `f = 4π³ · γ · d · h / λ³`, with γ the
  surface tension, h the layer thickness and λ the brushmark spacing. This
  was first rebuilt from garbled text and later confirmed on the typeset
  page. (The tables below write it with τ and σ.)
- On time dependence: "we neglect the viscosity time dependence of our paint:
  it obviously exists, but can be neglected regarding the average values and
  as a matter of comparison." [read]
- Assumptions stated: gravity neglected; "evaporation effect is not relevant
  for oil paint"; time dependence of viscosity neglected; small amplitude
  (d ≪ λ) and thin film (h ≪ λ). The paper cites Kristiansen (1992) for the
  Orchard equation being "still accurate when a/h < 0.2".
- Worked example, thin glaze: h = 5 µm, λ = 0.5 mm, σ = 25 mN/m "at the
  interface oil–air", d = 1 µm ("the minimum value for a visible brush mark")
  gives 0.12 Pa, "too low to be measured" on their equipment.
- Worked example, Van Gogh: h = 100 µm, λ = 0.6 mm. Limits: about 120 Pa for
  high impasto (d ≥ 85 µm) and about 7 Pa for a smooth surface (d ≤ 5 µm).
- The authors: "we are close to the limit conditions of the used
  approximation... This exact value has to be taken cautiously."

**Measurements on a painting** (*Le train bleu*, 1888). [read]

- Brushstroke depth: 85 µm average. Distance between brushstrokes: about 0.6 mm.
- Layer thickness across Van Gogh cross-sections: 20–600 µm, average about
  100 µm.
- Profilometry: 25 mm × 25 mm area, 50 µm step.

**Stated limits.** "It is not possible to predict behaviour of paint
formulations after application with precision: only an estimation of their
levelling properties can be provided." The paper also notes, citing Eley's
review, "the failure in obtaining a general predictive method useful in paint
industry". [read]

---

## 2. Weidner 2020: leveling of a paint film with a yield stress

D. E. Weidner, "Leveling of a model paint film with a yield stress",
*Journal of Coatings Technology and Research* 17, 851–863 (2020).
DOI 10.1007/s11998-019-00260-z.

Read: the author's manuscript dated 22 September 2019. Abstract, introduction,
symbol list, parameter values, results passages found by keyword, and
conclusions. The derivation (manuscript pages 7 to 13) and the numerics and
static condition (pages 17 and 18) were read later from page images.

**Model.** [read]

- A drying film as "a binary mixture with one volatile component, solvent, and
  one nonvolatile component, resin", following a Herschel–Bulkley law (power
  law with a yield stress).
- Where solvent and resin differ in surface tension, evaporation creates
  surface tension gradients that "can potentially overcome the yield stress".
- Lubrication approximation; "the presence of the yield stress causes several
  distinct flow regimes", whose fluxes are summed; a height evolution equation
  follows from continuity.
- Solved by finite differences, with high-order derivatives treated implicitly,
  "allowing for large time steps".

**Derivation.** [read, from page]

- Stress law: `τ = ±τ₀ + K·(u_y)ⁿ` where |τ| > τ₀; rigid where |τ| ≤ τ₀. K
  varies with resin concentration; τ₀ is held constant.
- Boundary conditions: no slip at the substrate; shear stress at the free
  surface equal to the surface tension gradient σ_x; pressure at the surface
  `p ≈ −σ·h_xx`.
- Driving term: `P′ = σ·h_xxx + σ_x·h_xx + ρg·sin θ − ρg·h_x·cos θ`.
- Shear stress through the depth: `τ = P′·(h − y) + σ_x`. It is linear in y,
  so a rigid "slug" can lie at the top, in the middle or at the bottom of the
  film, or fill it.
- The levels where τ = −τ₀ and τ = +τ₀: `Y₁ = h + (σ_x + τ₀)/P′` and
  `Y₂ = h + (σ_x − τ₀)/P′`.
- A table of nine cases, by where Y₁ and Y₂ fall against 0 and h, selects
  which fluxes apply: no slug (Q = Q_f), slug on top (Q₁ + Q₂), slug in the
  middle (Q₁ + Q₂ + Q₃), slug on the bottom (Q₃), or all slug (Q = 0).
- Flux of the sheared layer under a slug:
  `Q₁ = [n/(2n+1)] · (P′/K)^(1/n) · [h + (σ_x ± τ₀)/P′]^(2+1/n)`.
  The other fluxes (Eqs. 14 to 21) are of the same kind and are not copied
  here.
- With no surface tension gradient (σ_x = 0) the slug is always at the top and
  the yielded depth is `h − τ₀/|P′|`: the same yield surface as in Balmforth,
  Ghadge & Myers 2007 and Shemilt et al. 2022 (see
  [leveling-recovery-colors-and-methods.md](leveling-recovery-colors-and-methods.md)).
  [arithmetic]
- Height equation: `h_t = −Q_x − E`, with E the evaporation rate.
- Viscosity against resin concentration c: `K = B₀·exp[c/(k_a − k_b·c)]`
  (attributed to Patton). Surface tension is linear in c.
- Starting shape: half a cosine wave, `h = h₀ + A·cos(πx/L)`, with zero slope
  and zero flux at both ends.

**Numerics and rest state.** [read, from page]

- Finite differences in one dimension. P′ is evaluated implicitly, giving "a
  penta-diagonal system of equations which must be solved at each time step".
- Convergence was checked by halving the point spacing and cutting the time
  step tenfold.
- Where the slug lies "is not know before hand but is part of the solution
  method".
- The film is at rest everywhere when (nondimensional)
  `h·|h_xxx − (ρgL²/σ₀)·h_x| < (h₀²/L²)·τ₀` holds at every point.
- Characteristic time for the parameter set below: 4527 s. Initial amplitude
  1.414 times the film thickness.
- No thixotropy: the yield stress does not change with time.

**Background given in the introduction.** [read]

- Orchard's result: for a sinusoidal profile the crest height decays
  exponentially; "surface tension and gravity both encourage the leveling
  process while viscosity hinders it, and waves with long wavelengths level
  more slowly than those with shorter wavelengths".
- Overdiep (mid 1980s) found that for solvent-based alkyd paints "Orchard's
  equation failed to give even a qualitative description": the profile became
  flat and then reversed, crests becoming troughs. He attributed this to
  surface tension gradients from uneven solvent loss, since thin regions gain
  resin concentration faster.
- The "lubrication paradox" for yield-stress fluids, and its resolution by
  asymptotic analysis (Balmforth), are noted.

**Parameters used**, "typical of an alkyd paint applied with a brush as
considered by Overdiep". [read; conversions added]

| Quantity | Value |
|---|---|
| Mean film thickness | 0.006 cm (60 µm, converted) |
| Substrate length (one wavelength) | 0.2 cm (2 mm, converted) |
| Initial resin concentration | 0.5 |
| Surface tension | 27.0 dyne/cm (27 mN/m, converted) |
| Resin minus solvent surface tension | 7.5 dyne/cm |
| Density | 0.77 g/cm³ |
| Resin diffusion | 1.8 × 10⁻⁶ cm²/s |
| Viscosity coefficient | 5.5 poise (0.55 Pa·s, converted) |
| Evaporation rate | 1.3 × 10⁻⁶ cm/s |
| Yield stress, cases without evaporation | 0.0 to 0.405 dyne/cm² (0 to 0.0405 Pa, converted); nondimensional 0.0 to 0.003 |

The initial amplitude is 1.414 times the mean film thickness. [read, from page]

**Findings.** [read]

- "The presence of a yield stress greatly effects the leveling behavior of the
  coating."
- With evaporation, "critical yield stresses exist which can cause maximal
  leveling". For the parameters above the best nondimensional yield stress is
  about 0.022; at half the evaporation rate it is about 0.032.
- "There are also a range of τ0 values that result in maximum 'de-leveling.'"
- Surface tension gradients from evaporation "promote substantial leveling
  compared to coatings with no surface tension gradient effects".
- Suggested use: inferring a yield stress by matching a measured static
  profile to the simulation.

---

## 3. Gilormini & Teyssèdre 2013: Orchard's leveling solution, with slip

P. Gilormini and H. Teyssèdre, "On using the levelling of the free surface of
a Newtonian fluid to measure viscosity and Navier slip length", *Proc. R. Soc.
A* 469: 20130457 (2013). DOI 10.1098/rspa.2013.0457.

Read: abstract, introduction and section 2 (the analytical solution). Sections
3 to 5 by keyword only. Read as a route to Orchard's 1962 solution, which it
restates and extends.

Orchard's original paper, as cited by Weidner: S. E. Orchard, "On the
levelling in viscous liquids and gels", *Applied Scientific Research A* 11,
451–464 (1962). Not read.

**Setting.** A Newtonian, incompressible layer of mean thickness h on a flat
substrate, with a sinusoidal free surface of wavelength w (wavenumber
k = 2π/w) and amplitude a. Surface tension γ drives the flow; viscosity η
resists it. Gravity is neglected in this analysis. [read]

**Result.** [read]

- "The amplitude follows an exponential decrease with a relaxation time"
  `τ = 2η / (γ k f̃) = η w / (π γ f̃)`.
- With slip length b at the substrate:
  `f̃ = [−2k(h + b) + 2kb·cosh 2kh + sinh 2kh] / [1 + 2k²h(h + 2b) + cosh 2kh + 2kb·sinh 2kh]`.
- For no slip (b = 0) this "coincide[s] with the f and g functions obtained by
  Orchard".
- For an infinitely thick layer the result "recovers the classical expression
  τ = ηw/(πγ)... which is always exceeded for finite thicknesses".
- Slip shortens the relaxation time, most for thin films: a ratio of 8.9
  between extreme slip conditions at h/w = 0.05, and 3.2 at h/w below 0.1.
- Validity: "provided that the amplitude of the profile is infinitesimal"
  (a·k ≪ 1). Section 3 tests finite amplitudes numerically.
- A caution on simplified formulas: de Gennes et al., "using a simplified
  analysis, missed the leading constant and overestimated the relaxation time
  by a factor of 520" in one worked application.

---

## 4. Balmforth, Frigaard & Ovarlez 2014: review of viscoplastic fluids

N. J. Balmforth, I. A. Frigaard, G. Ovarlez, "Yielding to Stress: Recent
Developments in Viscoplastic Fluid Mechanics", *Annual Review of Fluid
Mechanics* 46, 121–146 (2014). DOI 10.1146/annurev-fluid-010313-141424.

Read: abstract; the openings of sections 2.1 and 5; section 2.3 (thin-film
and lubrication theories); part of section 4.2 (free-surface flows and
slumps). Sections 3.1, 3.3, 3.4 and 3.5 and all of 4.2 were read later; Fig. 4
and Eq. 4 were viewed as page images. Sections 3.2 (in part), 3.6, 4.1, 4.3
and 4.4 not read.

- Definition: "if the material is not sufficiently stressed, it behaves like a
  solid, but once the yield stress is exceeded, the material flows like a
  fluid". The Bingham model is "a crude oversimplification of true rheological
  behavior" whose popularity "is in its apparent simplicity". [read]
- Computation: the challenge is "to correctly reproduce the rigid structure of
  the plug regions... and to track the yield surfaces". Two families of
  method: augmented Lagrangian (an optimization) and regularization of the
  constitutive law. [read]
- Thin films: viscoplastic lubrication theory "dates back to the 1950s". The
  "lubrication paradox" is resolved: the problem regions "are actually
  slightly above the yield stress" and are termed pseudoplugs. "There is
  therefore no lubrication paradox." [read]
- Other free-surface problems named with viscoplastic versions: gravity
  currents on an inclined plane, surface-tension-driven fingering, and the
  pinch-off, bending and buckling of sheets and filaments. [read]
- Slumps: "In free-surface flows, the yield stress ensures that motion
  eventually grinds to a halt. The shape of the final deposit therefore
  reflects the yield stress." [read]
- Final shape of a shallow axisymmetric deposit on a horizontal plane:
  `h(r) = sqrt( 2·τY·(R − r) / (ρ·g) )`, with R the maximum radius. First
  restored from the dimensions, later confirmed on the typeset page.
  [read, from page]
- From the deposit's volume V: `τY = ρ·g·V² / (128·π²·R⁵)`. [as extracted]
- A Carbopol slump test in the paper implies a yield stress of about 50 Pa,
  against about 30 Pa from rheometry, "suggesting a problem with the shallow
  approximation". [read]
- Two yield stresses are defined: static, "the stress above which unyielded
  fluid begins to flow", and dynamic, "the stress below which yielded fluid
  stops flowing". In most materials the static one is slightly higher. [read]
- Below the yield stress, flows are not steady: the shear rate keeps falling
  as t^−n, with n between 0.6 and 1, over "durations as long as days". "The
  relevant yield stress to consider in a problem may be dictated by the
  timescale of the problem itself." [read]
- Thixotropy "characterizes many yield-stress fluids, including muds, paints,
  and food products". It "implies that the static yield stress increases with
  the resting time and is potentially much higher than the dynamic yield
  stress". Flow stops abruptly at the dynamic yield stress. [read]
- Fig. 4, a bentonite suspension (not paint) [read, from figure]: static yield
  stress about 50, 62 and 86 Pa after resting 100, 300 and 900 s. In a stress
  ramp the falling branch sits at about 22–30 Pa where the rising branch is
  at about 45–60 Pa.
- How thixotropy is usually modeled: the parameters of a standard law depend
  on a structure variable with its own evolution equation, "containing terms
  representing structuration and destructuration". If the fluid keeps ageing
  at low stress and the viscosity diverges when fully structured, "an
  effective yield stress then emerges, even if the constitutive law is taken
  to be purely viscous". [read]
- Thixotropic suspensions show "a purely viscous behavior (with nonmeasurable
  elasticity) during flow: Solid-like elastic behavior emerges only when flow
  halts". [read]
- Listed among open problems: "the interplay between yield stress and surface
  tension should be studied". [read]
- Thixotropy: "a great many" yield-stress fluids "deviate from this ideal
  rheology". A thixotropic material is one "with a microstructure that slowly
  builds up" at rest. [read]
- Conclusion: "most real fluids are far from idealized... In many
  applications, the purist's approach may not be the most cost-effective."
  When timescales are short, "viscoelasticity can be more important than
  idealized yield-stress behavior". [read]

---

## 5. Herson, Paris & Michel 2026: dripping thin films for digital painting

Z. Herson, A. Paris, É. Michel (Adobe), "Dripping Thin Films for Real-time
Digital Painting", *Computer Graphics Forum* 45(2), Eurographics 2026. Open
access under a Creative Commons Attribution license.

Read: sections 1 to 4, the performance paragraph, section 6.2 and the
limitations. Section 5 (validation) and section 6.1 (pigment) by keyword.
Supplemental material not read. Not previously in these notes.

**Scope.** "A real-time method to capture and simulate the dynamic behavior of
watercolor painting", built on a thin-film model reparameterized to control
"the length, thickness, and frequency of dripping". [read]

**What the authors say about other media.** Methods that simulate paint
motion around the brush are "a fine approximation for viscous paint (oil,
acrylic) for which paint motion is entirely driven by the brush-canvas
interaction. However, this is not enough for watercolor painting where
pigments move and mix without restraint inside the fluid." [read]

**Model.** [read]

- Thin-film (lubrication) assumptions: film height small against in-plane
  length; normal velocity negligible; low Reynolds number.
- State: fluid height h per cell. The fluid is Newtonian, with dynamic
  viscosity µ, surface tension γ and density ρ.
- Mean in-plane velocity scales with h²/(3µ) and has three drivers: a term in
  the height gradient from gravity normal to the canvas plus a custom normal
  force; a surface tension term in the gradient of the Laplacian of h; and
  in-plane gravity. Inserting it into mass conservation gives a fourth-order
  equation for h. As typeset [read, from page]:
  - mean velocity: `⟨v⟩ = (h²/3µ)·[ (ρ·g_z + f_z)·∇h + γ·∇∇²h + ρ·g_xy ]`
  - height: `∂h/∂t = (ρ/3µ)·∇·[ h³·( −(γ/ρ)·∇∇²h − (g_z + f_z/ρ)·∇h − g_xy ) ]`
  The second follows from the first through `∂h/∂t = −∇·(h·⟨v⟩)`.
- New term: a "custom force along the normal direction of the plane" that
  "acts as a cohesive force on the fluid (the opposite of a spread)" and
  "tends to create longer dripping patterns". It models "the hydrophobic
  aspect of the medium".
- Boundary conditions: no slip at the canvas; Laplace–Young at the air
  interface, with curvature approximated by the Laplacian of h.
- Dimensionless groups: capillary number Ca = µ·u_c/γ ("higher Ca means
  stronger viscosity"); η = a/h_c, where a = sqrt(γ/ρg) is the capillary
  length ("higher η means stronger surface tension"); thinness ε = h_c/x_c.
- Three user parameters derived from them: fluidity F ("a dimensionless
  inverse viscosity"), drip thickness T, and hydrophoby L (finger length).
- Measured limits at ε = 0.1: η up to 150, custom force up to 10, and a
  minimum Ca of 10⁻⁴ for unbiased simulation.

**Numerics.** [read]

- Explicit scheme on staggered grids, based on Vantzos et al. 2018.
- Each cell's change is the sum of four fluxes across its edges. A flux across
  an edge is the mobility there times the difference, between the two cells,
  of the Laplacian of h (five-point stencil) and of h, plus the in-plane
  gravity term. [read, from page]
- Mobility between two cells of heights h₁ and h₂: the authors tried
  `((h₁ + h₂)/2)³` and `(h₁³ + h₂³)/2`, and found the first "to generally
  produce longer drips". Both stay nonzero when one cell is dry, so paint can
  flow onto dry cells. Walls are made by cancelling the flux across an edge.
  [read, from page]
- Each step is split into passes over non-overlapping pairs of cells (a
  "domino" pattern, after Vantzos et al.); four passes in random order are
  used in place of eight. [read, from page]
- Limits on each flux: the change must not take a cell below zero, and must
  stay below `h_max − h`. [read, from page]
- That method's regularization "introduces bias that hinders the emergence of
  dripping fingers"; this paper instead "mitigates the instabilities by
  clamping the flux".
- Clamping fluxes between cells, not heights per cell, "preserves the total
  mass of fluid" and keeps h non-negative.
- Validation example values: Δx = 1, Δt = 0.1, Ca = 2.3 × 10⁻³, η = 12,
  ε = 0.19, compared with experiments by Johnson et al. (1999).

**Performance.** "Performance remains real-time and scaled linearly with
regards to the grid discretization, going from 88.0 µs (256² resolution) to
3.1 ms (4096² resolution) for a simulation step", on an NVIDIA RTX 3080 Ti
laptop GPU. [read]

**Pigment and surface.** [read]

- Pigment is a quantity per cell that diffuses and is advected with the fluid;
  diffusion coefficient set to 5·x_c²/t_c. Pigment colors are mixed
  separately from pigment quantity.
- "We model the canvas relief as a heightfield m, from which we locally rotate
  the gravity vector at each pixel." As a result "water and pigments deposit
  in local minima of the canvas".
- Absorption into the support: not found in the parts read.

**Limitations stated.** [read]

- Artists "sometimes felt the need to speed up the emergence of fingers beyond
  the Fmax limit. This is an inherent limit of the explicit numeric scheme."
- Pigment "mixing remains linear and does not reproduce realistic behavior
  that artists are used to (i.e., blue and yellow make green)".
- Future work: more turbulent behavior and accumulation at obstacles;
  "Coupling pigment and fluid simulation may allow us to model more phenomena,
  for instance the coffee ring effect."

**Related work it names** that these notes have not read: You et al.,
"Realistic paint simulation based on fluidity, diffusion, and absorption",
*Computer Animation and Virtual Worlds* 24 (2013); Vantzos et al. 2017 and
2018 on thin films (the 2018 paper is in [fluid.md](fluid.md) as G3).

---

## 6. Nuthong 2013: clay in pencil cores

P. Nuthong, "Visualization of Clay in Pencil Core Using SEM-EDX", *Annals of
Microscopy* 13 (April 2013), 22–27.

Read: abstract, introduction, methods and results text. Table 1 (element
contents by grade) did not extract; its values are not recorded.

- Samples: Staedtler leads of grades 5H, 2H, HB, 2B, 4B and 6B. [read]
- Fracture surfaces were rough in all samples; "clay particle and graphite
  could not be discriminated by SEM". Harder grades had a denser fracture
  surface. [read]
- Elements found: carbon, oxygen, aluminum, silicon, potassium, calcium, iron
  (and titanium in the spectra). [read]
- "Hardness generally increased with increasing Al and Si contents"; carbon
  was highest in 6B and aluminum and silicon highest in 5H. Differences in
  carbon, aluminum and silicon between grades were significant (p < 0.05). [read]
- Cited background: nineteen grades from 9H to 8B (Sousa and Buchanan 2000);
  "Grade HB contain about 65% graphite by weight and the remnant clay" (Blau
  and Gardner 1996). [read; the cited papers not checked]

---

## Formulas collected

| Name | Formula | Symbols | Validity stated | Source |
|---|---|---|---|---|
| Yield stress that leaves a brushmark | τ = 4π³·σ·d·h / λ³ | σ surface tension; d mark depth; h layer thickness; λ mark spacing | d ≪ λ, h ≪ λ; gravity neglected; accurate when a/h < 0.2 | Salvant Plisson et al. [read, from page] |
| Leveling relaxation time | τ = η·w / (π·γ·f̃) | η viscosity; w wavelength; γ surface tension; f̃ a function of k·h and slip | Newtonian; amplitude ≪ wavelength | Gilormini & Teyssèdre [read] |
| Same, infinitely thick layer | τ = η·w / (π·γ) | as above | lower bound for finite thickness | Gilormini & Teyssèdre [read] |
| Final shape of a yield-stress slump | h(r) = sqrt(2·τY·(R − r) / (ρ·g)) | τY yield stress; R final radius; ρ density; g gravity | shallow, axisymmetric, horizontal plane | Balmforth et al. [read, from page] |
| Capillary length | a = sqrt(γ / (ρ·g)) | γ surface tension; ρ density; g gravity | — | Herson et al. [read] |
| Capillary number | Ca = µ·u_c / γ | µ viscosity; u_c characteristic speed | — | Herson et al. [read] |

## Measured quantities collected

| Material | Quantity | Value | Source |
|---|---|---|---|
| Zinc white 37 vol% in purified linseed oil | yield stress; G′ at 1 Hz | 430 Pa; 108,000 Pa | Salvant Plisson et al. |
| Zinc white 37 vol% in refined linseed oil | yield stress; G′ at 1 Hz | 155 Pa; 15,300 Pa | Salvant Plisson et al. |
| Zinc white 37 vol% in refined poppy oil | yield stress; G′ at 1 Hz | 540 Pa; 52,000 Pa | Salvant Plisson et al. |
| Zinc white 40 vol% in refined linseed oil | yield stress | 210 Pa | Salvant Plisson et al. |
| Zinc white 39 vol% + cobalt blue 1 vol% | yield stress | 110 Pa | Salvant Plisson et al. |
| Lead white + cobalt blue, 40 vol% pigment | yield stress | about 4–7 Pa | Salvant Plisson et al. |
| Linseed and poppy oils | viscosity | about 0.05 Pa·s | Salvant Plisson et al. |
| Linseed oil against air | surface tension | 25 mN/m (value used) | Salvant Plisson et al. |
| Van Gogh, *Le train bleu* | brushstroke depth; spacing | 85 µm; about 0.6 mm | Salvant Plisson et al. |
| Van Gogh paint layers | thickness | 20–600 µm, average about 100 µm | Salvant Plisson et al. |
| Lead white; zinc white | particle size | 1–2 µm platelets; < 1 µm | Salvant Plisson et al. |
| Model alkyd paint | viscosity coefficient; surface tension; film thickness | 0.55 Pa·s; 27 mN/m; 60 µm (converted) | Weidner |
| Model alkyd paint | yield stresses studied without evaporation | 0 to 0.0405 Pa (converted) | Weidner |
| Carbopol gel | yield stress from slump | about 50 Pa | Balmforth et al. |
| Thin-film solver | time per step | 88.0 µs at 256² to 3.1 ms at 4096² | Herson et al. |

## Not read or not recovered

- Salvant Plisson et al.: supporting information (SEM images, creep tests);
  figures 1, 2 and 7; exact cells of Table 2.
- Weidner: the nondimensional forms (manuscript pages 14 to 16); fluxes Q₂,
  Q₃ and Q_f in full; all result figures; the published version (the
  manuscript was read).
- Gilormini & Teyssèdre: sections 3 to 5 in full; the function g̃ in use.
- Balmforth et al.: part of section 3.2; sections 3.6, 4.1, 4.3 and 4.4.
- Herson et al.: supplemental derivation; validation details.
- Nuthong: Table 1 values.
- Still not obtained: Orchard 1962; Overdiep 1986; Eley's review; Kristiansen
  1992; Seeler et al. 2017; You et al. 2013.
