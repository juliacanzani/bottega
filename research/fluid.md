# Paint as a fluid: research notes

Topic: flow, leveling, mixing, drying and optical compositing of thick (oil/acrylic) and thin (watercolor/ink) paint in simulation.

These are neutral notes on what each source says. Nothing here is a plan or a recommendation.

Conventions:

- "Not stated" means the source was read and does not give the item.
- [secondary] marks a fact taken from another paper's summary, a search-result snippet, or a bibliographic record rather than from the source itself.
- [extraction] marks a formula or symbol reconstructed from a PDF-to-text conversion that dropped Greek letters or scrambled the layout. The structure is as printed; the symbol names may not be.
- Unit conversions marked "(converted)" are arithmetic added in these notes.

Contents: sources 1–8 (the assigned list), then gap sources G1–G12 (yield-stress films, coatings rheology, drying, post-2017 graphics), then the comparison table, measured-quantities table, glossary, and the not-found list.

---

## 1. IMPaSTo (Baxter, Wendt, Lin 2004)

William Baxter, Jeremy Wendt, Ming C. Lin. "IMPaSTo: A Realistic, Interactive Model for Paint." NPAR 2004.
Link: https://gamma.cs.unc.edu/IMPASTO/publications/Baxter-IMPaSTo_Print-NPAR04.pdf
Read: full text.

**Problem.** An interactive model for oil- or acrylic-like paint covering thin glazes, scumbling and thick impasto, with physically based color. The authors say they do not attempt accurate physics. They aim for "approximations which capture the high-order terms" plus heuristics (§1).

**State.**

- Canvas: a 2D uniform grid. Each cell stores pigment concentrations (up to eight pigments, in two textures) and paint volume, which is the height (§4, §5.5).
- Layers: one wet layer, plus an unlimited number of dry layers. Each is a height field ("2.5D"). The canvas itself is also a height field.
- Dry layers: at run time only their combined thickness and combined reflectance are needed. Per-layer pigment data is kept for relighting (§4.3).
- Brush: a subdivision surface over a spring-mass skeleton. It carries its own grid of per-cell pigment concentrations and volume, mapped onto the brush surface.
- Textures (Table 2): base canvas reflectance; painting reflectance (temporary); painting RGB composite; painting pigment concentrations; painting thickness (base/dry/wet); brush penetration on canvas; brush velocity (x, y, z); brush pigment concentrations; brush RGB composite; brush paint volume; undo buffer. Half-precision floats are used for nearly all of them.

**Five principles (Table 1).**

1. Paint moves in the direction pushed.
2. Paint is conserved.
3. Brush–canvas transfer requires contact and is greater when the brush is moving.
4. More paint on the brush means more deposited.
5. More paint on the canvas means more picked up.

**Algorithm (Fig. 5).** Five GPU stages: penetration mask, cell brush velocity, advect volume and pigment, deposit, pick up. An occlusion query exits early if there is no contact.

- *Advection (§4.1.1).* Solves ∂q/∂t = −(v·∇)q with a conservative flux scheme on a cell-centered grid. Each cell's column of q is translated by vΔt. An amount q|v|Δt leaves the cell and is gained by the neighbor. CFL limit: |v| < Δx/Δt. Paint volume is advected as one more scalar alongside the pigment concentrations.
- *Adhesion.* The flux is clamped so that a parameter-defined minimum quantity stays in each cell. Without this the canvas behaves "like Teflon".
- *Velocity (§4.1.2).* There is no fluid solve. Velocity is the sum of two terms, applied only in cells the brush touches:
  - v_b = one half of the brush's tangential velocity relative to the canvas (no-slip at both boundaries, so the layer spans zero to brush speed).
  - v_p = −c∇p, where p is the brush's penetration depth into the height field. This stands in for the pressure term of Navier–Stokes ("squishing").
  - The brush moves at most one cell per step, and velocity components are clamped to [−1, 1].
- *Transfer (§4.2, Algorithm 1).* Per cell, transfer is one-directional, toward whichever of brush or canvas has less paint. Here a_c is the canvas volume times the fraction the brush penetrates.
  - amount = (a_b or a_c) × XFER_FRACTION × clamp(|a_b − a_c| / EQUAL_PAINT_CUTOFF, 0, 1) × smoothstep(0.2, 0.3, ‖v‖), then clamped to MAX_XFER_QUANTITY.
  - New concentrations are a volume-weighted average.
- *Drying (§4.3).* User-triggered. A chosen fraction of the wet layer's thickness, taken from the bottom, becomes a new dry layer. Wet paint is always fully wet and dry paint fully dry. Footnote: "Technically, oil paint does not dry, but rather oxidizes."

**Color model (§5).**

- Kubelka–Munk (K-M) mixing: (K/S)_mix = Σ K_j c_j / Σ S_j c_j = (1 − R∞)² / (2R∞) (Eq. 5).
- Layer reflectance and transmittance, as printed in this paper (Eqs. 7–9): b = √((K/S)(K/S + 2)); R = 1 / (1 + K/S + b tanh(bSd)); T = bR sinh(bSd), with d the layer thickness. The dissertation prints the same equations with coth and csch in place of tanh and sinh (see source 8).
- Layer compositing (Eq. 10): R_tot = R + T²R_prev / (1 − R·R_prev), iterated from bottom to top.
- Spectral sampling: eight wavelengths. They are chosen at run time by Gaussian quadrature, using a weighting function built from the XYZ functions and the current light's spectrum. A bluish light shifts the samples toward blue.
- Shading: K-M gives the diffuse term only. Per-pixel bump mapping and Blinn–Phong specular are added on top.

**Measured values.**

| Item | Value | Where |
|---|---|---|
| Bristle width | about 80 µm | §1 footnote 2 |
| Implied minimum resolution | 250 DPI, "probably 500 DPI or more" | §1 footnote 2 |
| Reflectance samples per paint | 101, over 380–780 nm | §5.2 |
| Instrument | Photo Research PR-715 spectroradiometer | §5.2 |
| Light angle | about 60° from the sample normal | §5.2 |
| Reflectance standard | Fluorilon FW | §5.2 |
| Rig distances | ~26 cm, ~80 cm, ~90 cm | Fig. 7 |
| Mixtures measured | M = 71 | §5.3 |
| Paints measured | N = 11 | §5.3 |
| Normalization | S = 1 for Titanium White | §5.3 |
| XFER_FRACTION | 0.1 | Algorithm 1 |
| MAX_XFER_QUANTITY | 0.001 | Algorithm 1 |
| EQUAL_PAINT_CUTOFF | 1/30 | Algorithm 1 |
| Typical thin paint thickness | about 0.001 units | §4.2 |
| Typical thick paint thickness | about 0.1 units | §4.2 |
| Velocity unit | cells per timestep (maximum 1.0) | §4.2 |
| Tile size | 64×64 | §4.4 |

K and S were solved per wavelength as a quadratic program with K, S > 0 (§5.3).

**Performance (§6).** 2.5 GHz Pentium IV with an NVIDIA GeForceFX 5900 Ultra.

- 26×26 brush footprint: about 116 pipeline runs per second; 77,000 texels per second.
- 88×88 footprint: 68 runs per second; 519,810 texels per second.
- Cost is dominated by the physical model. Fast strokes are buffered and lag.
- Canvas resolution: not stated.

**Stated limitations (§7.1).** Resolution is limited by cost. The K/S fit minimizes error in K-S space, not perceptual error. K-M is an idealization, and all of Curtis et al.'s caveats apply. (The dissertation adds more; see source 8.)

**Builds on.** dAb (Baxter et al. 2001); Cockshott et al. 1992; Curtis et al. 1997; Kubelka & Munk 1931; Kubelka 1948, 1954; Haase & Meyer 1992; Meyer 1988; Johnson & Fairchild 1999; LeVeque 1992.

---

## 2. Viscous paint / "Stokes Paint" (Baxter, Liu, Lin 2004)

William Baxter, Yuanxin Liu, Ming C. Lin. "A Viscous Paint Model for Interactive Applications." CASA 2004 (also UNC TR04-006).
Link: https://gamma.cs.unc.edu/viscous/Baxter-ViscousPaint-CASA04.pdf
Read: full text.

**Problem.** Thick, impasto-like paint as a true 3D viscous fluid with a free surface, at interactive rates. The paper claims, to the authors' knowledge, the first unconditionally stable numerical method for viscous fluid with a free surface.

**State.**

- A staggered 3D grid: velocity components on cell faces, scalars at cell centers. The scalars are a volume-of-fluid (VOF) fraction f ∈ [0, 1] and color or pigment channels.
- A cell counts as fluid if f > 0.5. The surface is the f = 0.5 isosurface.
- Pigments: four or eight, stored in one or two RGBA textures.

**Equations.** 3D incompressible Stokes: ∂u/∂t = ν∇²u − ∇p + F, with ∇·u = 0 (Eq. 1). The advection term (u·∇)u is dropped as negligible at low Reynolds number. F is normally zero; the fluid is assumed "viscous enough that gravity is not a significant influence."

**Step order (§4.8).**

1. Zero the surface velocities. This approximates the free-surface no-stress condition; enforcing that condition through pressure is unstable at high ν.
2. Implicit (backward Euler) viscosity: (I − νΔt∇²)u* = uⁿ, 7-point Laplacian, solved with incomplete-Cholesky preconditioned conjugate gradient (CG).
3. Neumann pressure boundary conditions.
4. Pressure Poisson solve ∇²p = ∇·u*/Δt: 10–15 preconditioned CG iterations, then 3–4 successive over-relaxation (SOR) iterations.
5. Set surface velocities from continuity.
6. Semi-Lagrangian advection of VOF and color (back-trace one Euler step, trilinear interpolation).
7. Extract a height field and normals from the VOF field.

**Interaction.** Surface cells next to the brush take the brush's velocity as a Dirichlet boundary condition. Walls are no-slip.

**Surface filtering (§4.6).**

- Curvature-driven 7-point smoothing, with c_s = clamp((|κ| − 80)/100, 0, 1/6).
- Gradient-driven steepening, f ← f + (f − 0.5)·c_p, with c_p = max((200 − |∇f|²)/2000, 0).
- The filtering "serves to recreate some of the effects of surface tension, which is not included in our formal numerical model."

**Color.** Kubelka–Munk on GPU fragment programs; details are deferred to the technical report.

**Performance (§6).** 2.5 GHz Pentium IV.

- 2D flow: 64×64 at over 70 frames per second, with tracer particles.
- 3D flow: 32×32×16 at 20 frames per second.
- The simulation is windowed to the vicinity of the brush. Timestep value: not stated ("large time steps").

**Stated limitations (§7).** Volume is not conserved. The fluid–canvas interface, especially a porous canvas, needs more accurate modeling. The coarse resolution makes the model unsuitable for very thin layers.

**Builds on.** Harlow & Welch 1965; Foster & Metaxas 1996; Stam 1999; Carlson et al. 2002; Hirt & Nichols 1981 (VOF); Griebel et al.; Fedkiw et al. 2001.

---

## 3. Real-time oil painting on mobile (Stuyck, Da, Hadap, Dutré 2017)

Tuur Stuyck, Fang Da, Sunil Hadap, Philip Dutré. "Real-Time Oil Painting on Mobile Hardware." Computer Graphics Forum, 2017.
Link: https://tuurstuyck.github.io/assets/oilpaint_low_res.pdf
Read: full text. The layout of Eq. 2 was scrambled in text extraction.

**Problem.** Oil paint ranging from thick, shape-retaining strokes to runny, diluted paint, in real time on a tablet.

**State (§3, Fig. 3).**

- A 2.5D height field. Per cell: fluid height h, velocity (u, v), and several vertically stacked pigment layers.
- b is the height of the paper texture plus dried paint. The fluid depth is d = h − b.
- Pigment density θ = (sum of pigment amounts) / (fluid volume), per cell.
- Implementation: three pigments plus a stroke ID in one RGBA texture per pigment layer. All quantities are 16-bit half floats.
- Brush: a grayscale stamp texture plus a reservoir texture.

**Flow model (§5).** Shallow Water Equations, after Layton & van de Panne 2002:

- u_t + u·u_x + v·u_y + g_z·h_x = 0, and the same for v.
- h_t + [u(h − b)]_x + [v(h − b)]_y = 0.

Height is integrated with implicit backward Euler and semi-Lagrangian advection, using four Jacobi iterations. Velocity follows by back-substitution.

Augmentations:

- *Density-modulated gravity.* ḡ_z = (1 − Φ(θ))·g_z, where Φ = 0 for θ < α, Φ = H((θ − α)/(β − α)) for α ≤ θ ≤ β, and Φ = 1 for θ > β. H(t) = −2t³ + 3t² (smooth Hermite).
- *Viscosity.* A term ν(θ)∇²u is added, with ν interpolated linearly between ν_min and ν_max over α ≤ θ ≤ β.
- *Lateral gravity.* g_x and g_y are read from the accelerometer (Eq. 4).
- *"Surface tension".* Velocity magnitude is clamped to zero below a threshold. Gravity is ignored in cells with very little fluid (for example 1% of the maximum).
- *Pigment advection.* The brush velocity is a Dirichlet condition at the fluid surface. Each pigment layer's velocity is interpolated linearly between the surface velocity and zero at the paper. A minimum pigment residue is kept by thresholding.
- *Drying.* On user request, outside the simulation loop. Velocities are zeroed and paint moves to the static dried layer.

The authors call the viscoelastic model empirical and say it is "likely not suitable for other types of viscoelastic fluid simulations."

**Multi-layer pigments (§6).**

- Each stroke (touch-down to lift) writes into the lowest free layer.
- When all layers are full, the bottom two are merged and the rest shift down.
- When a brush moves through a cell, adjacent layers mix linearly. Repeated passes converge to a uniform mixture.
- Brush pick-up weights the layers by pressure and stiffness, or equally if there is no pressure data.

**Color and rendering (§7).**

- K-M compositing of the pigment layers. K and S come from a user-picked color by the inverted K-M equations, after Curtis et al.
- Each layer's depth is assumed to be d divided by the number of occupied layers.
- Diffuse: image-based lighting with nine spherical-harmonic coefficients.
- Specular: a Torrance–Sparrow model fitted to measured oil-paint reflectance data (Sun et al. 2007).
- Glossy reflection: Schlick's approximation with the front-camera video as the reflection map.

**Parameters (Table 1).**

| Parameter | Value |
|---|---|
| ν_min, ν_max | 10⁻⁶, 10⁻² m²·s⁻¹ |
| γ, ζ | 0.2, 0.8 |
| α | γ × maxPigment / maxMedium |
| β | ζ × maxPigment / maxMedium |
| maxPigment | 1 |
| maxMedium | 0.05 m |
| (Δx, Δy) | (1/1024, 1/768) |
| Δt | 1/45 s (1/framerate) |
| g | accelerometer, each component in [−9.81, 9.81] m·s⁻² |
| Brush replenish per stamp | 5% |

**Performance (§8.2, Table 2).** iPad Air 2, OpenGL ES 3.0, render resolution 2048×1536.

| Simulation resolution | Shader time | Total GPU time | FPS |
|---|---|---|---|
| 2048×1536 | 33.4 ms | 43.8 ms | 23 |
| 1024×768 | 8.8 ms | 20.8 ms | 46 |
| 512×384 | 2.9 ms | 16.6 ms | 60 |

- Two pigment layers at 1024×768: 45 frames per second.
- First-generation iPad Air with one layer: 30 frames per second.
- Memory: just under 19 MB for two layers, plus 6.3 MB per extra layer.
- Cost breakdown (Fig. 7, the 46 FPS case): the five slices are 30%, 27%, 18%, 15% and 10%, across height-field computation, brush stamping, rendering, advection and velocity computation. The pairing of percentage to slice could not be recovered from the text extraction.

**User study (§9).** 13 artists, 60 minutes each. System Usability Scale 85.4/100 (σ = 7.4). Multi-layer pigments and dynamic simulation were rated highest, both 4.5 ± 0.5 out of 5.

**Stated limitations (§10).** No 3D overhangs or folds. A simple stamp brush; the lack of simulated brush behavior was the artists' main complaint. Small screen. K-M is not computed volumetrically or spectrally. The viscoelastic approximation is described as "crude".

**Builds on.** Baxter 2004 and IMPaSTo (transfer model); Layton & van de Panne 2002; Stam 1999; Curtis et al. 1997; Kubelka 1948; Ramamoorthi & Hanrahan 2001.

---

## 4. Computer-Generated Watercolor (Curtis et al. 1997)

Cassidy J. Curtis, Sean E. Anderson, Joshua E. Seims, Kurt W. Fleischer, David H. Salesin. "Computer-Generated Watercolor." SIGGRAPH 1997, pp. 421–430.
Link: https://grail.cs.washington.edu/projects/watercolor/paper_small.pdf
Read: full text. Greek symbols were lost in text extraction, so parameters are identified by role.

**Problem.** Reproduce dry-brush, edge darkening, backruns, granulation, separation of pigments, flow patterns and glazing. The authors call it "empirically-based" and "by no means a strict physical simulation."

**State.** A painting is an ordered set of glazes over rough paper. Each glaze is simulated independently with three layers on a 2D grid (Fig. 3):

- *Shallow-water layer:* wet-area mask M (0 or 1); velocity u, v on a staggered grid; pressure p; concentration g_k of each pigment in the water.
- *Pigment-deposition layer:* deposited pigment d_k.
- *Capillary layer:* water saturation s and fluid-holding capacity c. Used only for backruns.
- *Paper:* a height field h, with 0 < h < 1, from pseudo-random processes. Capacity c = h·(c_max − c_min) + c_min.
- *Per pigment:* density, staining power, granularity, and RGB K and S.

**Algorithm (§4.2).** Each timestep runs MoveWater (UpdateVelocities, RelaxDivergence, FlowOutward), then MovePigment, TransferPigment, SimulateCapillaryFlow.

- *Velocities.* Shallow-water equations [extraction]: ∂u/∂t = −(∂u²/∂x + ∂uv/∂y) + μ∇²u − ∂p/∂x, and similarly for v. The update also subtracts a viscous drag term κu, and the paper slope ∇h is subtracted from (u, v) first. Forward Euler with adaptive Δt so that velocity never exceeds one pixel per step. Velocity is zeroed on the boundary of any pixel outside the mask. The authors note the solution is resolution-dependent.
- *RelaxDivergence.* Iteratively redistributes fluid until the divergence is under a tolerance, or N iterations have run.
- *Edge darkening (FlowOutward).* The mask is Gaussian-blurred with a K×K kernel to give M′. Pressure is reduced by p ← p − η(1 − M′)M (Eq. 3). This draws flow toward the edges.
- *MovePigment.* Each cell gives pigment to its neighbors in proportion to the outgoing velocity, max(0, u·g).
- *TransferPigment* [extraction]. In wet cells, down = g(1 − hγ)ρ and up = d(1 + (h − 1)γ)ρ/ω. Both are limited so that neither d nor g exceeds 1.
- *Capillary flow.* Each wet cell absorbs water at an absorption rate, up to its capacity. Cells diffuse to their four neighbors if they are above a minimum saturation and the neighbor is above a receive threshold. A cell whose saturation passes a threshold joins the wet mask.
- *Drybrush.* Pixels whose paper height is below a user threshold are excluded from the mask.

**Color (§5).** Kubelka–Munk with three (RGB) coefficients each for K and S.

- The user picks the pigment's color over white (R_w) and over black (R_b) at "unit thickness". The K-M equations are inverted: S = (1/b)·coth⁻¹[(b² − (a − R_w)(a − 1)) / (b(1 − R_w))] and K = S(a − 1), with a = ½(R_w + (R_b − R_w + 1)/R_b) and b = √(a² − 1) [extraction]. Requires 0 < R_b < R_w < 1.
- Layer: R = sinh(bSx)/c and T = b/c, with c = a·sinh(bSx) + b·cosh(bSx).
- Compositing: R = R₁ + T₁²R₂/(1 − R₁R₂) and T = T₁T₂/(1 − R₁R₂).
- Within a layer, K and S are weighted by each pigment's relative thickness. The thickness x_k is g_k + d_k.

**Parameters.**

| Item | Value | Where |
|---|---|---|
| Viscosity | 0.1 | §3 |
| Viscous drag | 0.01 | §3 |
| RelaxDivergence: N | 50 | §4.3.2 |
| RelaxDivergence: tolerance | 0.01 | §4.3.2 |
| RelaxDivergence: relaxation factor | 0.1 | §4.3.2 |
| Edge-darkening kernel K | 10 | §4.3.3 |
| Edge-darkening strength | 0.01 to 0.05 | §4.3.3 |
| Watercolor pigment grain size | about 0.05 to 0.5 µm | §2.1 |
| Color separation: m, n | 20, 3 | §6.2 |
| Brushstroke planner interval | every 30–100 steps, 2–5 repeats | §6.2 |

The Fig. 5 table gives, for 12 pigments, K and S per RGB channel plus three physical parameters. Example (Quinacridone Rose): K = (0.22, 1.47, 0.57), S = (0.05, 0.003, 0.03), and the three physical values 0.02, 5.5, 0.81. Matching these to the text's order (density, staining power, granularity) is [extraction].

**Performance.** The simulator "runs too slowly for interactive painting"; K-M compositing of many glazes is real-time. Fig. 10: 11 glazes, 2750 simulator iterations, 640×480, seven hours on a 133 MHz SGI R4600.

**Stated limitations (§5.4, §7).**

- K-M assumptions that are violated: same refractive index throughout; random particle orientation; diffuse illumination; one wavelength at a time (so not fluorescent paints); no chemical or electrical interaction between pigments. The authors find it "quite surprising" that K-M works so well.
- Backruns and wet-in-wet are modeled as two separate processes, though they are a continuum in wetness.
- No spattering. No bristle patterns. Resolution-dependent. No temporal coherence for animation.

**Builds on.** Small 1991 (cellular automaton watercolor); Foster & Metaxas 1996; Kass & Miller 1990; Dorsey et al. 1996; Haase & Meyer 1992; Kubelka 1954; Kortüm 1969; Cockshott et al. 1992.

---

## 5. Real-time simulation of watery paint (Van Laerhoven & Van Reeth 2005)

Tom Van Laerhoven, Frank Van Reeth. "Real-time simulation of watery paint." Computer Animation and Virtual Worlds 16(3–4), 429–439, 2005. DOI 10.1002/cav.95.
Link: https://documentserver.uhasselt.be/handle/1942/2083
Read: **not accessible.**

- The UHasselt document server returned a notice that access for external users is restricted, citing crawler traffic.
- The repository record lists the item as closed access with no full text [secondary].
- Unpaywall reports no open-access copy.
- A copy listed at typeset.io / scispace returned HTTP 403 and then an empty body.
- The author's 2006 PhD thesis (handle 1942/21072) sits on the same restricted server.

What other sources say about it, all [secondary]:

- It is a layered canvas model with three active layers and an unlimited number of passive layers of dried paint. One active layer handles absorption and capillary diffusion of water in the canvas. Dynamics and rendering run on graphics hardware. Layers are composited with Kubelka–Munk. Targets are watercolor, gouache and Oriental ink. (Search-result abstract snippets.)
- Stuyck et al. 2017, §2, on Van Laerhoven's 2006 thesis: it is similar to Curtis et al., uses a semi-Lagrangian method (Stam 1999) instead of a staggered grid "for better performance", and the framework is "general enough to simulate related media such as gouache and Oriental ink."
- Chu & Tai 2005, §3, on the earlier Laerhoven, Liesenborgs, Van Reeth CGI 2004 paper: "A frame rate of 25 frames per second for a canvas size of 256² with 6 processors is reported."

Equations, state variables, parameters, grid size, hardware and frame rates of the 2005 paper: not obtained.

---

## 6. MoXi (Chu & Tai 2005)

Nelson S.-H. Chu, Chiew-Lan Tai. "MoXi: Real-Time Ink Dispersion in Absorbent Paper." ACM Transactions on Graphics 24(3) (SIGGRAPH 2005), 504–511.
Link: http://visgraph.cse.ust.hk/MoXi/moxi.pdf (project host did not respond; the author's version was read from the Internet Archive snapshot of 2023-11-26). One-page SIGGRAPH 2005 sketch: https://history.siggraph.org/wp-content/uploads/2023/01/2005-Talsk-Chu_MoXi-Real-Time-Ink-Dispersion-in-Absorbent-Paper.pdf
Read: full text of the paper and of the sketch. The supplementary material was not read.

**Problem.** Eastern ink dispersing in absorbent paper: feathery patterns, light fringes, branching, boundary roughening, boundary darkening. The authors argue that "ink diffusion" is a misnomer. Dispersion is percolation of water with momentum exchange, plus pigment carried by the water. Fickian diffusion alone gives only blur (§2.3).

**State.** A three-layer paper model (§5.1):

- *Surface layer:* deposited ink that has not yet been absorbed. No flow happens here.
- *Flow layer:* where water percolates and pigments and glue are advected.
- *Fixture layer:* where settled pigment ends up.

Per lattice site, from the sketch's Tables 1–2: velocity u, v; water density in the flow layer (ρ, or "wf"); its previous value; surface water; the seep amount; blocking factor κ; nine distribution functions f₀…f₈. These are packed into four RGBA textures. Pigments (three) and glue share one RGBA texture per layer. Static textures: paper grain G (scanned thickness), alum A, pinning texture P.

**Flow model.** Lattice Boltzmann equation (LBE) on a D2Q9 lattice, using the "incompressible" variant of He & Luo 1997:

- Stream and collide: f_i(x + e_iΔt, t + Δt) = (1 − ω)f_i + ω·f_i^(eq) (Eq. 1).
- Equilibrium: f_i^(eq) = w_i[ρ + ρ₀(3e_i·u + 4.5(e_i·u)² − 1.5u·u)], with Δx = Δt = c = ρ₀ = 1. Weights w are 4/9, 1/9 and 1/36.
- ρ = Σf_i. u = (1/ρ₀)Σe_i f_i.

The authors' reasons for LBE: no Poisson solves; all operations are local; extra physics is easy to add. The flow must stay slow, which suits ink in fibers.

Modifications:

- *Variable permeability (§5.3.1).* Half-way bounce-back with a fractional blocking factor per link: f_i(x, t+1) = κ_i·f_k(x, t) + (1 − κ_i)·f_i(x − e_i, t), where f_k is the opposite direction and κ_i is the average of the two sites' κ. κ = k₁ + k₂G + k₃A + k₄g + k₅h (glue g, fixture accumulation h).
- *Viscosity.* (1/ω − 1/2)/3. ω is used only for global adjustment. Glue acts through κ, because modulating ω could not hold the flow still.
- *Free boundary (§5.3.2).* Single-phase. The advection terms in f^(eq) are weighted by ψ = smoothstep(0, α, ρ), so that nearly dry sites do not go to negative density.
- *Pinning (§5.3.3).* A dry site whose eight neighbors all have water density below a threshold is a pinning site. The threshold is σ for the four nearest neighbors and √2·σ for the diagonals [extraction: the √ sign was dropped]. The pinning site's κ is overwritten with a large value; the sketch says infinity. σ = q₁ + q₂h + q₃·lerp(G, P, smoothstep(0, ϑ, g)).
- *Evaporation (§5.3.4).* Water density is reduced at rate ε_s everywhere. The f_i that bounce back at pinned boundaries are reduced at rate ε_b. This produces edge darkening.
- *Deposition (§5.2).* The footprint is masked by max(1 − ρ/λ, m). Seep from surface to flow is φ = clamp(s, 0, π − ρ).
- *Pigment (§5.4).*
  - Supply: p_f ← (p_f·ρ + p_s·φ)/(ρ + φ).
  - Advection: back-trace y = x − u(x) for sites that are already wet; a weighted sum of incoming f_i for sites that are just becoming wet.
  - Hindrance: lerp toward the old value by a rate γ that depends on flow speed.
  - Fixture: one-way transfer to the fixture layer. The factor is max((water loss / previous water) × (1 − smoothstep(0, μ*, ρ)), η), with μ* = clamp(μ + ξg, 0, 1).

**Output enhancement (§6).** The simulation output is upsampled by hardware interpolation, then trimmed along an implicit curve derived from a tracked maximum water density, with an added roughening texture. A paper "hair" texture modulates partly soaked regions.

**Parameters.**

| Item | Value | Where |
|---|---|---|
| Paper fiber capacity π | 1 | §5.2 |
| Receptivity λ | 0.3 to 1 | §5.2 |
| Base mask m | 0.1 | §5.2 |
| Relaxation ω | 0.5 normally, up to 1.5 for more fluent flow | §5.3.1 |
| Advection weight α | 0.2 to 0.5 | §5.3.2 |
| Evaporation ε_s | 0 to 0.005 | §5.3.4 |
| Boundary evaporation ε_b | 5×10⁻⁵ | §5.3.4 |
| Soot (carbon) particle size | 10–150 nm | §2.1 |
| Upsampled output refresh | every 200–400 frames | §6.1 |
| Texture updates per step | 6 (LBE) + 6 (pigment and glue) + 1 (trimming) | §7 |
| Mean LBE fragment-program length | 29.8 instructions | §7 |

**Performance (Table 1).** Athlon XP 2600+ with a GeForce 6800 Ultra (256 MB). Measured with no concurrent brush deformation.

| Simulation resolution | Upscale (d-scale) | Output refresh interval | FPS |
|---|---|---|---|
| 256² | 1 | – | 70 |
| 512² | 1 | – | 48 |
| 512² | 3 (1536² output) | 300 frames | 44 |
| 512² | 3 | every frame | 32 |
| 512² | 4 | 300 frames | 42 |

**Color.** Three pigments (for example cyan, magenta, yellow) as concentrations. No Kubelka–Munk; incorporating it is listed as future work (§8).

**Stated limitations and future work.** Three pigments at a time. Output resolution. No K-M. Not a strict scientific simulation ("We bring in physics only to improve the digital painting experience").

**Builds on.** Succi 2001; He & Luo 1997; Dardis & McCloskey 1998 (fractional permeability); Alava et al. 2004 (imbibition and roughening); Curtis et al. 1997; Chu & Tai 2004 (brush).

---

## 7. Practical Pigment Mixing / Mixbox (Sochorová & Jamriška 2021), and spectral.js

### 7a. The paper

Šárka Sochorová, Ondřej Jamriška. "Practical Pigment Mixing for Digital Painting." ACM Transactions on Graphics 40(6), Article 234 (SIGGRAPH Asia 2021). DOI 10.1145/3478513.3480549.
Link: https://dcgi.fel.cvut.cz/wp-content/wpallimport-dist/publications/pdf/publications-2021-sochorova-tog-pigments-paper.pdf
Read: full text.

**Problem.** RGB software mixes blue and yellow to gray. K-M fixes this but normally needs per-pixel pigment channels, which existing software cannot adopt. The stated requirements: work directly on RGB with no extra channels; be fast; handle every RGB color without clipping or distortion.

**Forward model, mix(c) (§2).**

- K_mix = Σc_iK_i and S_mix = Σc_iS_i, with c_i ≥ 0 and Σc_i = 1.
- Opaque-layer reflectance: R = 1 + K/S − √((K/S)² + 2K/S).
- Saunderson surface correction: R′ = (1 − k₁)(1 − k₂)R / (1 − k₂R).
- Integrate R′ against the CIE observer and D65 over 380–750 nm to XYZ, then to sRGB.

**Method (§3).**

- *Four primary pigments:* Phthalo Blue, Quinacridone Magenta, Hansa Yellow, Titanium White.
- *unmix(RGB):* least-squares inversion of mix for the concentrations c (constrained, solved with L-BFGS-B).
- *Residual:* r = RGB − mix(c). This covers RGB colors that no pigment mixture can reach.
- *Latent vector:* z = [c₁ c₂ c₃ c₄ r_R r_G r_B], seven dimensions. The encoder F maps RGB to z. The decoder is G(z) = mix(c) + r.
- *Mixing:* kmerp(A, B, t) = G((1 − t)F(A) + tF(B)). Any weighted average of latents works the same way.
- *Surrogate pigments (§3.1):* real pigment mixtures leave the sRGB gamut. Clamping breaks invertibility and gamut compression distorts gradients. So the K and S spectra of the four pigments are re-optimized to keep all mixtures inside the RGB cube while staying close to the originals in Oklab.

**Implementation values (§3.2).**

| Item | Value |
|---|---|
| Source paints | Golden acrylics PB15:4, PY73, PR122, PW6 (Berns 2016 database) |
| Spectral sampling | 36 wavelengths, 380–750 nm, 10 nm steps |
| Surrogate optimization | 288 variables |
| Unmix solve time | up to 100 ms per color |
| Lookup tables | two 256³ tables, 48 MB each, 8-bit |
| On-disk size | 7 MB total, as two 4096×4096 PNGs |
| Runtime cost of F | two trilinear lookups and a subtraction |
| Runtime cost of G | one trilinear lookup and an addition |

The fourth concentration is stored implicitly as 1 − (c₁ + c₂ + c₃).

**Performance (§4.1).** Single-threaded C on an Intel Xeon E-2276M at 2.8 GHz. A 38-minute painting session of 2915 strokes at 2340×1654.

- Two to three times slower than RGB mixing (median 2.3×).
- Latency is mostly under 16 ms, with occasional spikes above 20 ms for large smudge brushes.

**Surrogate bias (§4.3).** The histogram of CIEDE2000 differences over 10⁶ sampled mixtures peaks around ΔE = 1.

**Stated limitations (§5, §3.3).**

- Exactly four pigments. A fifth would break the 3D-table approach and make unmixing ambiguous.
- Only homogeneous mixing of opaque paint. Alpha-blending two layers treats both as thick wet paint. K-M layer compositing for translucent glazes is future work.
- The acrylic K and S values bake in a glossy, saturated look. Simulated watercolor may come out more saturated than real watercolor.

**Adoption.** Integrated into Rebelle (Escape Motions). Code: https://github.com/scrtwpns/pigment-mixing.

**Builds on.** Kubelka & Munk 1931; Duncan 1940; Haase & Meyer 1992; Saunderson 1942; Okumura 2005; Berns 2016; Ottosson 2020 (Oklab); Briggs 2007.

### 7b. spectral.js README

Ronald van Wijnen. spectral.js (MIT license, © 2025 per README).
Link: https://github.com/rvanwijnen/spectral.js
Read: README in full (master branch). The source code was not read.

- Uses the "simplified" or single-constant Kubelka–Munk theory, with S assumed constant: F(R) = (1 − R)² / (2R) = K/S.
- An RGB color is turned into a spectral reflectance curve by weighting seven primary curves: White, Cyan, Magenta, Yellow, Red, Green, Blue. The reflectance runs 380–750 nm in 10 nm steps.
- Each color's K/S is computed from its curve. Each color gets an effective concentration C = f² · T² · L, where L is luminance, T is tinting strength (default 1) and f is the user's mixing factor.
- K/S values are summed weighted by concentration and divided by total concentration. Inverse: R = 1 + K/S − √((K/S)² + 2·K/S).
- R is converted to CIE XYZ with the CIE 1931 functions weighted by D65.
- Out-of-gamut results are mapped by OKLCh chroma reduction. 64-bit floats throughout.
- A GLSL version mixes two to four colors.
- Acknowledgments: the spectral data comes from a variation of Scott Allen Burns's LHTSS method for generating reflectance curves from sRGB. Mixbox is named as the inspiration.
- The README's only stated limitation concerns tinting strength: "there is no way to programmatically determine if a Color is too dominant as this is pure perceptual." Layering, thickness and scattering differences between pigments: not stated.

---

## 8. Baxter dissertation (2004)

William V. Baxter III. "Physically-Based Modeling Techniques for Interactive Digital Painting." PhD dissertation, UNC Chapel Hill, 2004. 269 PDF pages.
Link: the given URL (wwwx.cs.unc.edu/~geom/…/baxter04.pdf) returned 404. Read from https://www.billbaxter.com/dissertation/Baxter-dissertation.pdf.
Read: partial.

- Read: table of contents; Ch. 4 §4.4–4.12 (dAb); Ch. 5 introduction, §5.1–5.2 and §5.4.2–5.7 (Stokes Paint); Ch. 6 complete (IMPaSTo); Ch. 7 §7.3.4–7.12 (rendering).
- Not read: Ch. 1–3, §4.1–4.3, §5.3 (covered by source 2), §7.1–7.3.3, Ch. 8 (interface and haptics), Ch. 9, appendices.

Only details the short papers omit are listed.

**Paint rheology as described (§5.2).**

- Oil paint from the tube "does not begin to flow until its internal yield stress has been exceeded by shear stress." It holds a rigid cylinder shape until gravity produces enough shear stress.
- This is named viscoplasticity. Paint is also shear-thinning.
- Baxter does not model this directly. He uses a "three-regime model":
  1. Solid-like: undisturbed paint is static.
  2. High-viscosity: the Stokes solve, with constant ν.
  3. Shear-thinned: near the brush, implemented by the smoothing and steepening filters on the phase field (§5.4.4).
- Those filters "recreate some of the effects of surface tension and gravity that apply in the lower-viscosity regime."
- Viscosity: "over 10,000 centiStokes". Footnote 4 says data on artists' paints is hard to obtain and that the figure is by analogy with toothpaste (Carlson et al. 2002) and molasses.
- Reynolds number estimate: stroke speed about 0.3 m/s, brush head about 0.01 m, ν = 10,000 cSt = 10⁻² m²/s, giving Re = 0.3. Baxter calls this a conservative maximum.
- Pigment particles: 0.1–50 µm, mean 5 µm (citing Callet 1996).

**Stokes Paint system details (§5.4).**

- Canvas color update: C_new = (1 − stainpow)·C_old + stainpow·C_brush.
- Deposition: φ_new = clamp(gain_rate × ½(φ↓ + φ), 0, 1), where φ↓ is the larger of the cell and the one below it, and gain_rate is slightly above 1. Paint deposits only where there is already paint or canvas beneath.
- The brush holds one color at a time.
- Artist controls: stain power, brush permeability, maximum deposition, eraser mode.
- Drying: cells are tagged as fixed boundary with φ = 1, and the cells above are adjusted so the surface stays put.
- Canvas texture: boundary voxels approximate a height field.
- The palette is 2D.
- Limitations (§5.6): paint is not conserved, "in large part because of the semi-Lagrangian advection"; coarse resolution.
- The CG solves for pressure and viscosity are the dominant cost (§5.5).

**dAb (Ch. 4).**

- Two layers per surface. Canvas: a wet surface layer over a dry deep layer. Brush: a wet surface layer over a reservoir.
- 8-bit-per-channel textures. Tiles of 32×32.
- Transfer: Cnew = (V_r·C_i + V_l′·C_i′)/(V_r + V_l′), additive RGB.
- Optical composition: C = α·C_wet + (1 − α)·C_dry, with α = min(V_wet·O_t, 1).
- Height is shown by a 3×3 emboss kernel.
- Drying moves a fraction of wet volume to the dry layer and solves for a dry color that leaves the composite unchanged. It runs on a timed interval or on request.
- A relative height field in 8 bits stores accumulated dry height as differences from a neighbor.
- Performance (Table 4.2): 0.96 to 8.39 million texels per second across three systems and two algorithms.
- Limitation (§4.11): thickness is accumulated only after drying and is visual only. It "cannot be pushed around".

**IMPaSTo additions (Ch. 6).**

- Texture channels (Table 6.2): the canvas needs 20 channels.
- The minimum-paint clamp is presented as artist-controlled "virtual size" (the glue used to seal canvas).
- Floating-point thickness is noted as approximating a logarithmic encoding, which suits the exponential thickness terms in K-M (§6.3).
- Brush modes (§6.8): normal, no push, sponge, sponge with no push, paint marker, paint sampler, fill; and a clear-brush key that acts as an eraser.
- Additional limitations (§6.11):
  - The dynamics have no gravity, "it is possible for paint to pile up in physically impossible ways, such as a thin vertical column of fluid. In real paint this behavior would certainly exceed the yield limit of the paint, causing it to flow."
  - Baxter suggests that a diffusion model like Cockshott et al. 1992, which moves paint from cell to cell when a height-gradient threshold is exceeded, would capture this.
  - The local pressure heuristic uses no global information. It pools paint in the concavities of non-convex brushes.
  - GPU memory: 256 MB maximum at the time; no paging.
- Fig. 6.4: a cross-section of Monet's Water Lilies, cited as showing that stratified layers are a reasonable approximation.

**Rendering additions (Ch. 7).**

- Layer equations as printed here (7.8–7.10): b = √((K/S)(K/S + 2)); R = 1 / (1 + K/S + b·coth(bSd)); T = b·R·csch(bSd). The NPAR paper's text shows tanh and sinh in the same places.
- Mixture coefficients follow Duncan 1940: K and S of a mixture are convex combinations of the pigments' values.
- Measurement detail (§7.5): samples on acetate sheets, flattened with a palette knife, thick enough for complete hiding. Spacing is 4 nm. A neutral density filter was used on the standard. Several measurements per sample were averaged.
- Why eight samples (§7.7): Duncan 1949 recommends at least seven for reliable prediction. GPU vector width is four.
- Gamut handling (§7.8.1): negative RGB components are fixed by clamping toward white in RGB chromaticity space (after Fishkin 1983). Luminance overflow is clipped.
- Surface reflection (§7.8.2): Fresnel at normal incidence, ρ = ((n₂ − n₁)/(n₂ + n₁))². For air (1.0003) and linseed oil (1.5), ρ is about 4%. Specular is computed in RGB.
- Tested on GeForceFX 5900 Ultra, GeForce 5950 and GeForce 6800 Ultra. Rendering was not the bottleneck.
- Limitations (§7.11):
  - K-M assumptions that are violated: diffuse or 60° light; random particle orientation; homogeneity; smooth surface; infinite extent; isotropic scattering (forward scattering dominates in very thin or dilute layers).
  - Not modeled: varying medium or liquid content; the more matte look at high pigment-to-medium ratio; the effect of drying on surface appearance. K-M coefficients are specific to the medium they were measured in.
  - dAb's §4.7 notes, citing Mayer 1991, that real oil paint's color changes very slightly as it dries.

---

# Gap: yield-stress films, coatings rheology, drying, post-2017 work

## What the assigned sources themselves say about yield stress

None of sources 1–4, 6 or 8 implements a yield-stress constitutive law. How each handles "paint stays where it is put":

| Source | Mechanism for shape retention |
|---|---|
| IMPaSTo | Paint moves only under the brush. No gravity, no leveling. |
| Stokes Paint | The solver runs only in a window around the brush. Phase-field filters act near the brush. |
| Stuyck et al. | Gravity is scaled by 1 − Φ(pigment density). Velocities under a threshold are zeroed. |
| Wetbrush (G8) | A "dryness" scalar makes paint solid. An "oil density" scalar sets viscosity. |
| Cockshott et al. 1992 | Paint flows between cells when a height-gradient threshold is exceeded [secondary, via Baxter §6.11]. |

Baxter §5.2 and §6.11 describe yield stress in words and state that it is not modeled.

## G1. Spreading of viscoplastic droplets (Jalaal, Stoeber, Balmforth)

Maziyar Jalaal, Boris Stoeber, Neil J. Balmforth. "Spreading of viscoplastic droplets." arXiv:2010.02894 (draft in Journal of Fluid Mechanics style, 2020).
Link: https://arxiv.org/abs/2010.02894
Read: partial (abstract, §1, parts of §2–3, Table 1).

- Applied mathematics, not graphics. A droplet of yield-stress fluid spreads over a thin film of the same fluid under surface tension and gravity. It "converges to a final equilibrium shape once the driving stresses inside the droplet fall below the yield stress." A Newtonian droplet would go completely flat.
- Model: lubrication theory with the Bingham law (yield stress τ₀, plastic viscosity µ). The velocity profile is parabolic below a yield surface z = Y(r, t) and plug-like (a "pseudo-plug") above it. As τ₀ → 0, Y → h and the Newtonian film is recovered. As Y → 0 the layer stops. The evolution equation (3.1) has a flux proportional to p_r·Y²(3h − Y), with p combining hydrostatic and capillary pressure; the exact printed form was scrambled in extraction.
- Scaling for the final radius in the capillary regime: balancing σH_f²/R_f against τ₀R_f² gives R_f/L = Ω_c·J^(−1/7), where J = τ₀L/σ and L = (3V/4π)^(1/3).
- Also included: volume-of-fluid simulations with a regularized law; experiments with Carbopol.
- Table 1, Herschel–Bulkley fits τ = τ₀ + Kγ̇ⁿ for five Carbopol samples:

| Sample | n | K (Pa·sⁿ) | τ₀ (Pa) | G (Pa) |
|---|---|---|---|---|
| 1 | 0.541 | 0.834 | 1.01 | 9 ± 2 |
| 2 | 0.437 | 2.455 | 5.03 | 33 ± 2 |
| 3 | 0.448 | 4.579 | 10.82 | 57 ± 1 |
| 4 | 0.410 | 8.354 | 16.60 | 64 ± 1 |
| 5 | 0.427 | 10.080 | 25.46 | 66 ± 1 |

- The pre-wetted film was set with spacers of about 60 µm.
- Cited antecedents for viscoplastic thin-film theory: Liu & Mei 1989; Balmforth & Craster 1999; Balmforth et al. 2006; review by Balmforth, Frigaard & Ovarlez 2014. None of these were read.

## G2. Viscoplastic lines (van der Kolk, Tieman, Jalaal)

Jesse van der Kolk, Daniël Tieman, Maziyar Jalaal. "Viscoplastic Lines: Printing a Single Filament of Yield Stress Material on a Surface." arXiv:2212.13306 (2022).
Link: https://arxiv.org/abs/2212.13306
Read: partial (abstract, §I, parts of §II–III, conclusion, Table 1).

- A filament of yield-stress fluid extruded onto a pre-wetted surface spreads sideways under surface tension until the yield stress stops it. Geometrically this is the closest analogue found to a single ridge of paint.
- 1D viscoplastic lubrication equation, dimensionless [extraction]: h_t = ∂/∂x[ (1/6)(−h_xxx)·Y²(3h − Y) ], with yield surface Y = max(0, h − J/|h_xxx|). "When J = 0, we have Y = h and hence equation 5 reduces to the well-known thin film equation for Newtonian fluids."
- Solved by finite differences from the initial shape max(0, 1 − x²)³ + h∞.
- Plastocapillary number: J = τ₀L/σ. Final half-width: R_f/L = 1.59·J^(−1/5). The prefactor is from asymptotic analysis. The authors report "some discrepancy" with experiment.
- The authors note the dynamics probably differ for Herschel–Bulkley fluids with n ≠ 1, but that the final shape should be well approximated.
- Table 1, six samples (the paper text does not restate the material in the part read):

| Sample | τ₀ (Pa) | K (Pa·sⁿ) | n |
|---|---|---|---|
| 1 | 102.0 | 34.3 | 0.39 |
| 2 | 84.2 | 27.9 | 0.40 |
| 3 | 66.2 | 21.1 | 0.40 |
| 4 | 46.6 | 13.33 | 0.41 |
| 5 | 29.8 | 8.57 | 0.42 |
| 6 | 4.0 | 1.46 | 0.51 |

- Experimental conditions: surface tension taken as σ = 0.072 N/m (an upper bound); substrate speed 10 mm/s; L between 0.2 and 0.9 mm; flow rate 10–30 ml/h; Re and We of order 10⁻⁴; Bond number 0.01–0.13.
- Filaments took 7–12 s to spread fully. Elastic time scale about 0.1–1 s.
- "for a millimetric filament with a surface tension close to water, the capillary pressure is O(10 Pa)".

## G3. Real-time viscous thin films (Vantzos, Raz, Ben-Chen 2018)

Orestis Vantzos, Saar Raz, Mirela Ben-Chen. "Real-time Viscous Thin Films." ACM Transactions on Graphics 37(6), Article 281 (SIGGRAPH Asia 2018).
Link: https://mirelabc.github.io/publications/rtvtf.pdf
Read: partial (abstract, §1, parts of §2 and §4.2, conclusion).

- Graphics. Newtonian only: no yield stress and no non-Newtonian rheology appears in the parts read.
- Model: the thin-film (lubrication) equation on a planar height field, ∂u/∂t = div(M(u)∇w), with mobility M(u) = u³/3 and w = W − ε∆u (surface tension plus an external potential W such as gravity). A quadratic term is added that is "not meant to be physically accurate" but stabilizes the flow.
- Discretized as a gradient flow with local stencils. Mass is conserved exactly and the height stays non-negative.
- Performance: WebGL, 60–120 fps at up to 512×512 simulation (Full HD render) with 10–20 iterations per step on an Nvidia GTX 1050. On phones, 30 fps at 256×256 with about 10 iterations.
- Not about paint. No pigment, mixing or drying.

## G4. Strands with shear-dependent liquid (Fei, Batty, Grinspun, Zheng 2019)

Yun (Raymond) Fei, Christopher Batty, Eitan Grinspun, Changxi Zheng. "A Multi-Scale Model for Coupling Strands with Shear-Dependent Liquid." ACM Transactions on Graphics 38(6), Article 190 (SIGGRAPH Asia 2019).
Link: https://www.cs.columbia.edu/cg/creamystrand/creamystrand_reduced.pdf
Read: partial (abstract, excerpts of §1–3 and §6.1). The supplemental material, which holds the material parameters (§S14), was not read.

- Graphics, offline. The one graphics paper found that applies a Herschel–Bulkley law to something explicitly called oil paint. Fig. 1 shows "a rotating brush splashing through thick oil paint".
- Three coupled parts: strands as discrete elastic rods; bulk liquid as a continuum solved with the material point method; a reduced-dimensional surface flow on each strand with elastoviscoplastic behavior.
- An analytic plastic-flow step for Herschel–Bulkley fluids allows semi-implicit integration at larger timesteps.
- Effective viscosity of the surface flow (Eq. 5) is written in terms of yield stress τ_Y, consistency index η and flow index n.
- Numbers in the parts read: cream yield stress 1200 dyne/cm² (120 Pa, converted); shaving cream bulk modulus 1.09×10⁶ dyne/cm² and shear modulus 2.9×10³ dyne/cm². Paint's parameters are in the unread supplement. The paper cites Bochkarev et al. 2009 for paint being Herschel–Bulkley.
- Limitations (§6.1) include neglecting longitudinal surface tension on strands.
- Not a canvas or height-field model. Run times: not found in the parts read.

## G5. Salvant Plisson et al. 2014: rheology of white oil paints

J. Salvant Plisson, L. de Viguerie, L. Tahroucht, M. Menu, G. Ducouret. "Rheology of white paints: How Van Gogh achieved his famous impasto." Colloids and Surfaces A 458 (2014) 134–141. DOI 10.1016/j.colsurfa.2014.02.055.
Link: https://hal.sorbonne-universite.fr/hal-01516143v1/file/plisson.pdf
Read: **not accessible.** The HAL repository served an automated-access block page. ScienceDirect returned HTTP 403. Bibliographic data is from Crossref.

All of the following is [secondary], from search-result snippets of the paper and pages describing it:

- Measures yield stress and elastic modulus of reconstructed lead white and zinc white oil paints as a function of pigment volume fraction.
- A reference mixture of 40% pigment and 60% linseed oil by volume is mentioned.
- Zinc white paints showed much higher yield stress and elastic modulus (at 1 Hz) than lead white at all concentrations studied.
- "These limit yield stress values (respectively 120 Pa and 7 Pa) have been reported on the figure". The snippet ties these limits to separating strong impasto from smooth surfaces. Which limit is which, and how they were derived, was not verified.
- Adding calcite is suggested as a way impasto could have been obtained with lead white.

Actual yield-stress curves, rheometer protocol, and viscosities: not obtained.

## G6. Coatings literature on brushmark leveling

**Malvern Instruments white paper**, "Optimizing Rheology for Paint and Coating Applications" (© 2015).
Link: https://cdn.technologynetworks.com/TN/Resources/PDF/WP150713PaintsCoatingsRheology.pdf
Read: text up to the viscoelasticity section. The equations are images and did not extract. This is a vendor application note, not a peer-reviewed source.

- Leveling of brush or roller striations is "driven largely by surface tension forces". For a Newtonian fluid the decay of sinusoidal undulations "can be described by the so-called Orchard equation", with amplitude a, wavelength λ, coating thickness h and surface tension γ.
- Amplitude "decays exponentially with time" as a function of h³ and λ⁻⁴, "hence these are the two dominant variables." The equation itself was not recoverable from this document.
- "if the yield stress exceeds the leveling stresses, … no leveling will occur." A maximum leveling stress can be estimated, and the viscosity at that stress should be used in the Orchard equation.
- Sagging: gravity gives a linear shear-stress profile, highest at the substrate and zero at the air surface. It grows with film thickness, density and incline. Sag is prevented if an apparent yield stress exceeds the maximum stress at the substrate.
- Yield stress: static (stress to start flow from rest) versus dynamic (extrapolated from a flow curve with a Bingham, Casson or Herschel–Bulkley fit). The structure may keep rebuilding after flow stops, so the static value may be more representative. A recommended shear rate for the stress-growth test is 0.01 s⁻¹. The document's illustrative creep-test figure shows yielding at 4 Pa.
- Thixotropy: structure breaks down and recovers over finite time. Lower viscosity just after brushing "will facilitate flow out before high viscosity is regained"; too much thixotropy promotes sag and drips. Recovery can be fitted with a stretched exponential with time constant τ.
- Rotational rheometers reach shear rates "typically up to 10,000 s⁻¹".
- Higher application viscosity tends to give thicker coats and, per its reference [2] (Eley), smaller striation wavelength.

**D. E. Weidner, "Leveling of a model paint film with a yield stress."** Journal of Coatings Technology and Research 17, 851–863 (2020). DOI 10.1007/s11998-019-00260-z.
Read: **not accessible** (paywalled; Unpaywall reports no open copy). [secondary], from search snippets:

- Models the drying film as a binary mixture of volatile solvent and non-volatile resin, with a Herschel–Bulkley rheology, as a modification of the Orchard setup.
- Finds that a yield stress strongly affects leveling and that "critical yield stresses exist that can cause maximal leveling of the coating film."
- This is the closest match found to "yield-stress thin film leveling of a brushed coating". Equations and parameter values: not obtained.

**Seeler, Hager, Tiedje, Schneider, "Simulations and experimental investigation of paint film leveling."** Journal of Coatings Technology and Research (2017). DOI 10.1007/s11998-017-9934-5.
Read: not accessible. Bibliographic record only.

**Worked brushmark example** [secondary; search snippet of a document titled "Rheology and Viscometry in Coatings" on Scribd, not opened]: "the depth of the brush marks depends mainly on the leveling stress"; for "a typical τy of 0.2 Pa, the brush mark depth d for a wet coating thickness of 0.1 mm, becomes 0.06 mm."

**TA Instruments yield-stress note RH025** [secondary; search snippet]: a figure captioned as a yield stress measurement for a paint, with an onset of about 1.48 Pa. Paint type not given in the snippet.

Not obtained in primary form: Orchard 1962; Smith, Orchard & Rhind-Tutt 1961; Overdiep 1986; Eley's review.

## G7. Drying, wrinkling, cracking

**DePolo, Iedema, Shull, Hermans.** "Comprehensive Characterization of Drying Oil Oxidation and Polymerization Using Time-Resolved Infrared Spectroscopy." Macromolecules 57 (2024). DOI 10.1021/acs.macromol.4c01164. Open access (PMC11394013).
Read: abstract and keyword excerpts of the full text.

- Drying oils cure by three-dimensional free-radical polymerization, not evaporation. Time-resolved ATR-FTIR on five drying oils, with and without a PbO catalyst, at 30–70 °C.
- All oils show an induction time, attributed to natural antioxidants.
- Concentration curves point to "a phase transition similar to a gel point", after which curing slows dramatically.
- Linseed oil reaches the gel point at 65% conversion with PbO versus 89% without. Initial curing is five times faster with PbO, but the slow-stage rate constant is fifty times lower.
- One passage gives "a long reaction time on the order of 8–12 days to complete cis C=C conversion despite the presence of a catalyst". The exact sample and temperature for that figure were not confirmed in the excerpt.
- Film thickness of the samples: not found in the excerpts.

**Bury & Bratasz.** "Development of craquelure patterns in paintings on canvas." Heritage Science (2024). DOI 10.1186/s40494-024-01493-x. Open access.
Read: abstract only.

- A 3D finite-element model of glue-sized canvas on a stretcher with a stiff chalk-glue ground, subjected to a large fall in relative humidity.
- High tensile stress arises at the painting's corners. Cracks form perpendicular to the diagonal.
- Critical crack-spacing-to-thickness ratios are estimated. A thicker ground makes paintings less vulnerable to humidity variation.
- This concerns cracking of dried, aged structures driven by humidity. It is not about wet paint.

[secondary], from search-result summaries only:

- Giorgiutti-Dauphiné & Pauchard, "Painting cracks: A way to investigate the pictorial matter" (2016), is named as the main reference linking crack spacing to layer thickness and to the mechanical properties of paint and substrate. Not read.
- A drying colloidal (ceria gel) film study reports a critical thickness of about 0.6 µm below which films are crack-free, and crack spacing about ten times the film thickness above it. This is not paint.
- Manufacturer and hobbyist pages give touch-dry times for thin linseed-oil paint layers of about 18–24 hours to 2–7 days; weeks for thick impasto; "6 months to a year" or more for full cure. These are not measured data.
- Wrinkling is described qualitatively: the surface skins over while the interior stays soft. No measured wrinkle wavelengths or skin thicknesses were found.
- A review statement that hydroxide concentration in a linseed oil film plateaus between 200 and 300 hours of drying. Source chapter not read.

## G8. Wetbrush (Chen, Kim, Ito, Wang 2015)

Zhili Chen, Byungmoon Kim, Daichi Ito, Huamin Wang. "Wetbrush: GPU-based 3D Painting Simulation at the Bristle Level." ACM Transactions on Graphics 34(6), Article 200 (SIGGRAPH Asia 2015).
Link: http://www.zhilichen.com/research/wet_brush/2015-WB.pdf
Read: partial (abstract, excerpts of §1–3, results, limitations).

- Pre-2017; included because sources 3 and G9 depend on it.
- Hybrid liquid: particles near the brush, a 3D density grid elsewhere. The two are coupled through a joint pressure projection. Bristles are simulated individually.
- Per-liquid state: pigment color as a red-yellow-blue vector; a "dryness" scalar ("determines when paint liquid becomes dry and behaves as solid"); an "oil density" scalar that controls viscosity and rendering transparency. Higher oil density gives thin, flat painting; lower gives thick.
- The authors say a density field on top of a height field "has difficulty in maintaining overhanging liquid features even under high viscosity".
- Performance: 30 to 110 FPS on an Nvidia GeForce GTX TITAN X. Typical grid 4096×4096×64. Brushes of 40–600 bristles. Up to 2 million particles. One example: 210K particles at 46 FPS.
- Stated limitations: needs high-end hardware; "focused on shape fidelity, not color fidelity. Our current color mixing model is still too simple".
- No yield-stress law appears in the parts read.

## G9. Post-2017 paint-simulation work found

**Wu, Chen, Wang, Yang, Marschner.** "Brush Stroke Synthesis with a Generative Adversarial Network Driven by Physically Based Simulation." Expressive 2018. DOI 10.1145/3229147.3229150.
Link: https://www.cs.cornell.edu/~rundongwu/docs/deepbrush.pdf
Read: partial (abstract, §1, performance table, implementation notes).

- Replaces the fluid simulation with a neural network. Inputs: the existing canvas and the new stroke trajectory (with brush state from a mass-spring brush). Outputs: the height map and the color map of the new stroke.
- Trained on data from a high-fidelity offline simulator.
- Performance (Table 1; Intel i7-5930K with GTX 1080 Ti), average per stroke: 18.08 ms and 22.17 ms for the network system on two paintings, versus 24.99 ms and 57.79 ms for the tuned real-time simulator.
- Noted issues: the network slightly alters untouched background paint and this accumulates, so a dilated stroke mask is used. Strokes are evaluated in overlapping patches after the stroke completes.

**Sochorová & Jamriška 2021** (source 7): post-2017, color only.

**Vantzos et al. 2018** (G3) and **Fei et al. 2019** (G4): post-2017 fluid work, not painting systems.

Found only as titles or snippets, none read, all [secondary]:

- Stuyck's KU Leuven PhD thesis on natural media, which contains the source-3 system.
- "IMPASTO: Integrating Model-Based Planning with Learned Dynamics Models for Robotic Oil Painting Reproduction" (arXiv 2603.29315), a robotics paper that shares only the name.
- A SIGGRAPH 2024 paper "Diffusion texture painting" (Hu et al.), cited in a later arXiv paper.
- Commercial software Rebelle. It incorporates Mixbox per source 7. No technical paper on its fluid model was found.
- Yue et al. 2015 ("Continuum foam", MPM with Herschel–Bulkley), Zhu et al. 2015 ("Codimensional non-Newtonian fluids") and Nagasawa et al. 2019 (shear-thinning sauces) appear in the reference lists of G3, G4 and G8 as graphics work on non-Newtonian fluids.

## Gap summary

Does any work simulate paint as a yield-stress thin film or height field?

- **Graphics.** No paper was found that puts a Bingham or Herschel–Bulkley law on a canvas height field for a painting system. The graphics papers read either use heuristics for shape retention (sources 1–3, G8) or apply Herschel–Bulkley in full 3D or on strands (G4).
- **Applied mathematics.** Viscoplastic lubrication theory for thin films exists and gives closed-form stopping shapes for droplets and filaments (G1, G2, and the Balmforth-line references they cite).
- **Coatings.** A Herschel–Bulkley modification of Orchard leveling for a drying film exists (Weidner 2020). Only its abstract-level description was obtained.
- **Measured rheology of artists' oil paint.** One dedicated study was found (G5). It could not be read.

---

# Comparison across sources

| Source | Paint type | Layers / state | Flow model | Color model | Drying model | Substrate model | Cost / hardware |
|---|---|---|---|---|---|---|---|
| 1. IMPaSTo | Oil / acrylic, thin to impasto | One wet height field plus unlimited dry; 8 pigment concentrations and volume per cell | No solver: half brush velocity plus −c∇(penetration); conservative advection | K-M mixing and layering, 8 wavelengths chosen by Gaussian quadrature, measured paints | User-triggered; bottom fraction of wet layer becomes dry | Height field; minimum-paint clamp for adhesion | GeForceFX 5900 Ultra; 68–116 brush-footprint updates/s |
| 2. Stokes Paint | Thick oil / acrylic | 3D VOF grid plus color; all wet | 3D Stokes, implicit viscosity, pressure projection, semi-Lagrangian | K-M on GPU, 4 or 8 pigments | Cells retagged as solid boundary (dissertation) | Voxelized boundary | 2.5 GHz P4 (CPU); 32×32×16 at 20 fps |
| 3. Stuyck et al. | Oil, runny to thick | 2.5D height, velocity, N stacked pigment layers (2 shown), 3 pigments | Shallow water, implicit height; gravity and viscosity modulated by pigment density; velocity threshold | K-M layers in RGB, K/S from picked color | User-triggered; wet moves to static dry layer | Paper height plus dried paint; pigment residue threshold | iPad Air 2; 1024×768 at 45–46 fps |
| 4. Curtis et al. | Watercolor | Per glaze: shallow water, pigment deposition, capillary layers; wet mask | Shallow water with drag and paper slope, divergence relaxation, explicit | K-M in RGB, K/S from colors over white and black, glaze compositing | None as a process; each glaze is simulated separately; edge flow mimics evaporation | Height field plus capacity field | 133 MHz SGI R4600; 7 hours for 640×480 |
| 5. Van Laerhoven & Van Reeth | Watercolor, gouache, ink [secondary] | Three active layers plus passive dried layers [secondary] | Semi-Lagrangian [secondary, via thesis description] | K-M [secondary] | Not obtained | Capillary layer [secondary] | GPU [secondary]; numbers not obtained |
| 6. MoXi | Eastern ink | Surface, flow, fixture layers; D2Q9 distributions; 3 pigments plus glue | Lattice Boltzmann with fractional blocking, pinning, evaporation | Pigment concentrations; no K-M | Fixture rate rises as water is lost; evaporation rates | Grain, alum and pinning textures set permeability | GeForce 6800 Ultra; 512² at 44–48 fps |
| 7a. Mixbox | Any (color only) | RGB in, 7D latent (4 concentrations, 3 residuals) | None | K-M opaque mixing, 4 surrogate pigments, Saunderson correction, lookup tables | None | None | CPU; 2–3× the cost of RGB lerp; 96 MB tables |
| 7b. spectral.js | Any (color only) | RGB in, 38-sample reflectance | None | Single-constant K-M from synthesized spectra | None | None | JavaScript / GLSL; not benchmarked in README |
| 8. dAb (dissertation Ch. 4) | Oil-like | Wet surface plus dry deep layer; RGB and volume, 8-bit | None; footprint blending | Additive RGB; alpha by volume × optical thickness | Timed or user-triggered; fraction moved to dry layer | None (emboss only) | CPU plus OpenGL 1.1; 1–8 M texels/s |
| G1/G2. Viscoplastic lubrication | Generic yield-stress fluid (Carbopol) | 1D or axisymmetric height h and yield surface Y | Bingham thin-film equation, surface tension ± gravity | None | None | Pre-wetted flat plate | Offline finite difference |
| G3. Vantzos et al. | Generic viscous film | Height (mass per area) | Newtonian thin-film gradient flow | None | None | Flat plane, obstacles | GTX 1050; 512² at 60–120 fps |
| G4. Fei et al. | Oil paint, cream, mud and others on strands | Rods, MPM particles, reduced surface flow | Elastoviscoplastic, Herschel–Bulkley | None stated in parts read | None | None (strands) | Offline |
| G8. Wetbrush | Oil | Particles plus 3D density grid; RYB color, dryness, oil density | Hybrid particle/grid with pressure projection | RYB vector; "too simple" per authors | Dryness scalar turns paint solid | Canvas grid | TITAN X; 30–110 fps |
| G9. Wu et al. | Oil | Height map and color map | Neural network trained on simulator output | Learned | Not stated | Not stated | GTX 1080 Ti; about 18–22 ms per stroke |

---

# Measured or stated physical quantities

"Measured" below means measured by that source. Others are the source's stated estimate or citation, as noted.

| Quantity | Value | Units | Source |
|---|---|---|---|
| Bristle (hair) width | about 80 | µm | IMPaSTo §1 (stated) |
| Minimum paint resolution implied | 250, probably 500 or more | DPI | IMPaSTo §1 (stated) |
| Kinematic viscosity of oil paint from the tube | over 10,000 (by analogy with toothpaste, molasses) | cSt (1 cSt = 10⁻⁶ m²/s) | Baxter diss. §5.2 (estimate) |
| Brush stroke speed, swift | about 0.3 | m/s | Baxter diss. §5.2 (estimate) |
| Brush head size | on the order of 0.01 | m | Baxter diss. §5.2 (estimate) |
| Reynolds number of painting | 0.3 (conservative maximum) | – | Baxter diss. §5.2 (computed) |
| Oil paint pigment particle size | 0.1–50, mean 5 | µm | Baxter diss. §5.2, citing Callet 1996 |
| Watercolor pigment grain size | about 0.05–0.5 | µm | Curtis et al. §2.1 |
| Ink soot particle size | 10–150 | nm | Chu & Tai §2.1, citing Swider et al. 2003 |
| Fresnel reflectance, air to linseed oil, normal incidence | about 4 (n = 1.0003 and 1.5) | % | Baxter diss. §7.8.2 (computed) |
| Spectral measurement range and count | 380–780; 101 samples; 4 nm spacing | nm | IMPaSTo §5.2; diss. §7.5 (measured) |
| Paints and mixtures measured for K and S | 11 paints, 71 mixtures | count | IMPaSTo §5.3 |
| Simulated kinematic viscosity range | 10⁻⁶ to 10⁻² | m²/s | Stuyck et al. Table 1 (chosen parameter) |
| Gravity component range | −9.81 to 9.81 | m/s² | Stuyck et al. Table 1 (sensor) |
| Carbopol yield stress | 1.01 to 25.46 | Pa | Jalaal et al. Table 1 (measured) |
| Carbopol consistency K | 0.834 to 10.080 | Pa·sⁿ | Jalaal et al. Table 1 (measured) |
| Carbopol flow index n | 0.410 to 0.541 | – | Jalaal et al. Table 1 (measured) |
| Carbopol elastic modulus G | 9 to 66 | Pa | Jalaal et al. Table 1 (measured) |
| Printing-gel yield stress | 4.0 to 102.0 | Pa | van der Kolk et al. Table 1 (measured) |
| Printing-gel consistency K | 1.46 to 34.3 | Pa·sⁿ | van der Kolk et al. Table 1 (measured) |
| Printing-gel flow index n | 0.39 to 0.51 | – | van der Kolk et al. Table 1 (measured) |
| Filament spreading time to final shape | 7–12 | s | van der Kolk et al. §III (measured) |
| Elastic time scale of those gels | about 0.1–1 | s | van der Kolk et al. §III (measured) |
| Capillary pressure of a millimetric filament, water-like σ | order of 10 | Pa | van der Kolk et al. §I (stated) |
| Surface tension used | 0.072 (upper bound) | N/m | van der Kolk et al. §II |
| Final filament half-width law | R_f/L = 1.59·J^(−1/5), J = τ₀L/σ | – | van der Kolk et al. (theory) |
| Final droplet radius law, capillary regime | R_f/L = Ω_c·J^(−1/7) | – | Jalaal et al. Eq. 2.1 (theory) |
| Cream yield stress (simulation parameter) | 1200 (120 Pa, converted) | dyne/cm² | Fei et al. Fig. caption |
| Shaving cream bulk modulus | 1.09×10⁶ | dyne/cm² | Fei et al. footnote 2 |
| Shaving cream shear modulus | 2.9×10³ | dyne/cm² | Fei et al. footnote 2 |
| White oil paint "limit" yield stresses | 120 and 7 | Pa | Salvant Plisson et al. 2014 [secondary, unverified] |
| Reference oil paint composition | 40 pigment / 60 linseed oil | % by volume | Salvant Plisson et al. 2014 [secondary] |
| Coating yield stress, "typical" in a worked example | 0.2 | Pa | "Rheology and Viscometry in Coatings" [secondary] |
| Brushmark depth in that example | 0.06, for a 0.1 mm wet film | mm | same [secondary] |
| A paint's yield onset (type unspecified) | about 1.48 | Pa | TA Instruments RH025 [secondary] |
| Shear rate for stress-growth yield test | 0.01 | s⁻¹ | Malvern white paper |
| Upper shear rate of rotational rheometers | typically up to 10,000 | s⁻¹ | Malvern white paper |
| Linseed oil gel point, with PbO | 65 | % conversion | DePolo et al. 2024 (measured) |
| Linseed oil gel point, without PbO | 89 | % conversion | DePolo et al. 2024 (measured) |
| Time to complete cis C=C conversion (catalyzed case; conditions not confirmed) | on the order of 8–12 | days | DePolo et al. 2024 |
| Linseed film hydroxide plateau | 200–300 | hours | review chapter [secondary] |
| Crack-free critical thickness (ceria gel film, not paint) | about 0.6 | µm | [secondary] |
| Crack spacing above critical thickness (same film) | about 10× film thickness | – | [secondary] |
| Thin oil layer touch-dry time | 18 hours to 7 days | – | manufacturer / hobbyist pages [secondary, not measured] |

Not found with a primary source: measured viscosity or flow curve of an artists' oil paint; measured thixotropic recovery time of an artists' oil paint; brushmark wavelength and amplitude for artists' paint; surface tension of linseed oil or oil paint; measured wrinkle wavelengths.

---

# Glossary

- **2.5D / height field.** The paint surface stored as one height per grid cell. Cannot represent overhangs or folds.
- **Advection.** Transport of a quantity (pigment, volume) by a velocity field.
- **Bingham fluid.** Yield-stress fluid that flows with constant plastic viscosity once the stress exceeds the yield stress: τ = τ₀ + µγ̇.
- **Blocking factor (κ, MoXi).** Fractional bounce-back per lattice link; models paper permeability.
- **CFL condition.** Limit on speed per timestep for explicit advection, |v| < Δx/Δt.
- **D2Q9.** Two-dimensional lattice Boltzmann lattice with nine velocity directions.
- **Glaze.** A thin translucent layer applied over a dry one; color combines optically, not physically.
- **Herschel–Bulkley fluid.** Yield-stress fluid with power-law flow above yield: τ = τ₀ + Kγ̇ⁿ. K is the consistency index and n the flow index. n < 1 is shear-thinning.
- **Impasto.** Paint applied thickly so that strokes keep relief.
- **Kubelka–Munk (K-M).** Two-flux model of diffuse reflectance of a pigmented layer, with an absorption coefficient K and a scattering coefficient S per wavelength. Gives mixing (K and S add by concentration), thickness dependence (R and T of a finite layer), and layering (compositing formula).
- **Single-constant K-M.** Simplification that treats S as the same constant for all colorants, so only K/S is tracked.
- **Lattice Boltzmann equation (LBE).** Fluid method that streams and collides particle distribution functions on a lattice; all operations are local.
- **Leveling.** Decay of surface undulations such as brushmarks, driven mainly by surface tension.
- **Lubrication (thin-film) approximation.** Reduction of Stokes flow for a film much thinner than its lateral scale, giving a fourth-order equation for the height when surface tension drives it.
- **Orchard equation.** Coatings-literature expression for exponential decay of a sinusoidal surface profile on a Newtonian film. Depends strongly on film thickness cubed and inverse wavelength to the fourth.
- **Pinning.** A wet front held in place at a boundary site until enough water pressure builds.
- **Plastocapillary number (J).** τ₀L/σ; ratio of yield stress to capillary pressure.
- **Pseudo-plug.** Region of a viscoplastic thin film above the yield surface that moves almost uniformly in depth but is still weakly yielded.
- **Sagging.** Gravity-driven downhill flow of a coating on an inclined or vertical surface.
- **Saunderson correction.** Adjustment of K-M reflectance for reflection at the paint–air interface, with constants k₁ and k₂.
- **Scumbling.** Dragging thin, semi-opaque paint lightly so it catches only the high points of the layer below.
- **Semi-Lagrangian advection.** Tracing backward along the velocity to sample the previous value; unconditionally stable but not conservative.
- **Shallow water equations.** Depth-averaged fluid equations for a thin layer, with height and horizontal velocity per cell.
- **Shear-thinning.** Viscosity falls as shear rate rises.
- **Size / sizing.** Glue (canvas) or cellulose (paper) applied to reduce absorbency.
- **Stokes equations.** Navier–Stokes without the inertial advection term; valid at low Reynolds number.
- **Surrogate pigments (Mixbox).** Pigment spectra adjusted so every mixture stays inside the sRGB gamut.
- **Thixotropy.** Time-dependent loss of viscosity under shear and gradual recovery at rest.
- **Viscoplastic.** Behaving as a solid below a yield stress and flowing above it.
- **VOF (volume of fluid).** Per-cell fraction of fluid, used to track a free surface.
- **Wet-in-wet / wet-on-dry.** Applying paint to a wet or a dry underlayer.
- **Yield stress (τ₀, τ_y).** Stress below which a material does not flow. Static: to start flow from rest. Dynamic: extrapolated from a flow curve.

---

# Not found / not accessible

1. **Van Laerhoven & Van Reeth 2005** (source 5): full text not accessible (repository restricted, journal closed, third-party copy blocked). Only secondary descriptions recorded. The author's 2006 thesis and the CGI 2004 precursor were also not obtained.
2. **Baxter dissertation:** the URL in the brief returns 404; the author's own copy was used. Chapters 1–3, 8, 9 and the appendices were not read.
3. **MoXi supplementary material** (GPU precision notes, more implementation detail): not read. The project host was unreachable; the paper came from an Internet Archive snapshot.
4. **Salvant Plisson et al. 2014** (oil paint yield stress): blocked at HAL and ScienceDirect. The 120 Pa and 7 Pa figures are unverified.
5. **Weidner 2020** and **Seeler et al. 2017** (paint film leveling, Journal of Coatings Technology and Research): paywalled. Abstract-level snippets only.
6. **Orchard 1962; Smith, Orchard & Rhind-Tutt 1961; Overdiep 1986; Eley's review:** not obtained. The Orchard equation is recorded only as the Malvern paper describes it in words.
7. **TA Instruments application note AAN036e** (paints and coatings): the server did not respond.
8. **Fei et al. 2019 supplement** (Herschel–Bulkley parameters used for "oil paint"): not read.
9. **Balmforth & Craster 1999; Liu & Mei 1989; Balmforth, Frigaard & Ovarlez 2014:** cited by G1 and G2 as the basis of viscoplastic thin-film theory; not read.
10. **Cockshott, Patterson & England 1992** ("Modelling the texture of paint", the "wet & sticky" model): referenced by sources 1, 2, 4 and 8; not read.
11. **Bochkarev et al. 2009** (cited by Fei et al. for paint as Herschel–Bulkley): not read.
12. **Giorgiutti-Dauphiné & Pauchard 2016** (painting cracks): not read.
13. **Wrinkling of oil or alkyd films:** no primary source with measurements was found.
14. **Measured thixotropy of artists' oil paint; measured viscosity of artists' oil or acrylic paint; measured drying time versus film thickness:** no primary source found.
15. **A graphics paper applying a Bingham or Herschel–Bulkley law to a canvas height field for painting:** none found in the searches run. The searches were not exhaustive; citation-graph searches from Wetbrush and Stuyck et al. were not completed.
16. **Stuyck's PhD thesis** (KU Leuven): located, not read.
17. **Post-2017 commercial systems** (Rebelle, Adobe Fresco, and similar): no technical description of their fluid models was found.
