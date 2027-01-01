# Brush models and brush–canvas paint transfer: research notes

Neutral collection of what the sources say. Compiled 2027-01-01.

Conventions used in these notes:

- "Not stated" means the source text that was read does not give the item.
- **[secondary]** marks a statement that comes from another paper's or a web page's description of a source, not from the source itself.
- Equation numbers and section numbers are the source's own.
- PDFs were converted with `pdftotext`; where a formula was garbled by extraction this is flagged, and where possible the page image was checked.

Contents

1. Baxter & Lin 2004 — versatile 3D brush model
2. Baxter & Govindaraju 2010 — data-driven brushes
3. Chu, Baxter, Wei, Govindaraju 2010 — detail-preserving paint modeling
4. Chen, Kim, Ito, Wang 2015 — Wetbrush
5. Lu, Barnes, DiVerdi, Finkelstein 2013 — RealBrush
6. DiVerdi, Krishnaswamy, Hadap 2010 (VRST) and DiVerdi 2012 (book chapter)
7. Patents: US 8462173, US 8599213, US 9030464
8. Additional sources found by searching (palette knife, loading/depletion, dry-brush/splitting, stiffness, post-2017)
9. Comparison table
10. Glossary
11. Not found / not accessible

---

## 1. Baxter & Lin, "A Versatile Interactive 3D Brush Model" (2004)

**Citation:** William V. Baxter and Ming C. Lin. "A Versatile Interactive 3D Brush Model." Proc. Pacific Graphics 2004, pp. 319–328 (page range as cited in source 2). University of North Carolina at Chapel Hill.
**Link:** https://gamma.cs.unc.edu/BRUSH/Baxter-Lin-PG04-Submission.pdf (the file is labeled as the submission version)
**Read:** full text (all sections 1–8). Note: text extraction scrambled the column order around the start of Section 3.4; content was read but ordering of a few sentences there is reconstructed.

### Problem addressed
Simulating many kinds of Western and Oriental brushes (rounds, flats, brights, filberts, badger blenders, fan) interactively, including strokes where individual bristle marks matter, with haptic feedback tied to the simulation. The authors state brushes are "very stiff dynamical systems, due to a high stress-to-mass ratio," and hard to simulate stably with time-stepping integration (Section 1).

### Model

**Dynamics (Section 3).** The brush reaches equilibrium quickly, so dynamics are approximated by solving a static equilibrium problem every step. A brush has several *spines*; each spine is a kinematic chain of segments. Each joint i has two angles (θ_i, φ_i) from the Euler XYZ set (twist is omitted). The XYZ set is used because its singularity is at 90° rather than at the rest pose (Section 3.2).

Total energy minimized each step (Eq. 1–5):

- E(Θ, Φ) = E_s + E_f + E_d
- Spring energy: E_s = Σ_i K_i β(θ_i, φ_i)² / 2, with total bend angle β(θ, φ) = cos⁻¹(cos θ cos φ) (Eq. 12)
- Friction work: E_f = Σ_i μ |F_n,i| ‖Δx_c,i‖ (Coulomb; only joints in contact; motion over the surface within a step approximated as a straight line)
- Damping/plasticity: E_d = Σ_i D_i |Δβ_i|
- Constraint: (x_i − x_p) · n̂_p ≥ 0 (joints stay outside the canvas plane)

Solution loop (Section 3.1): (1) move the handle to the new input position; (2) move all spines rigidly with it, joint angles unchanged; (3) solve the optimization per spine with constraints; (4) repeat. Solver: SQP with BFGS Hessian approximation and an active-set treatment of the inequality constraints (Sections 3.4, 3.6).

Stiffness K_i is set higher near the ferrule than the tip. Reasons given: hairs are thinner at the tip; tight packing in the ferrule; not all hairs reach the tip (Section 3.3).

**Stiction (3.4.1).** Two states. In sticking state solve with μ_s; if the result has Δx_c,i > 0 switch to sliding and re-run with μ_k. In sliding state, if Δx_c,i < ε switch to static for the next optimization.

**Anisotropic friction (3.4.2).** E_f = (1 − η) μ |F_n| ‖Δx_c,i‖, with η = C_η · max(0, d_p · Δx̂_c,i)^k, C_η ∈ [0,1]. d_p is the preferred ("pull") direction. C_η = 0 is isotropic; C_η = 1 removes all friction in the preferred direction; k controls how sharply focused the anisotropy is. The authors note the resemblance to a Blinn-Phong specular term.

**Plasticity (3.5).** Internal friction between wet bristles is modeled as a constant resistance in joint space, F_d,i = −D_i sgn(Δβ_i). Effect: a deformed brush does not return all the way to rest, because friction exceeds spring force at small angles.

**Geometry (Section 4).** Two representations, usable separately or together:

- *Subdivision surface* (approximating Catmull-Clark), control vertices placed by matrix skinning from the spines; authored with a Blender exporter.
- *Bristle strips*: each hair is a strip of quadrilaterals (two vertices per joint). Only a few spines are simulated ("generally less than ten"); "as many as hundreds" of strips are interpolated. Interpolated bristle: p_interp(s) = Σ_i w_i p_i(s), Σ w_i = 1, w_i ≥ 0. Weights are found by minimizing Σ_i ‖p_interp(0) − p_i(0)‖² w_i² under those constraints (Eq. 17–20). Strip roots are placed randomly (along a line if the spine roots are near-collinear, otherwise within a Delaunay triangulation of spine roots).

**Paint on brush and transfer (Section 4.2.1).** Paint and attributes are texture-mapped onto the brush geometry; for strips, one row of a texture map per strip. The contact footprint is obtained by rendering the texture-mapped brush in orthographic projection from the canvas's point of view, with a clipping plane near the canvas surface culling the parts not in contact. Transfer for the surface representation is "just as in [4]" (dAb, Baxter et al. 2001); see Section 8.3 of these notes for what the thesis says about that model.

Strip-specific steps: strips are turned so the flat side faces the canvas (done on CPU each transfer step). Render order is a heuristic standing in for hair-to-hair collision: compute the principal bend direction as the mean of spine tip deflection vectors, then sort strips by root position along that direction projected on the brush cross-section.

**Haptics (Section 5).** Input via a SensAble Phantom 6-DOF device. The simulation sends the haptic thread a local force model (Taylor expansion): F(p0 + Δp) = F0 + F̃(Δp), F̃ = F̃_compress + F̃_bend, one model per spine, averaged.

### Resolution, timestep, hardware, rates
- Hardware: "1GHz Pentium IV desktop" (Section 6, as printed).
- 5 SQP iterations found sufficient for a 3-joint spine; about 100 microseconds; "up to approximately ten of these spines interactively."
- "As many as 200 bristle strips without difficulty."
- Simulation rate referred to as 30–60 Hz; haptic thread 1 kHz (Section 5).
- Canvas resolution: not stated.

### Parameters and values (Section 5, last paragraph)
These are the authors' estimates, not laboratory measurements. They reason that "a brush under 1-2 Newtons of normal force should bend nearly 90°" and derive torque over a lever arm the length of a brush head.

| Parameter | Value | Units |
|---|---|---|
| Spring stiffness K | on the order of 5–10 | N·mm/rad |
| Surface friction coefficient μ | about 0.3–0.5 | dimensionless |
| Internal friction constant D_i | maximum about 0.01 | units not stated |

Values for C_η and k: examples C_η = 0.5 and 0.8 appear in Figure 6; no recommended value stated. Values per hair type: not stated.

### Stated limitations
- Friction energy is not differentiable at Δx = 0; the BFGS approximation "at worst allows the contact point to slip slightly when friction would otherwise cause it to stick." Sub-differentials would fix this "but this introduces high overhead" (Section 3.4).
- Full hair-to-hair collision is "not currently feasible in real time" (Section 4.2); the sort heuristic may not match true depth when spines splay in different directions.
- Line-strip primitives were rejected because hardware line widths are integer pixels in image space.

### Builds on
Saito & Nakajima 1999/2000 (single-spine energy optimization); Chu & Tai 2002 (optimization-based brush, plasticity, spreading, pore resistance); Baxter et al. 2001 dAb (paint transfer, subdivision surface brush); Agrawal & Fabien 1999 (SQP code). Paint models used with it: dAb, Stokes Paint, IMPaSTo.

---

## 2. Baxter & Govindaraju, "Simple Data-Driven Modeling of Brushes" (2010)

**Citation:** William Baxter and Naga Govindaraju. "Simple Data-Driven Modeling of Brushes." Proc. ACM SIGGRAPH Symposium on Interactive 3D Graphics and Games (I3D) 2010. Microsoft Research.
**Link:** https://microsoft.com/en-us/research/wp-content/uploads/2010/02/Baxter-DataDrivenBrushes-I3D10.pdf
**Read:** full text (Sections 1–6).

### Problem addressed
Optimization-based brush simulation costs "a millisecond or more" for a head with several bristles, which takes time away from generating stroke impressions. The paper introduces the term *impression rate* (brush impressions stamped per second) and states "6000 Hz or more is desirable to prevent lag on fast stroke motions." Matching a specific real brush by tuning a few stiffness parameters is also described as difficult, as is resolving tip deformation with coarse discretization (Section 1).

### Model

**Deformation table (Sections 3.1–3.2).** Observation: "typical bristle deformations lie on or near a plane," so deformations are captured in one reference plane with two degrees of freedom: height h of the bristle root above the canvas, and angle of attack θ at the root. Each table entry is one cubic Bézier curve, stored as 3 floats: the two end tangent lengths l1, l2 and the X coordinate q of the tip. Tangent directions are fixed by the ferrule at one end and the canvas (a simple support) at the other; Z is the lookup height.

Curves were traced by hand in a vector drawing program over frames extracted from video of a real brush. Lookup is bilinear interpolation over the four nearest entries in (θ, ĥ), where ĥ is normalized height (1 = just touching, 0 = root at canvas). The curve is then rotated about Z into the plane perpendicular to the canvas that contains the root tangent. Forward-bent vs backward-bent ambiguity is resolved by looking up both α and π − α and taking the one whose tip is closer to the previous frame's tip.

The table encodes friction-free static bend equilibria ("a simply supported non-linear beam with one clamped end").

**Friction (Section 3.3).** Two reference tip positions: p_b (bend-equilibrium position from the table) and p_f (position last step, the friction-only optimum).

- E_f = μ f_N ‖p_f − x‖ (Coulomb, cone-shaped well)
- E_b = k_b ‖p_b − x‖² (small-angle approximation; represents only lateral bending in X-Y)
- Minimum lies on the line between p_f and p_b: x = p_f + ξ (p_b − p_f), with ξ = max(0, (k_b ‖p_b − p_f‖ − μ f_N) / (k_b ‖p_b − p_f‖))

x is used as the direction for the third and fourth Bézier control points; the second control point still uses the p_b direction, so friction pulls the tip but not the ferrule-end tangent.

**Skinning (Section 3.4).** Each Bézier is subdivided non-uniformly, s_o = ½s³ − (3/2)s² + 2s (more points near the tip). Mesh vertices are deformed with linear blend skinning in vertex shaders. Bone weights come from a radial-basis-function fit (kernel Φ(x,y) = ‖x − y‖, 5 samples per bone), truncated to the four largest per vertex. Per-bone matrices for multi-spine brushes come from a weighted least-squares fit with an inextensibility constraint enforced by penalty weight η_i = 500; other weights η_i = 1/(d² + 0.1) with d = sqrt(Δx²/100 + Δy²/100 + Δz²); solved by SVD, with default scaling filled in for degenerate axes.

**Tip spreading (Section 3.5).** t_spread = smoothstep(0, ½, κ) · smoothstep(π/4, π/2, θ), where κ is the brush compression ratio. Spread at the tip is 1 + t_spread (k − 1), where k is a per-brush maximum spread ratio; base of the brush has spread 1.

**Paint on brush / transfer:** not covered in this paper. The artwork shown was made "in a painting system similar to that of [Baxter et al. 2001]" (Section 4).

### Resolution, timestep, hardware, rates
- Intel Xeon 2.66 GHz CPU, NVIDIA GeForce 8800 GTS 512 GPU (Figure 7 caption).
- Single-spine brush simulated "within 10 microseconds"; "5-45x times faster than optimization-based approaches" (Section 6). Figure 6 plots time vs segment count (0–12 segments, 0–500 µs axis) for optimization vs. the data-driven method; the data-driven cost stays constant.
- Input device update rate 200 Hz (Wacom Intuos3); simulation update is tied to it. "As the brush update time exceeds 2 msec the impact on performance becomes noticeable." Figure 7 axis spans roughly 2000–16000 impressions/sec.
- Previous second-order optimization methods scale as O(n³) in segments; this method is linear.
- Canvas resolution: not stated.

### Parameters and values
| Parameter | Value | Where |
|---|---|---|
| Table size | 15 entries used; "as few as 6" (min and max height for each of three attack angles) gives reasonable results | Section 4 |
| Table authoring time | "an hour or two" by hand | Section 4 |
| k_b, μ, f_N (fixed normal force variant) | k_b = 1, μ = 0.75, f_N = 1 | Section 3.3 |
| Compression-based variant | f_N = 0.7 + 20 κ², μ = 0.2, k_b = κ | Section 3.3 |
| Inextensibility penalty | η_i = 500 | Section 3.4.2 |
| RBF samples per bone | 5 | Section 3.4.1 |

Units for k_b, f_N: not stated (they appear to be dimensionless tuning values; the paper does not say). Measured deformation curves are shown (Figure 3) for one round calligraphy brush; numeric table contents are not printed.

### Stated limitations (Section 5)
- "It is not possible to recreate every possible deformation of a real brush," because the data is a restricted set of typical deformations.
- "Does not incorporate anisotropic friction or brush plasticity."
- Internal brush friction is not modeled explicitly.
- Weight truncation to four bones "could lead to visible discontinuities, though in practice we have not observed any."

### Builds on
Saito & Nakajima 1999; Chu & Tai 2002; Baxter & Lin 2004 (friction as cone-shaped energy well); Van Laerhoven & Van Reeth 2007; shape-matching work (Müller et al. 2005; Rivers & James 2007) for the least-squares fit; Greene 1985 and Vandoren et al. 2009 as data-based predecessors.

---

## 3. Chu, Baxter, Wei, Govindaraju, "Detail-Preserving Paint Modeling for 3D Brushes" (2010)

**Citation:** Nelson Chu, William Baxter, Li-Yi Wei, Naga Govindaraju. "Detail-Preserving Paint Modeling for 3D Brushes." Proc. NPAR 2010, pp. 27–34 (page range as cited in source 4). Microsoft Research.
**Link:** https://microsoft.com/en-us/research/wp-content/uploads/2010/06/PaintModel_NPAR_2010.pdf
**Read:** full text (Sections 1–6). The deposition formula was lost in text extraction and was read from the page image (page 5).

### Problem addressed
Smearing with 3D brushes loses fine color streaks. Two causes are identified (Section 3.2):

1. Resolution/alignment mismatch between paint stored on the brush surface and paint on the canvas, so each transfer resamples.
2. Paint just deposited is immediately picked up again. "For a brush footprint that is N pixels wide, stroking will resample each pixel along the stroke about N times, essentially applying an N-iterated blurring filter to the color data."

### Pipeline (Section 3.1, Figure 4)
Per impression: (1) generate brush footprint; (2) update paint pickup from canvas content; (3) deposit paint to canvas according to footprint and pickup. The footprint is the brush geometry's depth rendered into a height field, modulated by the canvas tooth. Impressions are spaced no more than one canvas pixel apart along the stroke.

### Model

**Resolution-matched pickup map (Section 4.1).** A 2D bitmap at canvas resolution "sitting under the 3D brush," storing paint picked up from the canvas, instead of mapping pickup onto the 3D brush. The current footprint acts as a mask on it. Its center is aligned to an anchor point (centroid of bristle geometry for a brush; center of the base for a pastel stick). Its size is bounded by the diagonal of the brush's rest-pose 3D bounding box and scales with brush size. Two alignment options: kept canvas-aligned (no resampling, but picked-up paint does not stay at the same spot on the brush when the brush rotates) or rotated about its center with the brush (some resampling, but "does not happen repeatedly"). The authors conclude the rotatable map "is the best choice overall."

**Canvas snapshot buffer Ω (Section 4.2).** Before the first imprint of a stroke Ω is a copy of the canvas map. Before each later imprint Ω is updated to the latest canvas map *except* in the region covered by the pickup map at the current brush position. Pickup reads from Ω, not the live canvas. Paint deposited earlier in the same stroke (outside the current region) can still be picked up, so self-overlap works. For acute stroke corners the system takes a complete snapshot "when we detect a large change in the stroke direction." Updating Ω only at stroke start gives no self-overlap.

**Deposition (Section 5).** Strokes are rendered as a blend of the source color and the canvas map depending on the footprint height value. Source color with re-deposition of pickup:

- C_S = lerp(C_I, C_P, A_P), where C_I is the intrinsic color (pastel stick or brush loading), C_P the pickup-map color, A_P the thickness of the pickup layer, and lerp(a, b, t) = a·(1 − t) + b·t.

Without Ω, "the overlapping imprints quickly saturate the stroke to the source color" because the pickup map fills with paint just deposited.

**Ω as control.** Using the live canvas map instead of Ω gives more blending ("the impression of wet blending (when solvent is added to the paint)"); interpolating between the canvas map and Ω controls the amount.

**Streaks and ridges.** A bump texture modulates the footprint to create color streaks. "A separate texture" drives paint thickness accumulation and removal to simulate ridges. (More detail on this texture is in the related patent; see Section 7.3.)

**Paint applicators.** Pastel: non-deforming 3D stick. Oil: deforming brush from Baxter & Govindaraju 2010. With touch input the system switches to a 2D brush (static footprint).

### Resolution, timestep, hardware, rates
- 145 FPS with a 60 × 60 pixel dab on a tablet PC: AMD Turion X2 Dual-Core Mobile RM-75 2.2 GHz, ATI Mobility Radeon HD3200 (Section 6).
- GPU cost breakdown (Figure 17): brush footprint impression 70% (deformable brush) / 78% (stick); paint rendering 20% / 22%; brush deformation overhead 10% / 0%.
- Figure 18: impressions per second fall from roughly 7k to roughly 1k as brush coverage goes from 30² to 130² pixels (axis values read from the plot labels).
- Sample artworks at 2k × 1k pixels.
- Implementation: per-pixel DirectX 10 HLSL shaders; paint simulation on GPU, brush dynamics on CPU+GPU.
- Comparison test: previous method with 128 × 128 and 1024 × 1024 brush-mapped textures both showed prominent blurring. The authors estimate a brush-mapped approach would need "at least an increase of 64x higher resolution" on the canvas for comparable quality.

### Parameters
No numeric transfer rates or thresholds are given. Not stated: pickup capacity, how much thickness is moved per impression.

### Stated limitations (Sections 4.1, 5, 6)
- Picked-up paint does not stay attached to an exact spot on the 3D brush (dislocation from bristle deformation and twisting).
- Special cases such as "drawing a loop smaller than the pickup map size" are not handled.
- Only shallow ridges; no thick/impasto paint.
- No thinned, semi-transparent oil.
- "The current system uses additive RGB color space."
- Pastel deposition has no maximum deposition limit (a deliberate choice; the authors note that in reality tooth holds only so much pigment).
- No tool or surface weathering for pastel.
- "In certain parts of our paint model, we also made the simulation not strictly physical in favor of artistic control."

### Builds on
Baxter et al. 2001 (dAb two-way transfer via texture buffers); Baxter & Govindaraju 2010 (brush deformation); Van Haevre et al. 2007 and Rudolf et al. 2005 (pastel/crayon); Okaichi et al. 2008 (knife).

---

## 4. Chen, Kim, Ito, Wang, "Wetbrush" (2015)

**Citation:** Zhili Chen, Byungmoon Kim, Daichi Ito, Huamin Wang. "Wetbrush: GPU-based 3D Painting Simulation at the Bristle Level." ACM Trans. Graph. (SIGGRAPH Asia) 2015. The Ohio State University / Adobe Research.
**Link:** https://wanghmin.github.io/publication/chen-2015-wgb/Chen-2015-WGB.pdf
**Read:** full text (Sections 1–9). The supplemental document mentioned in the paper was not read.

### Problem addressed
Real-time simulation of brush, paint and canvas interaction at the level of individual bristles, including sub-pixel paint detail, within a limited per-step compute budget. Two observations drive the design (Section 1): paint motion is largely determined by brush motion; most paint is highly viscous and barely moves once the brush leaves.

### State and where it is stored
- **Bristles:** each bristle is a list of vertices; denser *samples* are placed along a cubic Hermite spline through the vertices so the gap between samples is smaller than a pixel. Each sample has a local frame (t, n, b) from the minimal-twist method. Each sample j stores a liquid load m_j, a capacity M_j, and a pigment vector c_j.
- **Particles:** liquid within distance D0 of bristles.
- **Grid:** a regular 3D grid "at the pixel level" above the canvas holding liquid density, pigment color, oil density, dryness per cell; velocity on cell faces (staggered).
- **Pigment:** a red-yellow-blue vector in every representation. Two scalars: *dryness* (when paint becomes solid) and *oil density* (controls viscosity and rendering transparency).

A footnote states that a 3D density field on top of a height field was tried and "has difficulty in maintaining overhanging liquid features."

### Algorithm per time step (Figure 4)
1. Update brush frame from user input; simulate bristle vertices; update bristle samples.
2. Simulate each particle near bristles twice (in the nearest sample's local frame and in the canvas frame) and blend.
3. Rasterize particles and bristle samples into density/velocity fields; merge with grid liquid; pressure projection on the joint velocity field; update particles and density field.
4. Liquid transfer: bristle–particle (absorption/emission), then grid–particle conversion.
5. Render.

### Key formulas

**Bristles in the non-inertial brush frame (Section 4.1, Eq. 2).** Acceleration of vertex i in the brush frame = rotated external acceleration − β_B × (rectilinear + centrifugal + Euler + Coriolis inertial terms). β_B = 1 is Newtonian; β_B = 0 forces the vertex to stay with the brush "in a position-based way." Explicit integration, then inextensibility and bending constraints by position-based dynamics. Bristle–bristle collision is replaced by a minimum vertex-density constraint (position-based density constraint).

**Fixed-point pressure projection (Algorithm 1).** Per iteration: P = αP; D = ∇·u; two Jacobi iterations on P; u ← u − ∇P. Three fixed-point iterations (six Jacobi iterations) are used, with α = 1. The authors report it converges fastest of the compared methods within the first six Jacobi iterations.

**Particle friction (Eq. 8).** f_friction = −max((1 − δ d_k)², 0) v_k, d_k = distance to solid surface.

**Two-step adhesion (Eq. 9–10).** Particle simulated in the local sample frame with inertial terms scaled by β_L (giving p′) and in the canvas frame without adhesion (giving p″). p_new = p″ + max(1 − d_B,k / D1, 0)(p′ − p″).

**FLIP/PIC velocity correction (Eq. 11).** v_new = γ ū(p) + (1 − γ)(v + ū(p) − u(p)). The updated grid velocity field is kept to the next step (unlike conventional FLIP/PIC).

**Bristle sample capacity (Section 5.1, Eq. 12–13).**
- Potential capacity from bristle density ψ: M′_j = max((1 − μ ψ(x_j)) M_max, M_min). Closer-packed bristles hold less.
- Reduction near a surface: R_j = cube root of (3 M′_j / (4π ρ0)), ρ0 = 1.0 × 10³ kg/m³; r_j = distance to grid-liquid or solid surface clamped to [0, R_j]; M_j = M′_j − ρ0 π (R_j − r_j)² (R_j − (R_j − r_j)/3) (spherical cap removed).

**Absorption (Eq. 14).** If m_j < M_j and a particle k is within R_j: m_j ← m_j + m_k; c_j ← ColorMix(c_k, c_j, m_k, m_j); particle removed. Even when saturated, color mixing with touching particles still happens ("color bleeding").

**Emission.** If m_j > (1 + ε) M_j, new particles are emitted in a fixed pattern over the bottom hemisphere of the sample, inheriting the sample's attributes and velocity. A per-step cap limits particles absorbed or emitted per sample.

**Grid–particle conversion (Section 5.2, Eq. 15–16).** Grid cells with positive density within D0 of bristles: 27 stratified candidate positions per cell become particles where interpolated density is positive; nearby cell densities are reduced by kernel-weighted particle mass. Slow particles farther than D0 are written back into the density field the same way.

**Color mixing (Algorithm 2).** Linear interpolation in RYB, then rescaling so brightness (norm with M = diag(0.241, 0.691, 0.068) in RGB) equals the interpolated brightness of the inputs. Footnote: "this model is not physically correct."

**Drying.** Each step, dryness of every grid cell increases by a small amount; above a threshold the cell is treated as solid in pressure projection (Section 4.2).

### Resolution, timestep, hardware, rates
- Intel i7-5930K 3.5 GHz, NVIDIA GeForce GTX TITAN X; implemented in CUDA; rendering in OpenGL (Sections 6–7).
- 30 to 110 FPS depending on brush size and active particle count.
- Grid typically 4096 × 4096 × 64. Grid simulation restricted to an active window, typically 128 × 128 × 32, moved each step.
- Brushes: 40 to 600 bristles; 10 vertices and 128 samples per bristle.
- Particles: 200K to 1M needed for sub-pixel detail (Section 4.3); up to 2M for a large brush (Section 7).
- Example cost breakdown (Figure 12; 210K particles, 46 FPS): grid liquid 6.5 ms (30%); particle liquid 5.2 ms (24%); grid–particle transfer 5.2 ms (24%); rendering 2.0 ms (9%); bristle–particle transfer 1.6 ms (8%); brush simulation 1.1 ms (5%).
- Time step value: not stated (described only as "large").

### Parameters (Table 1)
| Symbol | Value | Use |
|---|---|---|
| α | 1 | pressure solver (Eq. 3) |
| β_B | [0, 0.1] | bristles in brush frame (Eq. 2) |
| β_L | [0, 0.2] | particles in local frames (Eq. 9) |
| δ | 1/0.2 cm | particle friction range (Eq. 8) |
| γ | 0.8 | listed as "Blending particle positions (in Eq. 11)" |
| μ | 0.5 | bristle sample capacity (Eq. 12) |
| ε | 0.1 | sample emission epsilon |
| D0 | 1 cm | grid–particle conversion range |
| D1 | 0.3 cm | bristle–particle adhesion range |

M_max, M_min, drying increment and threshold, bristle stiffness values: not stated.

### Stated limitations (Section 7)
- Performance: "places a limit on the stroke speed"; artists skip rough sketching because fast strokes are not possible.
- Shear thinning of real paint is not modeled.
- Deposition and mixing depend on dense particles; lower density gives "dirty color mixing or noisy surface artifacts."
- Incompressibility is not strictly achieved; particle clustering makes the surface bumpy under jittery brush motion.
- Requires high-end graphics hardware; low-end results "not satisfactory yet."
- "Focused on shape fidelity, not color fidelity"; the color model is "still too simple."
- Temporal discontinuity between particle rendering and volume rendering, "noticeable only in closeup views."
- Future work listed: bristle softening when wet, surface tension, watercolor and wet-canvas percolation.

### Builds on
Position-based dynamics (Müller et al. 2007) and position-based fluids (Macklin & Müller 2013); FLIP/PIC (Harlow 1964; Brackbill & Ruppel 1986; Zhu & Bridson 2005); semi-Lagrangian advection (Stam 1999); DiVerdi et al. 2010 (non-inertial brush frame, as described by Wetbrush); Gossett & Chen 2004 (RYB mixing). An earlier GLSL level-set prototype of theirs is described and contrasted (Section 7).

---

## 5. Lu, Barnes, DiVerdi, Finkelstein, "RealBrush" (2013)

**Citation:** Jingwan Lu, Connelly Barnes, Stephen DiVerdi, Adam Finkelstein. "RealBrush: Painting with Examples of Physical Media." ACM Trans. Graph. (SIGGRAPH) 32(4), 2013. Princeton University / Adobe Systems / Google.
**Link:** https://gfx.cs.princeton.edu/pubs/Lu_2013_RPW/Lu_2013_RPW.pdf
**Read:** full text (Sections 1–8).

### Problem addressed
Reproducing arbitrary physical media (oil, watercolor, plasticine, charcoal, pastel, marker, lip gloss, toothpaste, glitter, etc.) without writing a per-medium simulation. There is no brush model and no physical paint model: strokes and stroke interactions are synthesized from scanned photographs of real marks.

### Model

**Factorization (Section 3).** Four bases: *shape* (silhouette and texture of an isolated stroke), *smear* (new stroke crossing wet paint, bidirectional transfer), *smudge* (modifying paint on canvas without adding pigment), *composite* (optical combination of overlaid colors). The paper implements shape, smear and smudge; composite is left as future work. The authors say this reduces library size "from n⁴ to 4n."

**Stated assumptions.**
- *Stroke causality:* touched pixels are not modified after the stroke passes (excludes watercolor backruns).
- *Effect locality:* a stroke's effect does not extend beyond its silhouette.
- *Recursion:* each new stroke interacts with a single flattened canvas raster, not the ordered stroke history.

**Libraries (Section 4).** Shape library: typically 20–30 isolated strokes per medium, each with a user-drawn spine, automatically extracted outline, ribs, 30–100 samples t = {x, l, r}, and a (u, v) parameterization (u ∈ [0,1] along spine, v ∈ [−1,1] across) interpolated with multilevel B-splines. Stored: grayscale intensity, vector representation, uv map. Smear and smudge libraries: 10–20 pairs of crossing strokes each, photographed; the user supplies spines and binary foreground/background masks.

- Overlap region Ω = F ∩ B; trailing region Ψ = parts of F \ Ω downstream of Ω; interaction region Π = Ω ∪ Ψ, vectorized as eight polylines.
- *Smearing operator:* a 1-channel texture giving the fraction of background paint (0–100%) per pixel; exemplars use red foreground over blue background and the operator is "one minus the blue channel."
- *Smudging operator:* inverse intensity as amount of background pigment, plus a blending attenuation mask made by blurring three sides of Ω.

**Single stroke synthesis (Section 5).** Piecewise matching of library segments to the query path (nearest-neighbor candidates + dynamic programming, from Lu et al. 2012), using turning angle, stroke width, distance to endpoints and sampled appearance. Segments are warped by the uv parameterization and merged by alpha blending (default), graph cut with gradient-domain compositing, or an offline texture-synthesis module adapted from image melding. Color: the exemplar supplies lightness L; for target color (L_t, a_t, b_t) in CIELAB, L_f = L, a_f = α a_t, b_f = α b_t, α = (100 − L)/100.

**Stroke interaction (Section 6).**
1. Overlap regions Ω_t = Q_t ∩ C_t (query mask ∩ coverage mask); long regions cut at cusps; small ones discarded.
2. Match each to an exemplar using a 50 × 50 two-channel feature square (background alpha matte; mask of surrounding strokes), L2 distance.
3. Vectorize the query interaction region; trailing length L(Ψ_query) = L(Ω_query) · L(Ψ_exemplar)/L(Ω_exemplar).
4. Integrated background color per pixel: C_b = Σ w_i c_i / Σ w_i over painted pixels upstream along the spine with the same v, w_i = 1/(du(p_i, p_c) + ε), ε = 0.06.
5. Smear: C_p = α C_b + (1 − α) C_f with α from the warped smearing operator; multiple interaction regions composited recursively in order of u.
6. Smudge: no foreground stroke; alpha from the warped smudging operator, color C_b, attenuated at the boundary.

### Resolution, timestep, hardware, rates (Section 8)
- 1000 × 1000 canvas: 0.5 to 1 second per stroke, depending on stroke length and library size.
- Unoptimized single-core C++. Texture synthesis "takes minutes per stroke" (parts in MATLAB).
- Synthesis happens on mouse-up (whole stroke needed).
- Per-stroke cost is constant in number of existing strokes and depends heavily on canvas resolution.
- Hardware model: not stated.

### Measured values
User studies on Amazon Mechanical Turk, 139 unique subjects, two-alternative forced choice (real vs synthetic; 50% = indistinguishable). Table 1:

| Study | Naive method, correct/count | RealBrush, correct/count |
|---|---|---|
| 1: single stroke | 462/736 (63%) | 360/736 (49%) |
| 2: smearing | 703/760 (93%) | 487/760 (64%) |
| 3: smudging | 673/688 (98%) | 413/688 (60%) |

Other numbers: roughly 20 strokes of varied thickness/curvature are "enough to avoid noticeable repetitions"; texture-synthesis index mask threshold τ = 1/4; rotation windows 30° interior, 10° boundary.

### Stated limitations (Section 8)
- Smears and smudges "often look plausible, but are not indistinguishable from real examples," attributed largely to color mixing (simple alpha blending; hue shifts not reproduced).
- Only exemplar lightness is used, so color variation within an exemplar (e.g., sparkles) is lost.
- No handling of lighting artifacts in captured exemplars (shadows on thick media, speculars on wet media).
- Foreground stroke silhouette is never altered by interaction, giving "an artificially clean look" for some media.
- Strongly textured media such as toothpaste are not handled well in smudging.
- "Scribble strokes" (self-overlapping strokes) are not supported.
- Appearance is "harder to predict or control": a small path change can select different exemplars.
- Watercolor backruns and effects outside the silhouette are excluded by assumption.

### Builds on
Lu et al. 2012 (HelpingHand) for sequence matching; Ando & Tsuruno 2010 and Kim & Shin 2010 (stroke-image synthesis); Darabi et al. 2012 (image melding); Kwatra et al. 2003 (graph cuts); Hjelle 2001 (MBA library).

---

## 6. DiVerdi et al.

### 6.1 DiVerdi, Krishnaswamy, Hadap, "Industrial-Strength Painting with a Virtual Bristle Brush" (2010)

**Citation:** Stephen DiVerdi, Aravind Krishnaswamy, Sunil Hadap. "Industrial-strength painting with a virtual bristle brush." Proc. ACM VRST 2010, pp. 119–126. DOI 10.1145/1889863.1889889. Adobe Systems.
**Links:** https://doi.org/10.1145/1889863.1889889 ; https://research.adobe.com/publication/industrial-strength-painting-with-a-virtual-bristle-brush
**Read:** abstract only (from the Adobe Research page). The paper is closed access (Unpaywall reports no open copy); no author-hosted PDF was found.

What the abstract says: a new 3D brush model "with associated algorithms for stroke generation and bidirectional paint transfer that is suitable for professional use"; it "can reproduce arbitrary brush tip shapes and can be used to generate raster or vector output"; achieved by "an efficient formulation of bristle behaviors as strand dynamics in a non-inertial reference frame"; integrated into "major commercial painting and vector editing applications" and given to professional artists.

What other papers say about it **[secondary]**:
- Wetbrush (source 4): DiVerdi et al. "simulated 3D brush bristles in a non-inertial brush frame, but handled paint and the actual painting process in 2D"; it "model[s] a bristle brush but ignore[s] the simulation of 3D paint completely."
- Wu et al. 2018 (Section 8.5): "DiVerdi et al. [2010] modeled individual bristles as discrete elastic rods."

Model details, parameters, frame rates, limitations: not accessible. Two Adobe patents by the same inventors describe paint loading (Sections 7.1–7.2 below) and a bristle brush model (Section 8.6 below); whether they match the paper's content was not verified.

### 6.2 DiVerdi, "A Brush Stroke Synthesis Toolbox" (2012)

**Citation:** Stephen DiVerdi. "A Brush Stroke Synthesis Toolbox." Chapter in *Image and Video-Based Artistic Stylisation*, Computational Imaging and Vision series, Springer London, published 2012-10-30 (per Unpaywall record). DOI 10.1007/978-1-4471-4519-6_2.
**Links:** https://doi.org/10.1007/978-1-4471-4519-6_2 ; https://research.adobe.com/publication/a-brush-stroke-synthesis-toolbox
**Read:** abstract only. Closed access; no open copy found.

What the abstract says: surveys approaches to generating brush strokes: simulation ("considering mesh and spline based models and physical and data-driven dynamics"); acquisition of "the dynamic shape of real bristle brushes during strokes" and playback driven by user input; and combining discrete instantaneous brush shapes into a continuous stroke by "stamping and sweeping, with both raster and vector output capabilities."

---

## 7. Patents

Status and expiry lines below are copied from Google Patents pages fetched 2027-01-01. Google states on each page that legal status "is an assumption and is not a legal conclusion." The detailed descriptions of US 8462173 and US 8599213 are textually identical from "DETAILED DESCRIPTION OF EMBODIMENTS" onward (checked by diff); they differ in abstract, summary and claims.

### 7.1 US 8462173 B2 — "System and method for simulation of paint deposition using a pickup and reservoir model"

**Link:** https://patents.google.com/patent/US8462173B2/en
**Read:** abstract, background, summary, detailed description through the auto-clean/auto-fill section (the closing paragraphs on FIGS. 22–26 and the generic computer-system description were skimmed by first lines only); claims 1–9 in full, remaining claims by their distinguishing text.

- **Inventors:** Stephen J. DiVerdi, Sunil Hadap, Aravind Krishnaswamy
- **Original assignee:** Adobe Systems Inc. **Current assignee:** Adobe Inc.
- **Priority date:** 2009-09-30 (provisional 61/247,366). **Filed:** 2010-08-25. **Granted:** 2013-06-11.
- **Status shown:** Active. **Adjusted expiration shown:** 2031-08-12.
- **Family (as listed on the page):** US 8599213 (this family), US 8654143 "System and method for non-uniform loading of digital paint brushes" (expiry shown 2031-03-27), US 20130120394 A1 "…Automatic Brush Cleaning and Filling Modes" (shown as Abandoned).

**What the description says**

*Prior model it contrasts with.* Baxter's 2004 PhD thesis models paint on a brush as a reservoir and a surface layer; paint flows between surface and canvas, and from reservoir to surface. The patent says a limitation is that "paint moves between the layers with a constant flow rate," so "the picked up paint always makes the same length of dirty stroke, regardless of how much paint is actually picked up."

*Two buffers.* A *reservoir buffer* (paint in the belly of the brush tip; the "set color") and a *pickup buffer* (paint picked up from the canvas during strokes). Each cell stores a color and an amount. Amount can be in units of pixels: "a reservoir buffer cell that stores a value of 500 for the amount of paint may be able to mark 500 pixels on the digital canvas before it is depleted." The pickup buffer may have smaller capacity than the reservoir. Both buffers map to the brush the same way; for a bristle brush, each bristle maps to one column in each buffer and positions along the bristle map to cells in the column. The mapping also works for a 2D stamp or 3D mesh brush.

*Flow.* "Paint does not flow from the reservoir to the pickup." Both buffers deposit directly to the canvas; the canvas feeds only the pickup buffer.

*Per time step (FIGS. 5A–5C).*
1. Determine the contact area; only cells in contact are processed.
2. Pick up paint from the contact area; canvas paint is reduced by the amount picked up.
3. If the pickup cell was empty, store the picked-up color and amount. Otherwise mix with existing pickup paint "based on the pickup flow rate, the amount of paint already in the pickup buffer, and the amount of paint that was on the canvas."
4. Compute deposit from the *brush flow rate*, pickup amount and reservoir amount. Default: if pickup amount ≥ brush flow rate, deposit only from pickup. Otherwise deposit pickup until depleted, then reservoir, until the total equals the brush flow rate.
5. Mix the deposit with paint already on the canvas.
6. Reduce each buffer by what it deposited.

*Worked example in the text.* With the earlier single-surface-layer approach, 10 units of white plus 1 unit of picked-up red gives light pink for the rest of the stroke. With two buffers, red is smeared for a short distance and then the stroke returns to white; more picked-up red gives a longer smear.

*Three parameters (also the subject of US 8599213).* See 7.2.

*Non-uniform loading.* Sampling the canvas region under the brush copies its color distribution into the reservoir buffer (single-fill or continuous-fill while dragging) without removing paint from the canvas and without loading the pickup buffer.

*Auto clean / auto fill.* Two toggles applied between strokes give four states: both off (behaves like a physical brush); clean only (each stroke starts empty, acting as a blender/smudge); fill only (reservoir refilled, pickup kept, for dirty strokes); both on (fresh clean strokes).

No formulas, numeric flow rates, resolutions or performance figures are given.

**What the claims cover, in plain words**
- *Claim 1 (method):* receive a brush stroke; apply virtual paint to the affected canvas pixels from a pickup buffer and/or a reservoir buffer (reservoir = paint in the belly of the brush, pickup = paint picked up during strokes); compare the amount in the pickup buffer to the brush flow rate, and if the pickup amount is greater than or equal to the flow rate, deposit from the pickup buffer and none from the reservoir; store the modified image.
- *Dependent claims 2–9:* buffer elements hold color for an amount of paint; mixing pickup and reservoir paint to compute the deposit; mixing deposit with paint already on canvas; transferring paint from canvas to the brush model during the stroke with the pickup buffer increased and the canvas decreased; mixing newly picked-up paint with earlier picked-up paint; bristle brush with each bristle mapped to a column in each buffer and locations along a bristle mapped to elements; columns or elements differing in color or amount.
- *Claims 10–19:* the same as a system and as a storage device.

### 7.2 US 8599213 B2 — "System and method for simulating paint brush strokes using configurable wetness, drying, and mixing parameters"

**Link:** https://patents.google.com/patent/US8599213B2/en
**Read:** abstract, summary, claims 1–9 and 15–16 in full; detailed description as for 7.1 (identical text).

- **Inventors:** Stephen J. DiVerdi, Aravind Krishnaswamy, Jerry G. Harris, Sunil Hadap, Walter Michael Shaw
- **Original assignee:** Adobe Systems Inc. **Current assignee:** Adobe Inc.
- **Priority date:** 2009-09-30. **Filed:** 2010-08-25. **Granted:** 2013-12-03.
- **Status shown:** Active. **Adjusted expiration shown:** 2031-02-28.

**What the description says about the three parameters**

| Parameter | What it controls | Examples in text |
|---|---|---|
| Drying rate ("dryout", "load") | How quickly paint being deposited dries out on the brush, and so the stroke length possible. High = short strokes; low = long strokes. | FIG. 10 strokes made at 10%, 50%, 85%. May differ per bristle; bristles in contact for different durations run out at different times. |
| Canvas wetness | How much paint is picked up from the canvas during a stroke. Low = little pickup, little streaking. | FIG. 11: five strokes with increasing wetness over existing paint. |
| Pickup mix ratio ("mix") | How much picked-up paint is mixed with paint already on the brush when re-deposited. | Reservoir white over wet red: 50% → pink smear until red is depleted, then white; 10% → very light pink lasting longer; 0% → no picked-up paint re-deposited (all white); 100% → only picked-up paint deposited (all red). |

The text says a low mix ratio gives "a long, faint streak" and a high one "a short, intense streak." Defaults may be preset per paint type (e.g., oil vs watercolor). Canvas wetness and pickup mix ratio may be mapped to another input channel such as pressure. The mix ratio can also apply to a brush model without a separate pickup buffer.

**What the claims cover, in plain words**
- *Claim 1 (method):* a virtual brush modeled with a reservoir buffer and a pickup buffer; obtain values for one or more of drying rate (affects stroke length), canvas wetness (affects amount picked up), pickup mix ratio (affects whether picked-up paint is mixed with other paint on the brush when re-deposited); apply the stroke so that paint is deposited concurrently from both buffers, independently, with at least some reservoir paint deposited without first being loaded into the pickup buffer; the effect depends on the obtained values; store the image.
- *Dependent claims:* mix ratio indicates amount of other brush paint mixed with picked-up paint; more reservoir paint mixed when the ratio is high than when low (as worded in claim 3 and in the summary; the detailed description says the reverse: "Lowering the pickup mix ratio may result in more paint being mixed from the reservoir buffer"); shorter stroke at high drying rate; more pickup at high canvas wetness; values may be defaults per paint type or user-configurable; in a bristle brush model the values may differ between bristles.
- *Claims 9–19:* system and storage-device versions.

### 7.3 US 9030464 B2 — "Simulating painting"

**Link:** https://patents.google.com/patent/US9030464B2/en
**Read:** abstract, background, summary, all 20 claims, and the detailed-description paragraphs on the brush component and paint component (FIGS. 3–7 and 9). Generic system paragraphs were skimmed.

- **Inventors:** William Valentine Baxter III, Siu Hang Chu, Naga K. Govindaraju
- **Assignee:** originally assigned to Microsoft Corporation (2010-04-08); assigned to Microsoft Technology Licensing, LLC (2014-12-09), which is listed as current assignee.
- **Priority/filing date:** 2010-04-08. **Granted:** 2015-05-12.
- **Status shown:** Active. **Adjusted expiration shown:** 2031-11-24.

**What the description says.** It combines the content of sources 2 and 3: a deformation table of measured brush deformations (same 3-float Bézier entries, bilinear lookup, friction treatment) and the resolution-matched 2D pickup map with canvas snapshot buffer Ω. Details beyond what the NPAR paper states:

- *Pickup map update.* As the brush moves, each pickup-map cell is checked for full capacity. If not full and there is paint on the canvas beneath, the canvas color is blended with the pickup color and the pickup cell's thickness is increased. Canvas thickness "can remain the same or can be decreased." Pickup thickness is reduced "gradually to simulate consumption," which lets the map accept new pickup and produce trails when smearing over blank canvas.
- *Deposition.* Same formula C_S = lerp(C_I, C_P, A_P). The amount of source color blended with the canvas depends on the footprint value; low brush height-field values are more modulated by canvas tooth; the height field can be remapped (texture diminished for oil, emphasized for pastel).
- *Smearing tool.* Treats input as "a deposition with just the paint pickup," using pickup thickness modulated by the tool footprint as the deposited amount.
- *Ridges.* A "streak map" texture with white and black spots on a 0.5 gray background: paint thickness accumulates on white spots and is reset to a base value on black spots, so a new stroke over an old one "would have room to accumulate ridges." The streak map can be canvas-aligned or brush-aligned; when brush-aligned, texture coordinates are scaled to compensate for brush deformation, with anisotropic filtering.

**What the claims cover, in plain words**
- *Claim 1 (device):* a canvas with a paint map whose cells hold color and amount of paint; a brush component producing a 3D model of a tool in contact with the canvas, with a footprint where it touches; a paint component that generates a 2D pickup map for the footprint whose cells hold color and amount of paint on the tool, with the pickup map's resolution matching the paint map's, and that updates pickup cells from paint-map cells as the tool moves.
- *Dependent claims 2–12:* tool is a paintbrush; footprint from a rendered brush height field modulated by a canvas tooth height-field texture; pickup map center aligned with an anchor point of the 3D model; pickup map scaled with tool size; pickup update blends paint-map color with pickup-map color; depositing from the pickup map onto the paint map; depositing using a snapshot buffer that is a previous version of the paint map; oil or pastel; data-driven brush model; friction measure.
- *Claim 13 (method):* sensor data gives tool orientation; access a deformation table of previously captured deformations; generate the 3D model from it; find the footprint; generate a matching-resolution 2D pickup map; on movement, update paint map and pickup map bi-directionally to simulate blending.
- *Claim 17 (memory):* select a paintbrush; build a 3D model from sensor data and previously observed deformations; find the footprint; position a 2D pickup map at canvas resolution over the footprint; update the pickup map from the paint map as the tool moves.
- *Claims 18–19:* smearing, where the paint map is updated based solely on the paint map. *Claim 20:* deformation table indexed by observed deformations at various orientations.

---

## 8. Additional sources found by searching

### 8.1 Palette knife

**Okaichi, Johan, Imagire, Nishita, "A virtual painting knife" (2008).** The Visual Computer 24(7), pp. 753–763. DOI 10.1007/s00371-008-0257-5. https://link.springer.com/article/10.1007/s00371-008-0257-5
**Read:** not accessible (closed access; Unpaywall reports no open copy). Everything below is **[secondary]**.

- Chu et al. 2010 (source 3): Okaichi et al. "simulated thick oil paint with a two-way transfer model similar to [Baxter et al. 2004a] along with a 3D painting knife model"; pickup is stored "as vertex data on the brush surface mesh"; it is among the prior methods in which "paint just deposited is immediately picked up again."
- Wetbrush (source 4): Okaichi et al. "studied the simulation of painting knifes and their interactions with height-field-based paint."
- Stuyck et al. 2017: "simulated thick oil paint with a two-way transfer model along with a virtual palette knife."
- Search-result summary of the Springer abstract: a system that models a painting knife and pigments to produce impasto-style oil painting, with a real-time method for the knife's interaction with paint on canvas. An earlier 2007 poster by the same authors, "A 3D Painting Knife Model for Interactive Oil Painting," is listed on J-STAGE (not read).

Other palette-knife mentions in sources that were read: Chu et al. 2010 lists "palette knife" among 3D applicator models whose pickup is mapped to geometry; Baxter's thesis mentions a palette knife only as a physical tool used to flatten paint samples. No other palette-knife simulation paper was found.

### 8.2 Chu & Tai, "An Efficient Brush Model for Physically-Based 3D Painting" (2002) — splitting, plasticity, dry brush, ink depletion

**Citation:** Nelson S.-H. Chu and Chiew-Lan Tai. Proc. Pacific Graphics 2002. HKUST.
**Link:** https://cse.hkust.edu.hk/VCB/PG02.pdf
**Read:** partial (abstract; Section 2 previous work; Section 3 brush anatomy; Section 4.1 tuft geometry and splitting; start of 4.2; Section 4.3 ink loading and depositing; Section 5 implementation; Section 6). The energy-function details in 4.2.2–4.2.4 were only skimmed.

- *Brush physics described (Section 3).* Chinese brushes are classed as hard, soft and combination by hair type, "each of which has different stiffness and degree of absorbent"; no numeric values. A wet brush forms a single tuft with a fine tip "because the attraction force of water molecules is large enough to pull all the bristles together." As the brush dries while depositing ink, "the tip of the tuft starts to split into two or more tips." This, "together with lessen ink loading, provides the condition for producing the flying-white effect." The authors observe "a small number (at most five) of tufts suffice for most painting process."
- *Model.* Skeleton (spine nodes plus lateral nodes for flattening/spreading) and a swept-ellipse surface, deformed by constrained energy minimization with SQP. Cross-section area is conserved: minor radius c = 2r² / (a + b + r_left + r_right).
- *Splitting.* "With a single tuft, it is not possible to model bristle splitting geometrically." An alpha map makes part of the brush surface transparent to produce split footprints.
- *Plasticity.* A "zero-shifting" method shifts the minimum-energy bend angle away from zero by a plasticity parameter α, which "may be automatically adjusted according to the current wetness of the brush."
- *Pore resistance.* Extra resistance when the slanted tip is pushed against paper pores.
- *Ink loading and depositing (Section 4.3).* Ink and moisture are stored at each tuft node; a color gradient can be loaded. The footprint is the orthographic projection of the part of the brush surface penetrating the paper plane, rendered with OpenGL clipping. Ink/water values are transferred from the penetrating tuft surface to the footprint area. Ink can either be subtracted from the tuft or held constant. "As the ink level gradually lowers, the tuft alpha map is modified to reflect the consumption of ink, mimicking the effect of a dry brush."
- *Performance.* 25 frames per second on a 1 GHz Pentium III with NVIDIA GeForce2 Pro; SQP iterations per frame "below 10"; written in Object Pascal (Delphi 6).
- *Stated future work.* Ink diffusion; "taking into account the paper texture would also make the dry-brush effect more realistic."

### 8.3 Baxter PhD thesis (2004) — brush loading and the dAb two-layer transfer

**Citation:** William Valentine Baxter III. "Physically-Based Modeling Techniques for Interactive Digital Painting." PhD thesis, University of North Carolina at Chapel Hill, 2004.
**Link:** http://gamma-web.iacs.umd.edu/papers/documents/dissertations/baxter04.pdf
**Read:** partial — only the brush-anatomy passage in Chapter 3 and the dAb paint representation and blending passages in Chapter 4 (around thesis pp. 45 and 75–82), located by keyword search. The rest (about 70,000 words) was not read.

- *Hair types.* Brush heads are made with "red or black sable, badger hair, fitch or ox hair, hog or boar bristles, and synthetic materials." No stiffness values in the passage read.
- *Two-layer dAb model.* Each paint surface (brush and canvas) has a thin outer "surface" layer and a thicker "deep" layer. Surface layers are completely wet. The canvas deep layer is dry paint; the brush deep layer is "the reservoir of wet paint contained within the bristles." All brush–canvas transfer happens between the two surface layers. Each surface is stored as two color textures plus an attribute texture (24-bit RGB or 32-bit RGBA).
- *Three paint movements.* (1) Bi-directional blend between brush surface and canvas surface on contact. (2) "When the brush Surface layer is low on paint, it is replenished from the Reservoir layer, unless the Reservoir layer is empty." (3) Drying moves canvas surface paint to the canvas dry layer, on a timed interval or on request.
- *Blend equation.* Volume leaving each surface is given as V_l = V_i + T·R (as printed in the extracted text; initial volume V_i, transfer rate R, elapsed time T). New color: C_new = (V_r · C_i + V_l′ · C_i′) / (V_r + V_l′), with V_r = V_i − V_l the remaining volume and primed quantities the incoming volume and color from the other surface. The same equation updates both footprint and canvas.
- *Stated limitation of the mixing.* Linear additive RGB mixing of saturated yellow (255,255,0) and cyan (0,255,255) gives desaturated (128,255,128) rather than a saturated green.
- *Palette.* Contact with the palette refills the brush's deep reservoir layer; the palette supports "complex brush loading" (different paints on different parts of the head).

### 8.4 Stuyck, Da, Hadap, Dutré, "Real-Time Oil Painting on Mobile Hardware" (2017) — brush reservoir and depletion in a stamp brush

**Citation:** Tuur Stuyck, Fang Da, Sunil Hadap, Philip Dutré. Computer Graphics Forum 36, pp. 69–79, 2017. DOI 10.1111/cgf.12995.
**Link:** https://tuurstuyck.github.io/assets/oilpaint_low_res.pdf (author copy)
**Read:** partial (abstract; related work; Section 4 brush model; Sections 8.1–8.2 implementation and performance; Section 10 limitations; headings and parameter table skimmed). The shallow-water fluid sections were not read in detail.

- *Brush.* "For simplicity, we use brush stamping." Two textures: a grayscale map for brush shape (pixel value scales the amount deposited) and a second map that "represents the brush reservoir and stores the pigments present in the brush tip." Transfer is "based on the paint transfer model detailed in [Bax04] and [BWL04]."
- *Exchange.* Bidirectional. New brush pigments = linear interpolation between current brush pigments and canvas pigments, with an artist-controlled amount. The canvas has several stacked wet pigment layers per cell; soft strokes interact with top layers only, pressure makes the brush penetrate all layers; the mix is a weighted sum with weights "proportional to brush pressure and bristle stiffness," or equal weights without pressure data.
- *Replenishing and drying.* "The current brush color is linearly mixed with the user-selected brush color to gradually make the brush pigments return to its original color." In the implementation "the brush is replenished with the user selected color by 5%" per stamp. "To model the brush drying out, the brush fluid density is drained with a constant amount equal to a small fraction of the maximum brush fluid density when stroking."
- *Performance (iPad Air 2, OpenGL ES 3.0, render resolution 2048 × 1536, Table 2).* Simulation 2048 × 1536: 23 FPS; 1024 × 768: 46 FPS; 512 × 384: 60 FPS. Four Jacobi iterations. About 19 MB for the dynamic state with two pigment layers; 6.3 MB per extra layer. First-generation iPad Air with one pigment layer: 30 FPS. Limited to three pigments.
- *Stated limitations.* No simulated deforming brush ("would be a valuable addition"); the equations "do not model 3D overhanging paint features"; Coriolis effects ignored.

### 8.5 Wu, Chen, Wang, Yang, Marschner, "Brush Stroke Synthesis with a Generative Adversarial Network Driven by Physically Based Simulation" (2018) — post-2017

**Citation:** Rundong Wu, Zhili Chen, Zhaowen Wang, Jimei Yang, Steve Marschner. Expressive '18, Article 4, 10 pages. DOI 10.1145/3229147.3229150. Cornell University / Adobe Research.
**Link:** https://www.cs.cornell.edu/~rundongwu/docs/deepbrush.pdf
**Read:** partial (abstract; introduction; related work; overview; network-input and data-generation passages; performance table; discussion; conclusion). Network architecture details and appendix were skimmed.

- *Idea.* Keep the physically simulated bristle brush (mass-spring, "same as in WetBrush") but replace the fluid simulation with two networks that predict the height map and the color map of the new stroke from the existing canvas and the new stroke trajectory. Training data comes from an offline, higher-fidelity version of a WetBrush-style volumetric simulator.
- *Inputs.* Existing paint height map and color; rasterized 2D trajectory maps of bristles touching the canvas; pressure trajectory map; time map.
- *Data.* 3741 strokes recorded from an artist, randomly translated/rotated; 512 × 512 canvas during data generation; 11,000 input/output pairs.
- *Performance (Table 1; Intel Core i7-5930K 3.50 GHz, NVIDIA GeForce GTX 1080 Ti; average per stroke).*

| Step | "Peacock" | "Gymnast" |
|---|---|---|
| Brush sim and input generation | 1.54 ms | 1.66 ms |
| Height map generation | 8.24 ms | 10.34 ms |
| Color map generation | 8.30 ms | 10.17 ms |
| Total, network system | 18.08 ms | 22.17 ms |
| Total, simulation-based system | 24.99 ms | 57.79 ms |

  The authors state the network system is "about 1.5 to 2 times faster than the simulation based system with comparable quality."
- *Motivation stated.* In oil-paint simulation "the pressure projection needs to be solved at every stamping interval along the stroke path, otherwise discontinuity artifacts" appear.
- *Stated limitations.* Errors accumulate after many strokes at the same location; the color network "sometimes produces noticeably wrong colors" (example: a purple tint where several white strokes overlap); long fast strokes are broken into segments because of GPU memory; color mixing is linear RGB, with Kubelka-Munk named as future work.

### 8.6 US 8830242 B2 — "Realistic real-time simulation of brush behavior" (Adobe bristle brush patent)

**Link:** https://patents.google.com/patent/US8830242B2/en
**Read:** partial (abstract; description paragraphs on the brush model, simulation and sweeping; claims 1–10).
**Inventor listed first:** Stephen J. DiVerdi. **Assignee:** Adobe Systems Inc. → Adobe Inc. **Filed:** 2008-10-30 (date shown beside the applicant entry). **Status shown:** Active, expires 2032-05-22.

- *Brush.* A "large set of discrete bristles." Each bristle is a series of links (thin cylinders) joined end-to-end by 3-DOF ball-and-socket joints, and joined to the handle the same way. More links allow tighter curves.
- *Dynamics.* "Standard articulated rigid body dynamics with hard constraints." Stiffness from a restorative force at each joint toward a rest angle; implicit solver "because brush bristles are a classic stiff dynamic system." One embodiment uses the Open Dynamics Engine: bristles as chains of capsules, canvas as a single plane, joint limits with CFM/ERP set to behave as a spring-damper with a force limit. Inter-bristle collisions may be simulated or approximated by explicit penalty forces.
- *Stroke generation.* Instead of stamping, each link (approximated as a line) is swept between simulation steps into a quadrilateral, projected orthographically to the canvas. A height threshold clips the part of each bristle not in contact; pressing harder gives a larger mark.
- *Claim 1, in plain words:* a brush model of many bristles, each a chain of links, with the handle modeled as several bodies so that each bristle can be solved independently; for each bristle independently determine forces, collision with the canvas, and its effect on the image through the motion; modify the image accordingly. Dependent claims cover continuous strokes between steps, swept-volume approximation, per-link quadrilaterals, clipping between the canvas and a plane above it, ball-and-socket joints, joint restorative force for stiffness, and changing bristle material, configuration or deformation behavior.
- Numbers of bristles, frame rates, stiffness values: not found in the parts read.

Note: the VRST 2010 abstract (6.1) describes "strand dynamics in a non-inertial reference frame," which is not the rigid-link/ODE formulation described here; the relationship between the two was not established.

### 8.7 Taub, Crassous, Salez, Restagno, Poulard, "The hidden side of paintbrushes: a geometry shaped by power laws" — measured brush stiffness

**Citation:** Raphaelle Taub, Jérôme Crassous, Thomas Salez, Frédéric Restagno, Christophe Poulard. Preprint. Université Paris-Saclay / CNRS and others. Date not stated in the text read; its reference list includes items from 2024 and 2025.
**Link:** https://arxiv.org/pdf/2609.39410 (URL as returned by search and fetched; identifier not otherwise verified)
**Read:** full text (main text, figure captions). Supplementary Figure S1 was not available in the PDF text. Some exponents and subscripts were garbled in extraction; reconstructed values are marked.

This is a physics measurement paper, not a simulation paper.

- *Sample.* About 200 commercial brushes (fine art, nail art, make-up, construction; synthetic, natural and hybrid fibers), ferrule diameters 0.4 mm to 40 mm.
- *Geometry scaling.* Bristle length L vs ferrule diameter D follows L ∼ D^β with β depending only on tip shape: rounded tips ≈ 0.62 ± 0.02; conical ≈ 0.54 ± 0.04; flattened ≈ 0.90 ± 0.04 (assignment of values to tip shapes taken from the Figure 1 caption).
- *Test method.* Dry brush compressed against a 1.5 cm aluminum plate covered with office paper (Inacopia Office 80 g), on an Adamel Lhomargy traction machine; force F vs indentation z during loading and unloading.
- *Force curve.* Three regimes: (I) initial linear regime from bending of individual fibers; (II) plateau dominated by friction; (III) nonlinear increase approaching full compression (z ≈ L). Hysteresis between loading and unloading.
- *Measured stiffness at small deformation, brush perpendicular to surface (θ = 0°).* Loading k ≈ 203 ± 114 N/m; unloading k ≈ 27 ± 15 N/m; "almost independent of the length L, or the diameter D" across the tested brushes (one fine-art series spans diameters 1.1 mm to 25 mm).
- *Angle dependence (one brush, Daler-Rowney Dalon D77 size 10, L = 2.5 cm).* Unloading stiffness ∝ cos θ. Loading stiffness rises more steeply; the caption gives an exponential trend 0.63·exp(5.66 cos θ) (units not stated in the caption).
- *Cut-down experiment.* One brush (D = 10.5 mm, L = 38 mm) shortened step by step: stiffness then depends strongly on length, following independent bending fibers, k = 3NEI/L³ (exponent reconstructed; checked numerically against the stated result). With N ≈ 3 × 10⁴ fibers (exponent reconstructed), single-fiber Young's modulus E ≈ 2 GPa, I = πρ⁴/4, fiber radius ρ = 100 µm, L = 38 mm, this gives k = 250 N/m. E here is a value used in the model; the text does not say it was measured, and does not give values per fiber material.
- *Contact model.* Tip profile h/L ∝ (r/D)^α (α = 1 conical, 2 rounded, ∞ flat). Size-independent force requires β = α/(α + 1), i.e., 1/2, 2/3, 1, compared with the fitted exponents.
- *With paint.* Gouache (FILA Giotto, 3:1 gouache:water by weight), brush at 43°: "the brush stiffness is the same with or without paint"; small stick-slip events near the friction peak "are completely smoothed due to the lubrication effect of the paint." Paint stain area increases linearly with maximal compression z_m "regardless of the size of the brush used."
- *Materials remark.* Natural fibers (pig, horse, mustelids such as Kolinsky) "exhibit inherent curvature and surface roughness that influence their bending and frictional behavior"; synthetic fiber compositions are "often unknown and protected." No per-material stiffness numbers.
- *Cited but not read:* Karimov et al., "Physically Motivated Model of a Painting Brush for Robotic Painting and Calligraphy," Robotics 13, 94 (2024), described as linking "stroke width to applied pressure without a complete description of brush geometry or rheology." (The preprint's reference list gives this title twice with different author lists.)

### 8.8 Lu & Huang, "A GPU-based Method for Real-time Simulation of Eastern Painting" (2007)

**Citation:** The Kiet Lu and Zhiyong Huang. GRAPHITE 2007 (venue inferred from the file name; not stated in the lines read). National University of Singapore / I2R.
**Link:** https://www.comp.nus.edu.sg/~huangzy/review/research/others/graphite07_lu.pdf
**Read:** partial (title, abstract opening, and keyword-matched lines only).

From the lines read: bristles are Bézier curves, "whose size may be up to thousands"; the brush "can clump and split the bristles dynamically based on the wetness and pressure level of the brush"; wetness is defined as a linear function of time, Wet(t) = K_wet · t; the number of bristle groups is determined from the wetness level. Frame rates, hardware and limitations were not captured.

### 8.9 Other items surfaced by search (titles/claims only)

- **US 9600907 B2 and US 10489937 B2, "Paintbrush and liquid simulation"** (Adobe; first inventor listed Byungmoon Kim; dates 2014-11-25/2014-12-05 appear on the page; status shown Active). Only the abstract of US 9600907 was read: paint qualities are simulated "solely for the virtual paint that is within a region of the canvas"; bristles may be simulated on a CPU and paint on a GPU. https://patents.google.com/patent/US9600907B2/en
- **US 8605095 B2, "Generating vector output from a physical simulation of a bristle brush"**; **US 8749572 B2, "System and method for simulation of brush-based painting in a color space that includes a fill channel"**: titles only, from search results. Not read.
- **Rebelle** (commercial software): a search-result summary of its Wikipedia page says its bristle brushes "simulate natural hog-bristle paintbrushes through a particle-based brush engine." **[secondary]**; no published method found.
- **NVIDIA developer blog posts** on Wetbrush ("World's first real-time 3D oil painting simulator"; "GPU-based 3D painting simulation"): listed in search results, not read.
- **Bristle test standards** named in search results **[secondary]**: ASTM D7233 (fracture test for paintbrush filaments), ASTM D6957 (curl in paint brush filling material), ISO 22254 (bristle stiffness testing, as referenced on a test-equipment vendor page). Not read.
- **US 5976692** (synthetic bristle replacement), per search-result summary **[secondary]**: states flexural modulus and stiffness numbers "were not available" for goat hair and reports its synthetic filaments' stiffness and flexural modulus as about 67% lower than standard nylon 6,12 filaments of comparable diameter. Not read.

### 8.10 Hair and filament properties: a search-engine answer, checked against its sources

A table of Young's modulus, diameter and wet stiffness for brush hairs and synthetic filaments was supplied from a search engine's generated answer, with four links. The links were fetched on 2027-01-01 and compared with the table. What follows separates what the sources say from what only the answer says.

**In the sources [read]:**

- Yu, Yang, Wang, Meyers, "Structure and mechanical behavior of human hair," Materials Science and Engineering C 73 (2017) 152–163: Young's modulus of about 4.1 to 4.2 GPa in cyclic tensile tests; tests at 20% and 50% relative humidity and in water. The paper is about human hair only.
- A filament maker's technical page (Monahan Filaments): nylon 6 and 6.6 can absorb up to 10% water, which "reduces its stiffness"; nylon 6.12 absorbs less and is less affected; its polyester and polypropylene fibers "absorb almost no water and therefore do not lose stiffness".
- An extrusion-machine maker's guide (NLY): dry tensile modulus 2,600–3,000 MPa for nylon 6, 3,100–3,500 MPa for nylon 6.6, 2,100–2,400 MPa for nylon 6.10, 2,000–2,300 MPa for nylon 6.12; wet bend recovery 60–70%, 75–82%, 85–90% and 92–97% in the same order. A trade page, not a measurement paper.

**Only in the answer (no support found in its sources):**

- Separate moduli for squirrel (2.5–3.5 GPa), Kolinsky sable (3.5–4.2), ox (3.5–4.5) and hog bristle (4.0–5.0). No linked source gives a modulus for any brush hair.
- Diameters: squirrel 30–50 µm, sable 50–80 µm, ox 80–120 µm, hog 150–250 µm. Not in the linked sources. The hog figure agrees with the 0.20–0.30 mm recorded in `stillwet-experiments-and-materials.md`, section 5, itself secondary.
- Wet stiffness retention and "elastic recovery" percentages for animal hair.
- That oil and solvents do not soften keratin.
- That the bending stiffness of a wet bundle of N hairs rises from N·EI toward N²·EI. Taub et al. (8.7) measured the same brush stiffness with and without paint.

**Contradicted by a linked source:** the answer gives nylon 6.12 a modulus of 3.1–3.4 GPa. The NLY page gives 2.0–2.3 GPa and puts 3.1–3.5 GPa against nylon 6.6.

**Not reached:** the fourth link, a 2024 review of keratin from animal by-products (Polymers), was read as an abstract only; the abstract concerns extraction and uses of keratin.

Standard beam theory, stated in the answer and not specific to any source: a fiber's bending stiffness is E·I with I = πr⁴/4, so it goes with the fourth power of radius. Taub et al. (8.7) use the same relation in k = 3NEI/L³.

---

## 9. Comparison table

| Source | Brush representation | Paint-on-brush representation | Transfer model | Cost reported | Hardware reported |
|---|---|---|---|---|---|
| Baxter & Lin 2004 | Fewer than ~10 simulated spines (joint chains, SQP energy minimization) driving a Catmull-Clark subdivision surface and/or up to ~200 interpolated quad strips | Textures mapped onto brush geometry (one texture row per strip) | Footprint by orthographic render with clip plane; strips depth-sorted by bend direction; exchange as in dAb | ~100 µs per 3-joint spine (5 SQP iterations); sim at 30–60 Hz; haptics 1 kHz | "1GHz Pentium IV" desktop; Phantom haptic device |
| Baxter & Govindaraju 2010 | Control bristles as cubic Béziers looked up from a measured table (15 entries) indexed by root height and attack angle, plus closed-form friction; mesh by linear blend skinning | Not covered | Not covered | <10 µs single spine; 5–45× faster than optimization; update tied to 200 Hz input | Xeon 2.66 GHz; GeForce 8800 GTS 512 |
| Chu et al. 2010 | Any 3D brush (they use Baxter & Govindaraju 2010) or rigid pastel stick; footprint = brush height field × canvas tooth | 2D pickup map at canvas resolution under the brush (color + thickness), rotating with the brush | Pickup reads a canvas snapshot Ω that excludes the region under the brush; C_S = lerp(C_I, C_P, A_P) | 145 FPS at 60×60 dab; ~7k→~1k impressions/s for 30²→130² px coverage | Tablet PC: Turion X2 RM-75 2.2 GHz, Mobility Radeon HD3200; DX10 |
| Chen et al. 2015 (Wetbrush) | 40–600 individual bristles, 10 vertices and 128 samples each, PBD in non-inertial brush frame, density constraint for clustering | Per-bristle-sample liquid load m_j with capacity M_j and RYB pigment; plus free particles near bristles | Samples absorb/emit particles by capacity; particles ↔ 3D density grid within/outside D0; joint pressure projection | 30–110 FPS; example 46 FPS with 210K particles; up to 2M particles | i7-5930K; GTX TITAN X; CUDA |
| Lu et al. 2013 (RealBrush) | None (user path only) | None | Warped photographed smear/smudge operators over integrated upstream background color; alpha blend | 0.5–1 s per stroke at 1000×1000; texture synthesis minutes per stroke | Single-core unoptimized C++; hardware not stated |
| DiVerdi et al. 2010 (VRST) | Bristle brush; "strand dynamics in a non-inertial reference frame" (abstract) | Not accessible | "Bidirectional paint transfer" (abstract); details not accessible | Not accessible | Not accessible |
| DiVerdi 2012 (chapter) | Survey: mesh and spline models, physical and data-driven dynamics, acquisition/playback (abstract) | Not accessible | Stamping and sweeping, raster and vector (abstract) | Not accessible | Not accessible |
| US 8462173 (Adobe) | Any (2D stamp, 3D mesh, bristles); bristle ↔ buffer column | Two buffers: reservoir and pickup, each cell color + amount (e.g., in pixels) | Both buffers deposit directly to canvas; canvas feeds pickup only; pickup deposited first if it meets the brush flow rate | Not stated | Not stated |
| US 8599213 (Adobe) | Same | Same | Same, governed by drying rate, canvas wetness, pickup mix ratio | Not stated | Not stated |
| US 9030464 (Microsoft) | 3D tool model, optionally from a deformation table | 2D pickup map at canvas resolution (color + amount) | Bidirectional update between paint map and pickup map; optional snapshot buffer; streak map for ridges | Not stated | Not stated |
| Chu & Tai 2002 | Single tuft: spine + lateral nodes, swept-ellipse surface, SQP energy minimization; alpha map for splitting | Ink and moisture per tuft node | Footprint by clipped orthographic render; ink/water copied to footprint; optional depletion drives alpha map | 25 FPS; <10 SQP iterations per frame | 1 GHz Pentium III; GeForce2 Pro |
| Baxter thesis 2004 (dAb part) | 3D deformable brush (not read in detail) | Two layers on the brush: surface and reservoir (textures) | Volume-weighted blend between brush surface and canvas surface; surface replenished from reservoir | Not read | Not read |
| Stuyck et al. 2017 | 2D stamp (grayscale shape texture) | Reservoir texture of pigments; scalar brush fluid density | Linear interpolation brush↔canvas across multiple wet layers; 5% replenish per stamp; constant drain | 46 FPS at 1024×768 sim, 2048×1536 render | iPad Air 2; OpenGL ES 3.0 |
| Wu et al. 2018 | Mass-spring bristles as in Wetbrush | Pigment color on bristle nodes (mentioned) | Learned: networks output height and color maps of the new stroke | 18–22 ms per stroke vs 25–58 ms simulated | i7-5930K; GTX 1080 Ti |
| US 8830242 (Adobe) | Bristles as chains of rigid links with ball-and-socket joints, solved independently per bristle | Not found in parts read | Each link swept into a quadrilateral between steps; height-threshold clipping | Not found in parts read | Not found in parts read |
| Taub et al. (preprint) | Physical brushes (measurement) | n/a | Stain area ∝ maximal compression | n/a | Traction machine |

---

## 10. Glossary

- **Active window** (Wetbrush): the sub-region of the grid around the brush in which grid fluid is simulated.
- **Adhesion:** tendency of paint to stay attached to bristles.
- **Anisotropic friction:** friction that differs by direction; in Baxter & Lin, lower when a bristle is pulled than when pushed.
- **Belly:** the thick middle of the brush head; in the Adobe patents, where the reservoir paint sits.
- **Bidirectional (two-way) transfer:** paint moving from brush to canvas and canvas to brush at the same time.
- **Brush flow rate** (Adobe patents): rate at which paint is deposited on the canvas by the brush, from either buffer.
- **Canvas snapshot buffer (Ω):** a copy of the canvas used as the source for pickup, kept out of date under the brush so that just-deposited paint is not picked up again.
- **Canvas wetness** (US 8599213): parameter controlling how much paint is picked up from the canvas.
- **Control bristle / spine:** one of a few simulated curves that drive the whole brush geometry.
- **Coulomb friction:** friction force of magnitude μ times normal force, opposing motion.
- **Dab / footprint / impression / imprint / stamp:** the 2D contact shape of the brush on the canvas at one instant, and one application of it.
- **Deformation table:** lookup table of measured bristle bend curves indexed by root height and attack angle.
- **Dry brush / flying white:** strokes with gaps where little paint or ink is left or bristles have separated.
- **Drying rate** (US 8599213): parameter for how quickly paint on the brush dries out, limiting stroke length.
- **Ferrule:** the metal sleeve holding the bristles to the handle.
- **FLIP/PIC:** hybrid particle-grid fluid methods (fluid-implicit-particle / particle-in-cell).
- **Height field:** per-pixel height; used for brush depth, canvas tooth, and paint thickness.
- **Impression rate:** brush impressions stamped per second.
- **Linear blend skinning (LBS):** deforming mesh vertices as a weighted blend of bone transforms.
- **Non-inertial frame:** a reference frame moving with the brush (or a bristle sample); fictitious accelerations appear and can be scaled down.
- **Pickup:** paint taken from the canvas onto the brush.
- **Pickup buffer** (Adobe): storage for picked-up paint, separate from the reservoir.
- **Pickup flow rate** (Adobe): rate at which paint is picked up from the canvas.
- **Pickup map** (Chu et al. / Microsoft): 2D bitmap under the brush, at canvas resolution, storing picked-up paint.
- **Pickup mix ratio** (US 8599213): parameter for how much picked-up paint is mixed with other brush paint on re-deposit.
- **Plasticity:** a bent wet brush not fully returning to its rest shape.
- **Pore resistance** (Chu & Tai): resistance of paper pores against a slanted brush tip.
- **Position-based dynamics (PBD):** simulation by directly projecting positions onto constraints.
- **Pressure projection:** making a fluid velocity field divergence-free.
- **Reservoir / reservoir buffer:** paint held inside the brush, loaded from the palette.
- **Resampling:** reading image data at positions not aligned to its pixel grid; repeated resampling blurs.
- **Ridges / furrows:** raised lines left in thick paint by bristles.
- **Scumbling:** applying light layers of paint over drier, darker layers (Wetbrush Figure 3b).
- **Smear / smudge** (RealBrush): smear = new paint dragged through wet paint; smudge = moving existing paint without adding any.
- **Splaying / spreading / splitting:** the bristle bundle widening, or separating into several tufts.
- **SQP:** sequential quadratic programming, a constrained optimization method.
- **Stiction:** static friction exceeding sliding friction.
- **Streak map** (US 9030464): texture driving where paint thickness accumulates or resets to form ridges.
- **Strip:** a bristle drawn as a ribbon of quadrilaterals.
- **Tooth:** the roughness of canvas or paper.
- **Tuft:** a cluster of bristles treated as one unit.
- **Wet-in-wet:** applying paint over and into paint that is still wet.

---

## 11. Not found / not accessible

Not accessible (full text):
- DiVerdi, Krishnaswamy, Hadap, "Industrial-strength painting with a virtual bristle brush" (VRST 2010) — closed access; abstract only.
- DiVerdi, "A Brush Stroke Synthesis Toolbox" (Springer chapter, 2012) — closed access; abstract only.
- Okaichi, Johan, Imagire, Nishita, "A virtual painting knife" (The Visual Computer 2008) — closed access; secondary descriptions only. The Springer page did not return an abstract to the fetch.
- Wetbrush supplemental document.
- Supplementary Figure S1 of Taub et al.
- Baxter's technical report "Notes on brush simulation with optimization" (2004), cited by source 1 for derivations — not looked for.

Read only in part (see each entry for which parts): Baxter thesis 2004; Chu & Tai 2002; Stuyck et al. 2017; Wu et al. 2018; Lu & Huang 2007; US 8830242; US 9600907 (abstract only). The closing boilerplate of the three main patents was skimmed.

Not found:
- **Measured stiffness by hair type (hog vs sable vs synthetic) with units.** No source read gives per-material values. A search-engine answer that lists such values was checked in 8.10; its sources do not contain them. What was found: Baxter & Lin's estimate (K ≈ 5–10 N·mm/rad, derived from an assumed 1–2 N bending a brush ~90°); Taub et al.'s whole-brush measurements (≈ 203 ± 114 N/m loading, ≈ 27 ± 15 N/m unloading, across materials, not separated by material) and their model value E ≈ 2 GPa for a single fiber; qualitative statements only in Chu & Tai and the Baxter thesis.
- **Palette knife simulation other than Okaichi et al. 2008.** None found.
- **Post-2017 physically based brush simulation papers** beyond Wu et al. 2018 and the Taub et al. measurement preprint. Searches returned Karimov et al. 2024 (robotic painting brush model; citation only), Adobe's "Paintbrush and liquid simulation" patents, and the commercial product Rebelle; no further peer-reviewed brush-dynamics or paint-transfer method papers were surfaced. This reflects the searches run, not a confirmed absence.
- **Numeric transfer rates** (how much paint moves per impression) for any of sources 1–3 or the three patents: not stated in the texts read.
- **Canvas resolution** for Baxter & Lin 2004 and Baxter & Govindaraju 2010: not stated.
- **Time step values** for Wetbrush: not stated.
- **Numeric contents of a deformation table** (Baxter & Govindaraju): shown as a figure only.
- **Legal status beyond Google Patents' display** (e.g., maintenance-fee records at USPTO): not checked.
