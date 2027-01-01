# The agent side: closed-loop drawing and painting by models, stroke planning, and model judges of artwork

Research notes compiled 2027-01-01. This is a neutral collection of what the sources say. It contains no plan and no recommendations.

## How to read these notes

- **"Read:" lines** say how much of each source was read. For sections 1–9 the PDFs were downloaded from arXiv (or the author's site) and converted to text with `pdftotext`; figures were not viewed, so anything that exists only in a figure is recorded as "not stated". Where a table lost its row labels in conversion, the notes say so.
- **"Not stated"** means the text that was read does not say. Nothing is filled in from memory.
- **[secondary]** marks content taken from a summary of a source, not from the source.
- Sections (a), (b), (c) and the public-web part of (d) were gathered by web fetches that return a model-made extraction of each page. Quotations and numbers there are as extracted and were not checked a second time against the raw pages. Each of those sections repeats this caveat.
- Arrows in metric names: ↑ higher is better, ↓ lower is better.

## Contents

1. EASEL ("Paint What You See")
2. SketchAgent
3. Render-in-the-Loop
4. Painter (Qualcomm, 2023)
5. PaintCopilot
6. FRIDA; IMPASTO
7. Learning to Paint; Paint Transformer; Stylized Neural Painting
8. Hertzmann 2022; Hertzmann 1998
9. Judges: cross-cultural art critique evaluation; PPaint; VULCA-Bench
- (a) Other work where an off-the-shelf multimodal LLM draws through tools with visual feedback
- (b) How well vision-language models perceive fine spatial detail, color and value
- (c) Self-critique versus separate critic; LLM-as-judge reliability for images
- (d) claude-paint / stillwet.art: local notes and public write-ups
- Comparison table: action spaces
- Comparison table: judge setups
- Glossary
- Not found / not accessible

---

## 1. EASEL: "Paint What You See"

- **Citation:** Shudong Liu, Dongyang Chen, Enci Zhang, Jinwei Liang, Zheng Ma, Lewei Lu. "Paint What You See: Benchmarking Dexterous Visual Tool Use in Multimodal Agents." arXiv:2608.25417v1, 26 Aug 2026 (Peking University, Tsinghua University, SenseTime Research).
- **Link:** https://arxiv.org/pdf/2608.25417
- **Read:** full text of the 9-page PDF (main paper and references). The paper refers several times to supplementary material (full tool schema, renderer specification, semantic task specifications, weight-sensitivity analysis, training hyperparameters); that material is not in the PDF and was not found.
- **Repository:** https://github.com/OOOHS/EASEL exists, but the page says "This repository is empty" (one open issue, no files) as fetched on 2027-01-01. The paper also names https://huggingface.co/EASEL-Bench; not fetched.

### Setup

- **Task (reconstruction).** Given a reference image R and a blank canvas C0, at each step t the agent observes (R, Ct) and outputs one `brush_stroke` action in JSON. The renderer updates the canvas and the episode runs for T steps. The goal is to make the final canvas as close to R as possible.
- **The `brush_stroke` tool: 13 continuous normalized parameters**, as the paper lists them:
  - Path (6): `xs, ys` (start), `xc, yc` (control), `xe, ye` (end). These define a quadratic Bézier curve in normalized canvas coordinates.
  - Radius and opacity (4): `rs, αs` (radius and opacity at the start), `re, αe` (radius and opacity at the end), "linearly interpolated along the stroke".
  - Color (3): `cr, cg, cb`, one RGB color shared by the whole stroke.
  - The stroke is composited onto the canvas by alpha blending.
  - Parameter ranges, defaults and JSON field names: not stated in the PDF ("The full schema and renderer specification are in the supplementary material").
- **Semantic tasks.** The action space becomes `{brush_stroke, undo, submit}`. Brush appearance is fixed ("fully opaque dark-blue, medium width") and the model predicts only the six path coordinates. In maze tasks, "wall-colliding actions are rejected as no-ops but consume one step, with collision feedback passed to subsequent context".
- **Feedback per step.** In reconstruction the model sees the reference image, the current canvas, and the brush tool schema ("The default interface is minimal"). Semantic tasks "additionally preserve a 3-turn history window". No similarity score is described as being shown to the agent. Whether reconstruction keeps any history of earlier turns: not stated beyond the sentence quoted.
- **Tasks and budgets (Table 1).**

| Category | Samples | Resolution | Step budget |
|---|---|---|---|
| Programmatic | 15 | 64×64 | 32 |
| Spatial Geometry | 40 | 128×128 | 96 |
| Abstract/Cartoon | 15 | 128×128 | 96 |
| Natural Images | 40 | 128×128 | 128 |
| Semantic Tasks | 5 | 64–512 | 64–128 |

- The five semantic tasks: two region-annotation tasks (circle outline; left-apple outline), one handwriting task (write "hello"), two path-planning tasks (simple maze; harder maze). For annotation and maze tasks the initial canvas is the task image and the model draws over it; for handwriting the canvas is blank.
- Programmatic, maze and circle-outline images are procedurally synthesized; the remaining categories "are generated via GPT-image-2".
- A full evaluation covers "up to 11,392 interactions".

### Metrics

- **Similarity:** St = 0.5 · SSIM + 0.3 · (1 − RGB L1) + 0.2 · Edge IoU.
- **Result quality:** Final Similarity S_T (the ranking metric).
- **Trajectory quality:** Similarity@50% (S at half the budget), Trajectory AUC (mean of St over steps), Best Similarity (max over steps), and Final-Best Gap (best minus final). The paper says the gap "measures retention, not quality".
- **Semantic tasks (scores in [0, 1]):** Dice coefficient between the drawn region and the target mask (outline tasks); a multimodal LLM recognizes each letter and a positional match rate is computed (handwriting; which LLM: not stated); normalized progress along the reference route (mazes). Trajectories also log invalid action rate and undo/submit behavior.

### Score anchors (Table 2)

| Control / agent | Final Sim. ↑ | Edge IoU ↑ |
|---|---|---|
| Blank white canvas | 0.446 | 0.000 |
| Reference mean-color fill | 0.534 | 0.000 |
| Reference dominant-color fill | 0.531 | 0.000 |
| Gemini 3.1 Pro (best MLLM) | 0.535 | 0.053 |
| Data policy, budget-aligned | 0.665 | 0.281 |
| Data policy, native (250 steps) | 0.715 | 0.563 |

The "data policy" is a stroke-based painting policy from Huang, Heng and Zhou 2019 (section 7 below). The paper's reading: the best agent "approximately matches the reference mean-color fill (0.534) in composite similarity".

### Models and scores (Table 3, reconstruction)

25 models: 6 closed-source APIs and 19 open-source models (4B–90B parameters), plus one ablation row.

| Model | Prog. | Spatial | Abs. | Nat. | Final ↑ | @50% ↑ | AUC ↑ | Best ↑ | F-B Gap ↓ |
|---|---|---|---|---|---|---|---|---|---|
| Gemini 3.1 Pro | 0.598 | 0.579 | 0.521 | 0.472 | 0.535 | 0.532 | 0.534 | 0.566 | 0.032 |
| Claude Opus 4.7 | 0.469 | 0.531 | 0.468 | 0.415 | 0.472 | 0.473 | 0.474 | 0.506 | 0.035 |
| Claude Sonnet 4.6 | 0.439 | 0.496 | 0.475 | 0.390 | 0.447 | 0.450 | 0.451 | 0.478 | 0.031 |
| GLM-5V-Turbo | 0.367 | 0.495 | 0.430 | 0.382 | 0.428 | 0.431 | 0.433 | 0.487 | 0.060 |
| GPT-5.5 | 0.434 | 0.467 | 0.430 | 0.380 | 0.426 | 0.436 | 0.440 | 0.499 | 0.073 |
| qwen3.5-plus | 0.412 | 0.482 | 0.464 | 0.367 | 0.428 | 0.433 | 0.434 | 0.460 | 0.032 |
| Qwen3.6-27B | 0.489 | 0.476 | 0.498 | 0.364 | 0.440 | 0.440 | 0.441 | 0.454 | 0.014 |
| Qwen3.5-35B-A3B | 0.483 | 0.490 | 0.495 | 0.359 | 0.442 | 0.442 | 0.442 | 0.451 | 0.009 |
| Qwen3.5-27B | 0.469 | 0.473 | 0.486 | 0.361 | 0.433 | 0.433 | 0.434 | 0.451 | 0.018 |
| Qwen3.5-9B | 0.473 | 0.474 | 0.475 | 0.359 | 0.432 | 0.432 | 0.433 | 0.447 | 0.015 |
| Qwen3.5-4B | 0.482 | 0.484 | 0.486 | 0.362 | 0.440 | 0.440 | 0.420 | 0.448 | 0.008 |
| Qwen3-VL-32B-Thinking | 0.482 | 0.481 | 0.490 | 0.360 | 0.438 | 0.438 | 0.416 | 0.447 | 0.008 |
| Qwen3-VL-30B-A3B-Inst. | 0.421 | 0.491 | 0.469 | 0.361 | 0.431 | 0.433 | 0.433 | 0.464 | 0.032 |
| Qwen3-VL-30B-A3B-Think. | 0.416 | 0.478 | 0.484 | 0.355 | 0.426 | 0.428 | 0.410 | 0.455 | 0.029 |
| kimi-k2.5 | 0.459 | 0.490 | 0.481 | 0.374 | 0.442 | 0.444 | 0.445 | 0.464 | 0.022 |
| InternVL3-14B | 0.472 | 0.438 | 0.448 | 0.344 | 0.420 | 0.420 | 0.420 | 0.451 | 0.019 |
| InternVL3-8B | 0.483 | 0.448 | 0.466 | 0.346 | 0.418 | 0.418 | 0.420 | 0.447 | 0.029 |
| Llama 4 Maverick | 0.480 | 0.475 | 0.490 | 0.360 | 0.437 | 0.437 | 0.437 | 0.445 | 0.008 |
| Llama 4 Scout | 0.473 | 0.470 | 0.480 | 0.355 | 0.430 | 0.430 | 0.430 | 0.438 | 0.008 |
| Llama 3.2 Vision 90B | 0.460 | 0.455 | 0.465 | 0.348 | 0.422 | 0.422 | 0.422 | 0.435 | 0.013 |
| Llama 3.2 Vision 11B | 0.455 | 0.450 | 0.460 | 0.345 | 0.415 | 0.415 | 0.415 | 0.428 | 0.013 |
| Gemma3-27B | 0.470 | 0.465 | 0.472 | 0.352 | 0.426 | 0.426 | 0.426 | 0.440 | 0.014 |
| DeepSeek-VL2 | 0.452 | 0.445 | 0.455 | 0.342 | 0.414 | 0.414 | 0.414 | 0.428 | 0.014 |
| MiMo-VL-7B-RL | 0.411 | 0.442 | 0.444 | 0.348 | 0.404 | 0.406 | 0.409 | 0.451 | 0.047 |
| EASEL-9B (w/o C2) | 0.505 | 0.491 | 0.486 | 0.391 | 0.456 | 0.455 | 0.456 | 0.475 | 0.020 |
| EASEL-9B | 0.495 | 0.499 | 0.501 | 0.390 | 0.459 | 0.460 | 0.459 | 0.478 | 0.019 |

Compiler's observation from Tables 2 and 3 (not a statement in the paper): the blank-white-canvas anchor (0.446) is numerically higher than the Final score of 21 of the 26 rows above.

### Semantic tasks (Table 4; five models shown, others "producing near-zero scores on all tasks are omitted")

| Model | Circle ↑ | Apple ↑ | Hello ↑ | S-Maze ↑ | H-Maze ↑ | Maze invalid ↓ | Maze undo | Non-maze undo | Avg. submit % |
|---|---|---|---|---|---|---|---|---|---|
| Gemini 3.1 Pro | 0.919 | 0.783 | 1.000 | 0.183 | 0.007 | 0.21 | 87 | 0 | 43.5 |
| GPT-5.5 | 0.785 | 0.761 | 1.000 | 1.000 | 0.031 | 0.19 | 81 | 0 | 41.6 |
| Claude Sonnet 4.6 | 0.521 | 0.491 | 0.200 | 0.157 | 0.047 | 0.93 | 0 | 1 | 48.7 |
| Claude Opus 4.7 | 0.000 | 0.602 | 0.200 | 0.026 | 0.000 | 0.87 | 3 | 124 | 87.7 |
| GLM-5V-Turbo | 0.484 | 0.722 | 0.000 | 0.000 | 0.000 | 1.00 | 0 | 0 | 43.0 |

### Failure analysis, as the authors describe it

- **Early saturation.** Gemini 3.1 Pro, Claude Opus 4.7 and Claude Sonnet 4.6 "rise sharply within the first 5% of steps and then plateau"; their @50%, AUC and Final scores are nearly identical.
- **Post-peak degradation.** GPT-5.5, GLM-5V-Turbo and qwen3.5-plus "continue acting but degrade"; AUC exceeds Final for all three, GPT-5.5 most (F-B Gap 0.073; AUC 0.440 vs Final 0.426).
- "Across all closed-source models, the effective peak is reached within the first 10% of the step budget."
- **Inaction.** The five open-weight models with F-B Gap below 0.01 have exact-repeat rates of 82.3%–92.4%, "so their small gaps reflect near-total inaction".
- The authors' summary: "the bottleneck is not initial perception but sustained, feedback-driven correction across the trajectory."
- **Draw-undo loops.** Claude Opus 4.7 "fails on Circle Outline entirely due to persistent draw-undo loops" (124 non-maze undos, 3 maze undos).
- **Ignoring constraint violations.** Claude Sonnet 4.6 "almost never uses undo yet produces near-maximal invalid rates on maze tasks".
- **Self-correction example.** GPT-5.5 on Simple Maze submitted "after 25 undos with a perfect score". The harder maze "remains unsolved across all models".
- Natural Images is the hardest category; Programmatic the easiest. Open-source models cluster at 0.40–0.45 "with small inter-model variance and no clear correlation with parameter count".

### Training study (EASEL-Data, EASEL-9B)

- 11k reference images; a 250-step `brush_stroke` trajectory per image from the Huang et al. policy; 440k next-action samples in two stages: C1 "Early Reconstruction" (308k; all steps for strokes 0–15, samples from 16–49) and C2 "Light Completion" (132k; full trajectory at decreasing density). Spatial coordinates are "quantized to integers in [0, 1000] to align with MLLM tokenization". 10% of references get chain-of-thought annotations (44k samples).
- Qwen3.5-9B fine-tuned with LoRA (rank 64, alpha 128): base 0.432 → C1 only 0.456 → C1+C2 0.459 ("relative 6.3%"). F-B Gap rises slightly from 0.015 to 0.019–0.020; the paper says "long-horizon feedback correction remains limited".
- Perception benchmarks after training: MMVP +0.7%, POPE +2.0%, HallusionBench +0.6%, BLINK spatial +0%, BLINK counting +1.7%.

### Limitations stated

- "EASEL trades breadth for control": a 2D canvas isolating visual goals, parameterized actions and feedback.
- EASEL-9B "is not intended as an upper bound on painting quality, but as a diagnostic probe".
- A dedicated limitations section: none in the PDF.

---

## 2. SketchAgent

- **Citation:** Yael Vinker, Tamar Rott Shaham, Kristine Zheng, Alex Zhao, Judith E. Fan, Antonio Torralba. "SketchAgent: Language-Driven Sequential Sketch Generation." CVPR 2025. arXiv:2411.17673 (MIT, Stanford).
- **Link:** https://arxiv.org/abs/2411.17673
- **Read:** main paper in full (sections 1–8); appendix partially (A "Technical Details" in full, the prose of C "Ablation", the system and user prompts in D; appendix B result galleries and figures not read).

### Setup

- **Model:** a frozen, off-the-shelf multimodal LLM with no training or fine-tuning. Default backbone Claude 3.5 Sonnet (version 20240620); GPT-4o, GPT-4o-mini and Claude 3 Opus are compared.
- **Canvas:** a numbered grid, 50 × 50 cells, with numbers 1–50 along the bottom (x) and left (y) edges. Each cell is 12 × 12 pixels, giving a 612 × 612 pixel image with a 600 × 600 drawing area. Cells are named like `x2y8`; "the bottom-left cell is x1y1".
- **Why a grid:** the paper shows GPT-4o choosing the right pair of numbered points to connect in a drawing but failing "to select the correct pixel coordinates" with a `draw line` function, "even after multiple attempts".
- **Action format (text, not a tool call).** The model replies with a `<thinking>` block (strategy, parts, order, placement) and an `<answer>` holding `<concept>` and `<strokes>`. Each stroke `<s1>`, `<s2>`, … has three fields:
  - `<points>`: a list of cell coordinates the stroke should pass through (for example `'x8y6', 'x6y7', 'x6y10', 'x8y11'`);
  - `<t_values>`: one value in [0, 1] per point, giving the position along the stroke (0 at the start, 1 at the end);
  - `<id>`: a short label saying which part of the sketch the stroke is.
- **Processing.** The coordinates are treated as points sampled along the curve, and a cubic Bézier curve is fitted to them by least squares. Long sequences with a large fitting error are split recursively; quadratic curves, lines and single dots are also handled. Curves are rendered with CairoSVG. The paper explains the choice: polylines looked unnatural on the sparse grid, and asking the model for Bézier control points is hard because control points "often do not lie directly on the curve".
- **Corners** are made by listing the corner point twice with adjacent t values (per the system prompt).
- **Feedback.** In plain text-to-sketch generation the whole stroke sequence comes from one response to a blank canvas; the canvas is not shown back between strokes. The rendered canvas is fed back in two cases: chat-based editing (the canvas plus a new user prompt) and collaborative drawing, where an adjustable stop token `</s{j}>` pauses generation at stroke j, the strokes are rendered, and a human adds strokes that are converted back into the agent's format. The user prompt also says "You will receive feedback on your sketch and you will be able to adjust and fix it."
- **Prompting:** a fixed system prompt (role as "an expert artist", grid explanation, single-stroke examples), a user prompt with a full in-context example sketch of a house, and chain-of-thought.
- **Steps, time, cost:** about 20 seconds and an average of $0.05 per sketch; about 8 seconds per stroke in collaborative mode. Sketches peak at 5–10 strokes (QuickDraw human sketches: mostly 1–6). Default sampling settings are used and "result in significant variability"; temperature 0 and top-k 1 are used for controlled experiments.

### Evaluation and numbers

- **Recognition (Table 1).** 50 random QuickDraw categories × 10 sketches = 500 sketches per setting, scored by a CLIP zero-shot classifier (`clip-vit-large-patch14`).

| | GPT-4o | GPT-4o-mini | Claude 3 Opus | Claude 3.5 Sonnet (default) | Claude 3.5 Sonnet direct SVG | Human (QuickDraw) |
|---|---|---|---|---|---|---|
| Top-1 | 0.15 ± 0.04 | 0.04 ± 0.03 | 0.13 ± 0.04 | 0.23 ± 0.05 | 0.23 ± 0.04 | 0.27 ± 0.07 |
| Top-5 | 0.30 ± 0.06 | 0.10 ± 0.04 | 0.27 ± 0.05 | 0.44 ± 0.03 | 0.43 ± 0.06 | 0.49 ± 0.06 |

- **Human-likeness (two-alternative forced choice, 150 participants, 150 sketches over 50 classes).** SketchAgent was picked as human-drawn in 74.90 ± 3.35% of cases against direct SVG prompting. Against real human sketches, participants picked the human sketch 54.68 ± 4.61% of the time; direct prompting was picked only 38.9 ± 5.55% of the time.
- **Sequential analysis.** For sketches with 4–7 strokes (204 agent, 120 QuickDraw), CLIPScore rises as strokes accumulate in both groups.
- **Collaboration study.** 30 participants, 8 concepts, 480 sketches. Collaborative sketches reach recognition "close to those made solely by users and higher than those produced by the agent alone"; keeping only the agent's or only the user's strokes reduces recognizability (values are in a figure; not stated in text).
- **Chat-based editing.** 54 sketches; instructions followed correctly 92% of the time (94% for specified spatial relations, 88% for inferred semantic placement).
- **Ablation (Table 2, Top-1 / Top-5).** Without system prompt 0.20 / 0.42; without chain-of-thought 0.14 / 0.29; with the full-sketch example replaced by a single-stroke example 0.07 / 0.16; full method 0.23 / 0.43. Removing the in-context example entirely gave unparsable output.
- **In-context example effects (appendix C).** Changing the example from a house to a cat shifts features of the output (for example, eyes resembling the example's). A more detailed example makes outputs "overfit, closely replicating the original cat sketch".
- **Timing comparison stated:** SVGDreamer about 1.6 hours (2,000 iterations); SketchRNN about 4 seconds; SketchAgent about 20 seconds.

### Failure modes and limitations stated

- Constrained by a backbone "primarily optimized for text": the agent "often produces rich textual descriptions of object parts but struggles to convert these into effective sketching actions", giving "overly abstract and unrecognizable outputs" (example: a unicorn whose horn is described well and drawn unrecognizably).
- Human figures come out "overly simple, with an amateur style".
- It "may struggle with drawing letters and numbers".
- Direct SVG prompting gives "uniform and precise shapes" that look mechanical.

---

## 3. Render-in-the-Loop

- **Citation:** Guotao Liang, Zhangcheng Wang, Juncheng Hu, Haitao Zhou, Ziteng Xue, Jing Zhang, Dong Xu, Qian Yu. "Render-in-the-Loop: Vector Graphics Generation via Visual Self-Feedback." arXiv:2604.20730 (Beihang University; The University of Hong Kong). Venue: not stated in the text read.
- **Link:** https://arxiv.org/abs/2604.20730
- **Read:** full text, main paper and supplementary sections A–F (29 pages). Figures not viewed.

### Setup

- **Idea.** SVG generation is split into N steps. At each step the model emits one code fragment (for example one `<path>`); the cumulative SVG is rasterized; the image is fed back before the next fragment. The sequence is S = [P, C1, I1, C2, I2, …, CN, IN, ⟨END⟩], where P is the prompt (text or a target image).
- **Model.** Qwen3-VL-8B-Instruct, fine-tuned for 3 epochs on 8 H100 GPUs. This is a trained system, not an off-the-shelf agent.
- **Feedback per step.** A 224 × 224 render of the whole canvas so far (CairoSVG), encoded into 49 visual tokens, with the full history of earlier fragments and renders in context (maximum sequence length 10,240). The system prompt tells the model the user "will ONLY input a rasterized image of the current canvas state" after the first turn and to keep coordinates "within the 0-224 range".
- **Action unit.** One SVG fragment per turn. After the authors' path decomposition, the average number of `<path>` elements per SVG in the training data rises from 4 to 6.
- **Stopping.** The model is trained to emit ⟨END⟩ "when the rendered canvas matches the target".
- **Training data.** 0.65M icons and 0.2M illustrations from the public OmniSVG subset, after removing duplicates. Long paths are split into subpaths; subpaths that contain each other or overlap with non-unity opacity are merged back so "visually coupled elements remain atomic".
- **Render-and-Verify (inference only).** Each candidate fragment is rendered before it is accepted. It is rejected if the mean absolute pixel difference from the previous canvas is below ε = 0.001 (no visible contribution) or if its string similarity to the previous fragment exceeds τsim = 0.98 (repetition). On rejection the model resamples with slightly raised temperature; after a maximum number of retries Kmax (value not stated) the step is forced to ⟨END⟩. The check is said to filter "repeatedly drawing the same primitive, generating elements that are fully occluded, or placing shapes outside the visible canvas".

### Evaluation and numbers

- **Benchmark:** MMSVGBench (600 synthetic samples; text-to-SVG and image-to-SVG, icon and illustration subsets). Metrics: FID, CLIP score, aesthetic score, HPS (text-to-SVG); DINO, SSIM, LPIPS, MSE (image-to-SVG).
- **Icon subset (Table 1), selected rows:**

| Method | FID ↓ | CLIP ↑ | Aes ↑ | HPS ↑ | DINO ↑ | SSIM ↑ | LPIPS ↓ | MSE ↓ |
|---|---|---|---|---|---|---|---|---|
| OmniSVG (8B) | 130.56 | 0.276 | 4.60 | 0.242 | 0.922 | 0.893 | 0.235 | 0.040 |
| InternSVG (8B) | 128.80 | 0.291 | 4.75 | 0.246 | 0.926 | 0.901 | 0.182 | 0.034 |
| Qwen3-VL (SFT only, open loop) | 148.72 | 0.262 | 4.41 | 0.232 | 0.889 | 0.842 | 0.312 | 0.094 |
| Ours (VSF) | 127.98 | 0.294 | 4.80 | 0.249 | 0.928 | 0.908 | 0.188 | 0.031 |
| Ours (VSF + RaV) | 127.64 | 0.293 | 4.86 | 0.251 | 0.931 | 0.914 | 0.172 | 0.027 |

- **Naive loop on untrained models (Table 2).** The authors prompt "standard foundational models" (Qwen3-VL and GPT-5) to work turn by turn while seeing intermediate renders, with no special training. Result: "no consistent gain and often degrades performance".

| Subset | Setting | CLIP ↑ | Aes ↑ | HPS ↑ | DINO ↑ | SSIM ↑ | LPIPS ↓ | MSE ↓ |
|---|---|---|---|---|---|---|---|---|
| Icon | One-shot (open loop) | 0.311 | 5.026 | 0.219 | 0.902 | 0.825 | 0.387 | 0.113 |
| Icon | Naive multi-turn | 0.294 | 4.925 | 0.185 | 0.891 | 0.814 | 0.405 | 0.121 |
| Illustration | One-shot (open loop) | 0.293 | 5.195 | 0.210 | 0.894 | 0.876 | 0.345 | 0.064 |
| Illustration | Naive multi-turn | 0.281 | 4.807 | 0.167 | 0.883 | 0.852 | 0.388 | 0.075 |

  The extracted table does not label which backbone each row belongs to. The text attributes the Illustration LPIPS rise from 0.345 to 0.388 to GPT-5, and the Icon one-shot image-to-SVG values equal the GPT-5 row of Table 1.
- **Cost (Table 3).** 43.19 s versus 28.77 s per sample (1.50×); 804.31 versus 550.94 generated tokens (1.46×); rendering takes 0.038 s in total.
- **Threshold sensitivity.** Across loose, default and strict Render-and-Verify settings, CLIP varies within 0.001 and HPS within 0.003.

### Failure modes and limitations stated

- Three failure cases: (1) "Degenerative repetition" (a rainbow drawn, the house missing); (2) "Limited semantic adherence for complex states" (a normal clock instead of a melting one); (3) "Oversimplification in complex scenes".
- Without the verify step the model "tends to fall into degenerate repetition loops", for example "re-drawing the same leaf contour".
- Open-loop models "frequently mis-order layers, producing 'hidden' geometries that waste tokens".
- Limitations: 1.50× latency; fixed 224 × 224 canvases, with the trade-off against higher resolution "unexplored"; and the formulation is "purely additive", so the model "cannot explicitly undo, delete, or replace already-accepted primitives" and early errors "can only be visually compensated by later additions rather than corrected". DOM-level DELETE, REPLACE and MODIFY operations are named as a direction.
- The authors argue scalar rewards in reinforcement-learning approaches "compress rich visual information into a single number".

---

## 4. Painter (2023)

- **Citation:** Reza Pourreza, Apratim Bhattacharyya, Sunny Panchal, Mingu Lee, Pulkit Madan, Roland Memisevic. "Painter: Teaching Auto-regressive Language Models to Draw Sketches." arXiv:2308.08520v1, 16 Aug 2023 (Qualcomm AI Research).
- **Link:** https://arxiv.org/abs/2308.08520
- **Read:** full text (10 pages). Figures not viewed.

### Setup

- **Model.** A pre-trained text LLM (OPT-125M or OPT-1.3B) made multimodal by adding residual single-head cross-attention blocks in every layer except the last. Image features come from a frozen pre-trained ResNet-50, chosen because ViT or CLIP encoders "are highly biased toward high-level visual features" while the task needs "pixel-level visual information". The LLM is fine-tuned; this is not an off-the-shelf agent.
- **Action format.** Plain text with the default tokenizer and no special tokens: `<stroke> color R G B width W points x1 y1, x2 y2, ..., xL yL </stroke>`, wrapped in `<response>` tags after a `<command>` prompt. Coordinates are strings on a 256 × 256 canvas. Draw actions use black ink at 1 pixel; remove actions redraw the object in white ink at 2 pixels.
- **Feedback loop.** One stroke per model call. Each generated stroke is drawn on the canvas "on-the-fly using an off-the-shelf line drawer", and the next prompt contains the updated canvas image and the strokes so far ("recursive prompting"). During training, prompts are augmented with intermediate canvas states.
- **Tasks (6):** generate-all, generate-partial, remove-all, remove-partial, reproduce, classification.
- **Data.** "Multi-Object-Quick-Draw", built from QuickDraw (345 classes) with Visual Genome relationships or location tags; about 2M samples used, about 1,000 held out for evaluation. Training is regularized on The Pile to keep language ability. One epoch, Adam, learning rate 1e-5, batch size 4, two A100 GPUs. Inference uses greedy decoding for classification and top-p 0.9 otherwise.

### Evaluation and numbers (Table 3)

| Model | Training data | Classification accuracy (%) | remove-all PSNR (dB) | remove-partial PSNR (dB) | reproduce PSNR (dB) |
|---|---|---|---|---|---|
| OPT-125M | Multi-Object-Quick-Draw | 34.50 | 20.15 | 22.69 | 17.74 |
| OPT-125M | + The Pile | 17.57 | 20.25 | 22.95 | 17.21 |
| OPT-1.3B | Multi-Object-Quick-Draw | 3.20 | 19.56 | 22.27 | 17.20 |
| OPT-1.3B | + The Pile | 40.26 | 20.64 | 23.90 | 16.97 |

Generation tasks are shown only qualitatively: "an extensive user-study is out of budget of this work".

### Failure modes and limitations stated

- Classification accuracy "is quite low"; two causes given: exact-match scoring (for example "pillow under a cat" versus "cat on a pillow") and visually similar classes ("birthday cake" versus "cake").
- Object vocabulary is limited to the 345 QuickDraw classes.
- No ablation with the visual feedback loop removed is reported.

---

## 5. PaintCopilot

- **Citation:** Yunge Wen, Yaluo Wang, Yuancheng Shen, Robert Krüger, Paul Pu Liang. "PaintCopilot: Modeling Painting as Autonomous Artistic Continuation." arXiv:2605.20941 (Massachusetts Institute of Technology and Harvard University appear in the author block; other affiliations were not captured in conversion). Venue: not stated in the text read. Demo named in the paper: https://paintcopilot.darkmesh.art (not fetched).
- **Link:** https://arxiv.org/abs/2605.20941
- **Read:** full text of the main paper (16 pages). Figures not viewed; some equations were garbled in conversion.

### Setup

- **Problem.** "Autonomous artistic continuation": from the current canvas and stroke history, produce plausible next painting actions "without fixing the final image in advance". The paper contrasts this with target-driven neural painting, where a reference image is reconstructed.
- **Models.** Three small task-specific trained models, not a language model:
  - **Target Predictor.** A compact Vision Transformer working in the latent space of a Stable Diffusion VAE. It regresses a provisional target image from the current canvas in one forward pass and updates after each new stroke. Loss: 0.8 · L1 + 0.2 · MSE on latents.
  - **Stroke Predictor.** A causal Transformer with flow matching. It samples the next stroke as an 8-dimensional vector `(x, y, p, r, θ, R, G, B)`: position, pressure, size, angle, color. It is conditioned on the canvas latent and the 50 most recent strokes.
  - **Region Sampler.** A conditional VAE that generates a stroke sequence inside an artist-drawn lasso region given a semantic label (for example eyes, nose, mouth). Positions are in coordinates local to the region's bounding box.
- **Brush representations.** Tip-based stamps `(x, y, r, θ, p, c)` with alpha = warped tip texture × p^2.5 (Hard Round or an image tip); and a differentiable 2D Gaussian brush parameterized by `(x, y, σx, σy, θ, c)` (the start of this tuple was partly lost in conversion). Stamps are composited with alpha-over blending. Stroke parameters can be optimized against a target image with Adam under a mean-squared-error objective in linear RGB.
- **Four interaction workflows:** Dynamic Brush (refine the stroke just drawn toward the target), Optimize History (re-optimize earlier strokes), Stroke Completion (the model paints stroke after stroke until the artist resumes or a preset maximum is reached), Region Inpainting.
- **Training data.** 3,000 classical portraits, each with a generated sequence of 300–400 parametric strokes and the canvas after every stroke. The sequences come from a stroke-based rendering pipeline, not from recorded painters. Ordering is coarse to fine: 15 semantic labels ordered from large regions to facial details (BiSeNet and MediaPipe Face Mesh); within a region, positions are sampled from DINO attention and sorted by `100 · (normal variation) + attention` so that "flatter, less-salient positions" come earlier; brush size decays linearly from a region-specific maximum to minimum.
- **Observation from the authors' own stylus traces:** "Larger brush sizes are concentrated earlier in the sessions", and stroke lengths are strongly right-skewed.

### Evaluation and numbers

- **Held-out set:** 100 paintings. The authors say these checks "do not measure artistic validity".
- **Target Predictor:** at a blank canvas LPIPS 0.89 and PSNR 4.88 dB; "After just 11% of strokes" LPIPS 0.48 and PSNR 17.40 dB.
- **Stroke Predictor:** mean L1 distance to the reference next stroke 0.100 across dimensions; highest error in color channels, lowest in brush size; error peaks mid-process.
- **Region Sampler:** reconstruction mean L1 0.179; samples differ from one another (non-zero pairwise variation).
- **Deployment study.** Ten participants (ages 23–28; 0–26 years of drawing experience; three professional artists), two weeks, at least three paintings each.
  - Ratings on seven-point scales: Control 4.40 (SD 1.90), Ownership 4.30 (SD 1.89), Contribution 3.50 (SD 1.65), Alignment 3.80 (SD 1.62).
  - Most-used workflow early: Dynamic Brush (9 of 10). Later stages were more varied.
  - Target setting: five set targets manually, two relied on prediction, one used both, two used neither.
  - Whether lasso selection made them more willing to allow larger changes: mean 3.78 of 7 (SD 1.20, nine participants).
  - Future use: five probably or definitely yes, two unsure, three probably or definitely no.

### Failure modes and limitations stated

- The predictor read one participant's landscape as a portrait until more landscape detail was added.
- Participants stopped autonomous painting when it "covered previously drawn facial details" or "turned a sketch into large, blurred regions of color".
- Generated strokes "overwrote existing details, introduced unexpected colors, or failed to follow the intended subject"; latency "could interrupt the natural rhythm of drawing"; less useful for styles needing clear shapes (anime) than for layered, impasto-like painting.
- Limitations: portraits only; stroke sequences generated by a rendering pipeline "rather than recorded from real painters"; only a limited history of strokes is modeled; no controlled comparison with other forms of assistance; similarity to a reference continuation "cannot by itself determine artistic validity".
- Framing the authors offer: "generated results" versus "generated material" that gains value through being revised.

---

## 6. Robot painting: FRIDA and IMPASTO

### 6a. FRIDA

- **Citation:** Peter Schaldenbrand, James McCann, Jean Oh. "FRIDA: A Collaborative Robot Painter with a Differentiable, Real2Sim2Real Planning Environment." arXiv:2210.00664 (Carnegie Mellon University). Venue: not stated in the text read.
- **Link:** https://arxiv.org/abs/2210.00664 ; project page named in the paper: https://pschaldenbrand.github.io/frida/
- **Read:** full text (9 pages). Figures not viewed; the pseudo-code of Algorithm 1 was partly lost in conversion.

**Setup**

- **Hardware.** Rethink Sawyer robot; Canon EOS Rebel T7 camera viewing the canvas; 11 × 14 inch canvas board; premixed acrylic paint with up to 12 colors; a rag and water for cleaning the brush when switching colors; the brush held perpendicular to the canvas; indirect diffused lighting because direct light causes glare on wet paint.
- **Stroke parameters.** Shape `(h, l, b)`: thickness h (how far the brush is pressed toward the canvas), length l, bend b (how far the stroke bends up or down). Plus location `(x, y)`, orientation θ, and RGB color ρ. The trajectory is a cubic Bézier curve whose horizontal coordinates interpolate from 0 to l and whose vertical coordinates are 0 at the ends and b at the center points.
- **Simulator built from real strokes ("real2sim2real").** During calibration the robot paints random strokes; a small network `param2stroke` (two linear layers, two convolutional layers, a bilinear upscaler) learns to map `(h, l, b)` to the stroke's appearance map. Positioning, rotation and stamping onto the canvas use existing differentiable operations, so few real strokes are needed.
- **Planning.** A plan of n strokes is initialized by uniform random sampling of stroke parameters and optimized by gradient descent through the differentiable renderer against one or more objectives. The first batch of strokes is executed; the camera photographs the canvas; the remaining plan is re-optimized on top of the photograph. An optional first optimization pass can use a different objective.
- **Objectives.** CLIP image–text similarity; a style loss (Earth Mover's Distance between VGG features); simple replication (L2 between pixels); semantic replication (L2 between features of CLIP's last convolutional layer).
- **Feedback.** A camera photograph of the real canvas after each executed batch; batch size: not stated in the text read.

**Evaluation and numbers**

- Stroke model versus DiffVG: average L1 distance between modeled and real strokes over 50 samples is significantly lower for FRIDA (p < .01); values are in a figure.
- Sim-to-real comparison against Huang et al. 2019 and Schaldenbrand & Oh 2021 is shown as figures. The text says Huang et al.'s strokes, "huge in size" with "varying opacity", gave a robot painting "vastly dissimilar to both the simulation and target image".
- Survey: 103 Amazon Mechanical Turk participants, six painting pairs, 10 evaluators per question and pair. 73.3% chose the semantic-objective painting as looking most like the target and 68.3% chose it as capturing the high-level ideas; both significantly above 50% (p = 0.01).
- Replanning: without it, deviation from the initial plan "grows linearly" as strokes are executed; an example run shows the plan after 200 strokes.

**Limitations stated**

- "painting with discrete color options, brush strokes assumed to be independent, no modelling of the wetness of paint, not modeling how much paint is on the brush, and the brush being fixed perpendicular to the canvas."
- The system's adaptation of goals is "far more constrained" than the artistic process it cites.
- Palette preparation is done by a human.

### 6b. IMPASTO

- **Citation:** Yingke Wang, Hao Li, Yifeng Zhu, Hong-Xing Yu, Ken Goldberg, Li Fei-Fei, Jiajun Wu, Yunzhu Li, Ruohan Zhang. "IMPASTO: Integrating Model-Based Planning with Learned Dynamics Models for Robotic Oil Painting Reproduction." arXiv:2603.29315. Venue: not stated in the text read.
- **Link:** https://arxiv.org/abs/2603.29315
- **Read:** main paper in full (about 8 pages of body); appendices A–D not read. Figures not viewed.

**Setup**

- **Goal.** Given only a sequence of images of an oil painting by a human artist, infer and execute strokes (trajectory, force, color) that reproduce it. There are no action demonstrations and no painting simulator; the robot learns from its own play.
- **Hardware.** 7-DoF Franka Emika Panda; an external 6-axis force/torque sensor (0.1 N to 4 N); a round synthetic brush trimmed to 5 cm, held perpendicular; an 18 × 21 inch board; 24 premixed pigments; a motorized water spinner that cleans the brush between strokes; a top-down Intel RealSense D435 camera whose images are undistorted, warped to the canvas plane and cropped.
- **Stroke parameters.** A quadratic Bézier curve with start `p0 = (x0, y0)` in image pixels, length `l`, bend `b`, in-plane orientation `α` (degrees), normal force `F` (controls thickness and width), and color `C = (R, G, B, A)` in [0, 1]^4. The action vector fed to the model is 6-dimensional: `(x0, y0, l, b, F, α)`. Compared with FRIDA, the press-depth parameter h is replaced by force F.
- **Color** is predicted separately by nearest-neighbor search over a database of pigment patches (linear RGB, Mahalanobis distance); transparency by a ratio test.
- **Dynamics model.** A U-Net that takes the current canvas crop and a pre-rendered image of the candidate stroke and predicts the next canvas. Inputs are cropped around the stroke and resized to 100 × 100 grayscale. Trained with a weighted L1 loss that emphasizes changed pixels, on self-play data with uniformly random actions.
- **Planning.** Receding-horizon model predictive control: optimize H = 5 actions with MPPI sampling from heuristic initializations, "execute the first two before replanning", re-observe the canvas, repeat.
- **Feedback.** A camera image of the canvas at each replanning cycle.

**Evaluation and numbers**

- Dynamics model trained on 900 self-play samples reaches unweighted L1 = 0.0285 on next-canvas prediction.
- Single strokes (five expert oil painters, 12 strokes each): versus the FRIDA-CNN baseline, planning weighted-L1 loss is 16.45% lower, execution loss 19.48% lower, LPIPS 35.36% lower. Versus the authors' linear-regression variant: 5.28%, 5.33%, 18.21%. Versus heuristics only (execution, LPIPS): 21.21%, 15.68%.
- Overlaid strokes (50 random robot strokes): planning loss 10.42% lower and execution loss 12.28% lower than FRIDA-CNN.
- Multi-stroke paintings by an artist ("Flower", 17 strokes; "Fish", 18 strokes), with the images at steps 5, 10, 15 and the end used as targets:

| | Flower planning L1 ↓ | Flower execution L1 ↓ | Flower LPIPS ↓ | Fish planning L1 ↓ | Fish execution L1 ↓ | Fish LPIPS ↓ |
|---|---|---|---|---|---|---|
| FRIDA-CNN | 0.0597 | 0.0501 | 0.1619 | 0.0519 | 0.0523 | 0.1204 |
| IMPASTO-UNet | 0.0427 | 0.0464 | 0.1293 | 0.0421 | 0.0452 | 0.1117 |

- One "rather complex painting" was approximated in 204 steps.

**Failure modes and limitations stated**

- The stroke representation "cannot capture highly complex stroke patterns, such as serif-like endings or abrupt direction changes".
- "Brushstroke execution is inherently stochastic"; the authors control brush and paint state to reduce variability in the reported experiments.
- The force controller holds vertical position after contact is established, relying on the canvas being "approximately flat over the scale of a single stroke".
- A dedicated limitations section: none in the part read.

---

## 7. Neural stroke-based painting: three briefer notes

### 7a. Learning to Paint

- **Citation:** Zhewei Huang, Wen Heng, Shuchang Zhou. "Learning to Paint with Model-based Deep Reinforcement Learning." arXiv:1903.04411 (Megvii; Peking University). EASEL cites it as ICCV 2019.
- **Link:** https://arxiv.org/abs/1903.04411
- **Read:** partial (sections 3 "Painting Agent" and 4 "Stroke-based Renderer" in full; introduction, experiments and ablations by keyword search).
- **Stroke parameterization (13 values):** `a = (x0, y0, x1, y1, x2, y2, r0, t0, r1, t1, R, G, B)`. The first six are the three control points of a quadratic Bézier curve; `(r0, t0)` and `(r1, t1)` "control the thickness and transparency of the two endpoints"; `(R, G, B)` is the color. This is the same layout as EASEL's 13 parameters.
- **State and feedback:** the agent sees the current canvas, the target image and the step number. Images are resized to 128 × 128.
- **Action bundle:** the agent predicts k strokes per step; k = 5 "is a good choice". Agents are trained for 100, 200, 400 and 1,000 strokes; "larger stroke numbers contribute to better painting quality". Painting 200 strokes takes about 2.1 s on a CPU.
- **Training:** a neural renderer stands in for the paint program so that gradients flow through rendering (model-based DDPG). Reward is the change in a WGAN-GP discriminator score between steps. The text reports an L2 distance 5× smaller than DDPG with patch-level rewards and 20× smaller than the original DDPG.
- **Coarse-to-fine ordering:** not a built-in procedure. The caption of Figure 1 says "Our agent tends to draw in a coarse-to-fine manner", as learned behavior.
- **Limitations stated in the parts read:** none found. (FRIDA's authors report that these unconstrained strokes did not transfer to a real robot; see 6a.)

### 7b. Paint Transformer

- **Citation:** Songhua Liu, Tianwei Lin, Dongliang He, Fu Li, Ruifeng Deng, Xin Li, Errui Ding, Hao Wang. "Paint Transformer: Feed Forward Neural Painting with Stroke Prediction." arXiv:2108.03798. EASEL cites it as ICCV 2021.
- **Link:** https://arxiv.org/abs/2108.03798
- **Read:** partial (sections 3.1, 3.5, parts of 3.3–3.4, implementation details, conclusion, appendix A; by keyword search).
- **Stroke parameterization:** straight-line strokes with shape parameters center `x, y`, height `h`, width `w`, rotation angle `θ`, plus color parameters (the list of color values was cut off in conversion; the conclusion describes "straight-line strokes with uniform colors"). Each predicted stroke also has a confidence that is thresholded to decide whether it is drawn at all.
- **Prediction:** a Transformer predicts a set of up to N = 8 strokes per 32 × 32 patch in one feed-forward pass, given the target patch and the current canvas patch. Training uses randomly synthesized strokes, with no dataset of paintings.
- **Coarse-to-fine ordering (built in at inference):** the model runs on K scales; K is the smallest value such that P × 2^K ≥ max(H, W), with P = 32. At scale k the image and the current canvas are cut into 2^k × 2^k non-overlapping patches, all processed in parallel; each scale starts from the previous scale's output. Default K = 4 at 512 × 512. Training mirrors this: 8 background strokes on a 64 × 64 canvas, then 8 more per 32 × 32 block.
- **Limitations stated:** only straight-line, uniform-color strokes; "It may further improve the painting quality of long but narrow areas if cross-patch context is exploited."

### 7c. Stylized Neural Painting

- **Citation:** Zhengxia Zou, Tianyang Shi, Shuang Qiu, Yi Yuan, Zhenwei Shi. "Stylized Neural Painting." CVPR 2021. arXiv:2011.08114.
- **Link:** https://arxiv.org/abs/2011.08114
- **Read:** partial (overview, neural renderer description, "Progressive rendering", appendix 6.2 and Tables 4–7; by keyword search).
- **Approach:** not an agent. Stroke parameters are searched by gradient descent through a neural renderer made of a shading network (color and shape) and a rasterization network (silhouette).
- **Stroke parameterizations (appendix tables):**

| Brush | Shape parameters | Color parameters | Count |
|---|---|---|---|
| Oil-painting brush | `x0, y0, h, w, θ` | `R0, G0, B0, R2, G2, B2` at head and tail; A fixed to 1 | 5 + 6 |
| Marker pen | `x0, y0, x1, y1, x2, y2, d` (quadratic Bézier, constant thickness d) | `R, G, B, A` | 7 + 3 as printed |
| Watercolor ink | `x0, y0, x1, y1, x2, y2, r0, r2` (thickness at both ends) | `R0, G0, B0, R2, G2, B2, A` | 8 + 7 |
| Color tape | `x0, y0, h, w, θ` (rotated rectangle, θ in [0, 180°]) | `R, G, B`; A fixed to 1 | 5 + 3 |

  (The appendix table prints the second set of color subscripts inconsistently as R1, G2, B2; the prose uses R2, G2, B2. The marker-pen count of 3 beside four listed values is as printed.)
- **Coarse-to-fine ordering:** "progressive rendering": search first on a single 128 × 128 canvas, "then divide the canvas into m × m blocks (m = 2, 3, 4, ...) with overlaps" (the rest of the sentence was lost in conversion). Because the result is vector strokes it can be rendered at any resolution (1024 × 1024 examples).
- **Limitations stated in the parts read:** none found. Hertzmann (2022) describes this class of method as "a costly optimization process".

---

## 8. Hertzmann on process

### 8a. "Toward Modeling Creative Processes for Algorithmic Painting"

- **Citation:** Aaron Hertzmann. "Toward Modeling Creative Processes for Algorithmic Painting." International Conference on Computational Creativity (ICCC) 2022. arXiv:2205.01605 (Adobe Research).
- **Link:** https://arxiv.org/abs/2205.01605
- **Read:** full text (10 pages). Lines shorter than about 40 characters were dropped in conversion, so a few sentence endings and the body of Table 1 are incomplete. Figures not viewed.

**What the paper is.** A position paper with no system and no experiments. It argues from artists' accounts and the author's own experience of learning digital painting, then sketches a computational framework.

**Two claims about creative practice**

- Creative work is "often driven by vague, high-level goals, such as 'make a good painting.'" The author argues "an artwork's apparent goals and style emerge from the creative process", against formulations that treat them as fixed in advance.
- "Exploratory processes play a key role: different painting strategies will lead to different outcomes, rather than being purely a function of goals."

**How existing approaches are characterized**

- *Procedural methods* (Haeberli 1990; Litwinowicz 1997; Hertzmann 1998): the algorithm defines the steps for each stroke; they "rely on hard-coded, low-level strategies" such as "draw big strokes before small strokes" and "do not easily adapt to different styles, inputs, or goals".
- *Optimization methods*: an objective (usually a perceptual image loss) and a generic optimizer; "the choice of objective function, its parameters, and any training data, define the artistic style". They "do not model human search strategies".
- *Deep painting agents* (Huang et al. 2019 and others): "optimization algorithms that search for procedures", "limited to a single style and without explicitly modeling human search".
- "a knowledgable viewer can generally recognize the class of algorithms used, and sometimes the specific algorithm."
- On open-ended search (Stanley and Lehman): the author argues innovators do have a goal, "expressed at a very high level"; working "toward a high-level goal with an open-ended process" is "not … aimless exploration".

**Evidence offered from artists**

- Picasso: "I don't know in advance what I am going to put on canvas any more than I decide beforehand what colors I am going to use".
- Francis Bacon: "one has an intention, but what really happens comes about in working".
- Gerhard Richter: "I want to end up with a picture that I haven't planned"; chance is used "to eradicate my mistakes, to destroy what I've worked out wrong, to introduce something different and disruptive".
- The Beatles' "Get Back" developing from improvisation; improv theater described as driving on a foggy road seeing only the next stretch.

**Observations from the author's own painting**

- A watercolor of a building that frustrated him was rescued by switching strategy to ink outlines, "in a way that violated my original goals"; he was happy with it anyway.
- "art comes from a process; I cannot choose the outcome of a new artwork when I begin. I can't even predict it."
- Placing the reference photograph beside a painting "made the painting look 'wrong'", showing every technical flaw; "Second, I didn't care. I still liked the painting more."
- "The goal of painting is to make a good picture." "Good" for him "does not mean photorealistic, or even accurate".
- Early choices dominate: "Something so seemingly inconsequential as starting with a dark background would lead to a painting with a completely different character". Steering far from where a painting began "is rarely worthwhile".
- Medium follows subject: oil simulation for smooth tonal gradients, opaque solid brushes for a scene that clusters into a few colors, semi-transparent layered strokes for a glass object.
- Deciding what to work on next is mostly intuition: "conscious deliberation would take forever". At times he stops and stares, "sometimes comparing it to the real subject".
- He "tend[s] to transition from exploration to refinement".
- "One of the biggest problems is deciding when to stop"; with physical media "each new change would make it worse". "Digital tools and 'undo' are more forgiving".
- Viewers read intent into a picture that differs from how it actually evolved.

**Proposed framework**

- **Underspecified problems.** A problem "for which there are many valid solutions that correspond to different high-level choices" (media, abstraction, style, emphasis, exaggeration, apparent intent). Example phrasing: "make me a nice painting of a tree in any style".
- **A perceptual model / artificial critic.** The objective would be a model "of the artist's judgment of their own work-in-progress", covering aesthetics, scene perception and novelty. He calls this "a 'grand challenge' problem" and says "it does not need to truly capture human perception to lead to useful painting algorithms". Human judgments could stand in, but "Including humans in the loop limits an approach's usefulness".
- **The search procedure matters as much as the objective.** It "can make up for limitations of the perceptual model". Elements:
  - *Explicit task decomposition:* "a loop of selecting a current strategy, and, within this strategy, selecting the next task to perform, and then performing it for some duration, and then selecting the next task"; the classes of strategies and tasks "would likely be done by the algorithm designer".
  - *Transition from exploration to optimization:* early on the loss "may play a small role, whereas later steps should largely be refinement".
  - *Randomness:* "more important early in the process"; a random early strategy choice "could lead to an entirely different output", while late randomness "may only provide a bit of stroke jittering".
  - *Learned versus procedural decisions:* score candidate changes with the loss and "randomly pick from the high-scoring options"; or hand-author rules for early stages; or learn parameters from user ratings.

**Limitations stated.** The proposal is a sketch; building it involves "difficult 'grand challenge' problems, such as … sufficiently approximating how a viewer perceives a new painting". The author presents his painting experience as an amateur's.

### 8b. "Painterly Rendering with Curved Brush Strokes of Multiple Sizes"

- **Citation:** Aaron Hertzmann. "Painterly Rendering with Curved Brush Strokes of Multiple Sizes." SIGGRAPH 98 (New York University).
- **Link:** https://www.mrl.nyu.edu/publications/painterly98/hertzmann-siggraph98.pdf (the author's lab copy; a 6-page PDF)
- **Read:** full text of that PDF. Figures not viewed; parts of the pseudo-code lost lines in conversion.

**The layered, coarse-to-fine procedure**

- Input: a source image and a list of brush radii R1 … Rn. The canvas starts as a constant color. Layers are painted "from largest to smallest".
- For each radius Ri: build a reference image by blurring the source with a Gaussian of standard deviation fσ · Ri. "The idea is to use each brush to capture only details which are at least as large as the brush size."
- `paintLayer`: compute the pointwise color difference between canvas and reference (Euclidean distance in RGB). Step over a grid of spacing fg · Ri. In each grid cell, sum the error; if the area error exceeds the threshold T, find the point of largest error in the cell and start a stroke there. Areas that already match within T "are left unchanged".
- All strokes of a layer are planned first and then drawn "in random order to prevent an undesirable appearance of regularity" (implemented with a Z-buffer and random depth per stroke).
- The initial canvas is given a special color whose difference from every color is maximal, so the first layer covers everything.
- The first version was based on a Laplacian pyramid; it "caused unwanted artifacts" because the painting deliberately does not reconstruct lower levels perfectly. The final algorithm recomputes "the difference images after every step of the painting", so each layer responds to what is actually on the canvas.
- Earlier layers stay visible: "brush strokes from earlier layers are still visible in the painting". No stroke clipping is used; "small scale refinements of later layers automatically 'fix' the edges of earlier layers".
- Motivation from practice: "an artist will begin a painting as a rough sketch, and go back over the painting with a smaller brush to add detail"; a footnote gives one reason as "to establish the composition before committing fine details". Fine strokes are used "only where necessary to refine the painting".
- The emphasis rule "assumes that detail areas contain the most 'important' visual information"; other choices (foreground, figures) "would require semantic interpretation".

**Curved strokes**

- A stroke is a constant-color, constant-thickness cubic B-spline drawn by dragging an anti-aliased circular mask.
- Start at (x0, y0) with the reference color there. Each next control point is placed a distance R away in the direction normal to the image gradient (Sobel-filtered luminance, L = 0.30 r + 0.59 g + …), choosing whichever of the two normal directions bends least from the previous direction. A filter constant fc can exaggerate or reduce curvature.
- The stroke ends at the maximum length, at a vanishing gradient, or, past the minimum length, when the reference color at the point is closer to what is already on the canvas than to the stroke's color.
- The distance between control points equals the brush radius, so "very large brushes create broad sketches".

**Style parameters**

- Approximation threshold T; brush sizes (smallest radius, number of brushes, size ratio); curvature filter fc; blur factor fσ; minimum and maximum stroke length; opacity α; grid size fg; color jitter (hue, saturation, value, red, green, blue).
- Four example styles. "Impressionist": T = 100, R = (8, 4, 2), fc = 1, fs = .5, a = 1, fg = 1, minLength 4, maxLength 16. "Expressionist": T = 50, fc = .25, a = .7, minLength 10, value jitter .5. "Colorist Wash": T = 200, a = .5, RGB jitter .3. "Pointillist": R = (4, 2), fg = .5, stroke lengths 0, value jitter 1, hue jitter .3.
- Desired properties of style parameters: intuitive, consistent, robust, independent.
- "We have found that a limited range of brush sizes often works best."
- A note on color metrics: the author also tried CIE LUV distance and says "Surprisingly, we found that these" (the sentence was cut off in conversion).

**Evaluation and limitations.** No quantitative evaluation; results are shown as images. Stated scope: "we do not attempt to imbue 'creativity' into the algorithms"; the composition comes from the input photograph; physical simulation of media is out of scope; richer stroke models ("pressure, bristles") are future work.

---

## 9. Judges

A scope note that applies to 9a and 9c: both evaluate **text critiques of artworks written by vision-language models**. The thing being scored is a piece of writing about a painting, with the painting and an expert critique as reference. Neither scores the visual quality of an image. 9b (PPaint) does score images.

### 9a. Cross-cultural expert-level art critique evaluation

- **Citation:** Haorui Yu, Xuehang Wen, Fengrui Zhang, Qiufeng Yi. "Cross-Cultural Expert-Level Art Critique Evaluation with Vision-Language Models." arXiv:2601.07984v3, 24 Feb 2026 (cs.CL).
- **Link:** https://arxiv.org/abs/2601.07984
- **Read:** main paper in full; appendices A–C in part (prose read; tables 8–13 and appendices D–E not read in full). Several tables lost their row labels in conversion.

**Judge setup**

- **Three tiers.**
  - Tier I: four automated text metrics. Dimension Coverage Ratio (keyword matching against culture-specific dimensions), Cultural Semantic Alignment (TF-IDF cosine), Critique Depth Score (level keywords weighted ℓ/15), Linguistic Quality Score (length and sentence complexity).
  - Tier II: a single LLM judge scores five dimensions on a 1–5 scale: Coverage, Alignment, Depth, Accuracy, Quality. The aggregate is their mean. The judge works in "reference-guided mode": it compares the model's critique with an expert reference critique. A reference-free mode exists; "All results in this paper use reference-guided evaluation."
  - Tier III: the aggregate is mapped to human expert ratings with a fitted sigmoid, S* = 1 + 4 · σ(a · S + b), fitted on 295 human-scored items and tested on 155.
- **Judge model:** Claude Opus 4.5 (`claude-opus-4-5-20251101`), 800 max tokens, JSON-constrained rubric with integer 1–5 scores. Chosen from eight candidates for "stable rank discrimination", "consistent cultural gap direction" and "absence of self-favouritism".
- **Parse failures:** missing dimensions default to 3.0; API errors return 3.0 and are flagged for retry.
- **Scope:** 15 vision-language models, 294 samples, six cultural traditions, 4,405 evaluations. Models were prompted at temperature 0.7 with a unified prompt.

**Agreement statistics**

- **Between two LLM judges:** ICC(2,1) from −0.50 (Claude Opus 4.5 with GPT-5, n = 150) to 0.12 (Claude Sonnet with GPT-5, n = 150), "all below our 0.6 threshold". The authors describe "systematic scale mismatches": "OpenAI models provided higher scores (mean 4.1-4.5) while Claude models were stricter (3.4-4.0)".
- **Between human experts** (three annotator pairs, 299 dual-rated items, 1–5 scale in 0.5 steps): weighted κ = 0.43 overall (95% CI [0.39, 0.45]); 0.54 for surface dimensions (Coverage, Quality); 0.35 for Alignment, Depth and Accuracy.
- **Automated metrics versus judge:** ICC 0.02 (coverage), 0.17, 0.18, −0.17. Against human scores (n = 450) the four metrics correlate at r between 0.27 and 0.53. Keyword coverage overestimates by +0.85 relative to the judge; semantic alignment and depth underestimate by −1.07 and −0.89.
- **Calibration:** held-out mean absolute error 0.454 before and 0.446 after (−1.7%). Sigmoid versus isotonic regression: 0.446 versus 0.449. Calibration "degrades for Islamic (−6.5%) and Indian (−6.4%)" samples.
- **Ranking resolution:** bootstrap intervals separate 6 of 14 adjacent-rank pairs; mid-table ranks "should be interpreted as performance bands rather than strict orderings".

**Pairwise versus pointwise.** Not studied. All scoring is pointwise, rubric-based.

**Known biases reported**

- **Culture.** Western art critiques score higher: the Chinese–Western gap is −0.39 (Cohen's d = −0.74, p < 0.001); 13 of 15 models show it (largest GPT-4o-mini at −1.08; GPT-5.2 at +0.07).
  - Within landscapes only the gap is larger (d = −0.93).
  - A blind pilot (n = 50, GPT-4o critiques) removing the culture tag from the judge prompt widened the gap (−0.61 versus −0.54). The authors read this as the judge having "slightly compensated for cultural difficulty when the culture tag was visible".
  - The paper notes "cross-judge scale incompatibility precludes definitive multi-judge confirmation".
- **Judge leniency differs by provider** (above).
- **Rating scale granularity.** Relabeling 1–5 as 0–5 changed nothing (test MAE 0.4462 in both); a quantized integer 0–5 simulation had higher error (0.4870). This was a retrospective simulation with no new judge calls.
- **Few-shot prompting of the critique writers** lowered performance as examples were added ("possibly due to attention dilution or style over-fitting").
- **Fluency masks shallowness.** Linguistic quality varies least across models (σ = 0.24); Depth (σ = 0.56) and Alignment (σ = 0.48) discriminate most. Models "cite cultural terms generically" without saying how they show in the painting.

**Limitations stated.** Chinese and Western samples dominate; only Chinese–English bilingual critiques; zero-shot only; fixed 1–5 rubric; one judge.

### 9b. PPaint

- **Citation:** Yuanpei Zhao, Jie Lin, Chao Zhang, Yilin Wang, Mao Li, Chenhui Li, Jie Hou, Tangjie Lv. "Preferences Order, Ratings Anchor: From Fused Expert Aesthetic Ground Truth to Self-Distillation." arXiv:2605.19776 (includes NetEase Fuxi AI Lab). Venue: not stated in the text read.
- **Link:** https://arxiv.org/abs/2605.19776
- **Read:** main paper in full (about 9 pages); appendices A–E only by keyword search (27 pages in total).

**Setup**

- **Data.** 150 Chinese paintings (50 each of flower-and-bird, landscape, figure). Five aesthetic dimensions: brush technique, coloration, composition, artistic conception, overall quality. 15 domain experts, five per category.
- **Matched protocols.** The same experts judge the same images under both:
  - *Rating (pointwise):* integer 1–5 per image and dimension; 3,750 scores.
  - *Preference (pairwise):* A wins / Tie / B wins for two paintings of the same category on one dimension; 45,900 judgments. Each category uses 612 of the 1,225 possible pairs. At this budget, Elo rankings reach 0.986 SRCC against the full set in a subsampling study.

**Pairwise versus pointwise findings (human experts; Table 2, averages over 15 category–dimension groups)**

| Diagnostic | Preferences | Ratings | Relative gap |
|---|---|---|---|
| Kendall's W (agreement among experts) | 0.795 | 0.697 | +14.1% |
| Split-half Spearman (ranking stability) | 0.836 | 0.757 | +10.4% |
| Triplet separation (high / medium / low tiers) | 0.92 | 0.86 | +7.0% |
| To-consensus pairwise ranking accuracy | 0.787 | 0.694 | +13.4% |

- The advantage holds in 14 of 15 groups; it "tends to be larger on more subjective dimensions such as artistic conception".
- Stated weakness of preferences: each judgment is local and gives "a latent ranking with arbitrary units". Stated weakness of ratings: "annotators calibrate the score range differently".
- An appendix line found by search: expert tie rates range "from 0% to 25.7%", and "Higher tie rates correlate with lower consensus agreement".

**Fusion into one ground truth**

- Preferences set the order; low-disagreement rating examples act as anchors for the 1–5 scale; a shared sigmoid maps latent scores to 1–5.
- Two independent constructions, anchored Elo and anchored Davidson Bradley–Terry (which models ties), agree: SRCC 0.9951, PLCC 0.9941, 98.5% of induced pairwise decisions.
- Without anchors the two diverge: mean absolute error between them rises from 0.157 to 0.282, and 8 of 15 groups pass a Kolmogorov–Smirnov test instead of 15 of 15.

**Model judges (Table 3; mean SRCC / PLCC against the fused expert ground truth; one forward pass per image, greedy decoding, except where noted)**

| Judge | Mean SRCC | Mean PLCC |
|---|---|---|
| Gemini-3.1-Pro (pointwise) | 0.746 | 0.805 |
| Gemini-3-Flash (pointwise) | 0.733 | 0.785 |
| Claude-Sonnet-4.6 (pointwise) | 0.700 | 0.714 |
| Qwen3.6-Plus (pointwise) | 0.648 | 0.694 |
| Doubao-Seed-1.6 (pointwise) | 0.587 | 0.591 |
| Qwen3-VL-Plus (pointwise) | 0.574 | 0.526 |
| GPT-5.4-Mini (pointwise) | 0.534 | 0.531 |
| ArtiMuse (dedicated aesthetic model) | 0.686 | 0.638 |
| Qwen3-VL-32B (pointwise) | 0.663 | 0.664 |
| Qwen3-VL-8B (pointwise, base) | 0.504 | 0.512 |
| InternVL3.5-38B (pointwise) | 0.370 | 0.363 |
| InternVL3.5-8B (pointwise) | 0.255 | 0.236 |
| Qwen3-VL-8B, full pairwise comparison + Elo, no training | 0.638 | 0.630 |
| EvoQuality-style majority-vote distillation | 0.628 | 0.622 |
| PW-Distill (raw pointwise pseudo-labels) | 0.557 | 0.556 |
| PSDistill (the paper's method) | 0.709 | 0.709 |

- The same untrained model moves from 0.504 (pointwise) to 0.638 (pairwise with Elo), at O(n²) calls.
- Per-category spread is wide: for example ArtiMuse 0.797 on flower-and-bird and 0.587 on figure painting; Gemini-3.1-Pro 0.744 / 0.688 / 0.807.
- **PSDistill.** The model compares 50 pool images exhaustively (1,225 pairs), Elo gives pool ratings, each other image is compared with 10 pool references, and ratings are mapped to 1–5 by a sigmoid. The same model is then trained to reproduce the orderings in one pass, weighting down near-tie pairs. About 31K calls versus 4.5M for exhaustive comparison. Confidence weighting raises mean SRCC from 0.660 to 0.709.
- Against plain human rating means the method reaches 0.621 SRCC, and against rating medians 0.594.

**Known biases and failure modes reported**

- Raw pointwise model scores "are poorly calibrated".
- Majority-vote preference labels "collapse into a narrow score band" (the EvoQuality baseline "collapses to a narrow high-score band").
- For the model's pairwise prompt the two paintings are presented "as the first and second images"; any test of order or position effects: not found in the parts read.

**Limitations stated.** Validated only on Chinese painting; "a 150-image diagnostic rather than a large-scale leaderboard"; the anchors "define an expert-agreed score scale rather than a universal aesthetic scale".

### 9c. VULCA-Bench

- **Citation:** Haorui Yu, Diji Yang, Hang He, Fengrui Zhang, Qiufeng Yi. "VULCA-Bench: A Multicultural Vision-Language Benchmark for Evaluating Cultural Understanding." arXiv:2601.07986.
- **Link:** https://arxiv.org/abs/2601.07986
- **Read:** main paper (sections 1–8 and limitations); lines under about 45 characters were dropped in conversion, so some sentences are incomplete. Appendices A–H not read.

**What it is.** A dataset paper and the companion to 9a. 7,410 matched image–critique pairs across eight traditions (Chinese, Western, Japanese, Korean, Islamic, Indian, Mural, Hermitage), with bilingual expert critiques and 225 culture-specific dimensions organized in five layers: L1 visual perception, L2 technical analysis, L3 cultural symbolism, L4 historical context, L5 philosophical aesthetics (after Panofsky).

**Judge setup.** No model judge here. The pilot uses one automated text metric, Dimension Coverage Rate: the share of a culture's dimensions detected in a model's critique by keyword matching with synonyms. The paper calls it "a coarse diagnostic rather than a thorough evaluation" and points to 9a for judge-based scoring.

**Agreement and validity statistics**

- **Human annotators** (100-sample subset): Cohen's κ = 0.77 for binary dimension presence; ICC(2,1) = 0.85 for dimension count; κ = 0.80 for L1–L2 and 0.72 for L3–L5. Korean figures are annotator–reviewer agreement, not independent double annotation.
- **The keyword metric:** correlates with human-annotated dimension counts at Pearson r = 0.82; expert review estimates 78% precision for keyword hits; agreement with an embedding-similarity check 86% and with an entailment check 82% (81% and 76% for L3–L5); under keyword stuffing it "yields only 31% DCR".
- **Data audit:** cultural-fact accuracy estimated at 98% (Wilson interval [93.0%, 99.8%]) from 100 samples; reviewer correction rate 3.8% at L5 versus 0.5% at L1–L2.
- **Subset stability:** model orderings on the balanced subset correlate with the full corpus at Spearman ρ = 0.94 [0.87, 0.98]; rank standard deviation ≤ 1.5 across 10 seeds.

**Findings.** Five models in the pilot (names partly lost in conversion; they include Gemini-2.5-Pro, Qwen3-VL-235B and GLM-4V-Flash) on 336 balanced samples, temperature 0.7. All show a drop of 25–40 percentage points in coverage from L1–L2 to L3–L5 (the table caption says 31–40). Overall spread 72.4%–58.2%.

**Pairwise versus pointwise.** Not studied.

**Failure modes and biases reported**

- Three recurring error patterns in model critiques: surface-level use of terminology; historical anachronism (for example "17th-c. vanitas to 16th-c. pronkstilleven"); cultural conflation ("Persian vs. Mughal miniatures").
- Naive few-shot prompting decreased performance (one figure given is −41.3%; the model it belongs to was lost in conversion).
- Corpus imbalance: Chinese and Western traditions are 82% of the data.

**Limitations stated.** Sample imbalance; L5 "inherently involves interpretive judgment"; museum digitization bias; structural comparability across cultures "but not formal psychometric calibration"; translation loss for non-Chinese traditions; the coverage metric is not a ranking instrument.

---

## (a) Other work: off-the-shelf multimodal LLMs drawing through tools with visual feedback

Reading note. Every source below was fetched on 2027-01-01 through a fetch tool that returns a model-made extraction of the page, not the raw page. "Read: full text" therefore means the whole page was passed through that extraction; wording in quotation marks is as the extraction returned it and was not checked against the raw page a second time. Anything taken from a search snippet or a third-party article is marked [secondary]. "Not stated" means the fetched page did not say.

Cross-references only (covered elsewhere, not written up here): EASEL "Paint What You See" (arXiv 2608.25417), SketchAgent (2411.17673), Render-in-the-Loop (2604.20730), Painter (2308.08520), PaintCopilot (2605.20941).

### A1. PainterBench (Dalumura Hettige & Oppenlaender, 2026)

- Citation: Shane K.A. Dalumura Hettige, Jonas Oppenlaender. "PainterBench: A Figural Divergent-Thinking Benchmark for Tool-Using Language Models." arXiv:2609.34195, v1 28 Sep 2026. https://arxiv.org/abs/2609.34195 (id verified against title).
- Read: abs page; HTML full text in two passes (chars 0–100,000 and 100,000–end). Appendix D and parts of Table 3 were not returned by the extraction.
- Setup: an incomplete-drawing task. The agent draws on "a 400×400 pixel canvas, annotated with pixel coordinates"; origin top left; angles in degrees, clockwise from three o'clock. All strokes black on white, fixed width 5 px; erasing draws white along the same path. A starting shape is re-stamped after every operation so it cannot be erased.
- Tools (14): draw_dots, draw_lines, draw_polylines, draw_polygons, draw_regular_polygons, draw_rectangles, draw_rounded_rectangles, draw_circles, draw_ellipses, draw_arcs, draw_pieslices, draw_chords, undo_last_action, drawing_finished. Each drawing tool takes a list of operations plus an optional erase flag; the system prompt asks for "exactly one tool call per response". Exact per-tool field schemas: not returned.
- Observation per round: system prompt, user instruction, current canvas, the ten most recent tool calls and results, and "the three most recent canvases, stitched together into one image". Image resolution sent to the model: not stated in the text read. Failed calls are reported next round; malformed operations are skipped and the skipped count returned.
- Steps: the agent decides when to stop (drawing_finished, or no further tool calls). Maximum round cap: not stated; longest trial 261 rounds. Mean tool calls per trial range from 5.4 (GPT-6 Astra) to 72.7 (Claude Opus 5).
- Models: 14 from seven providers (GPT-6 Astra, GPT-5.6 Sol, GPT-5.6 Luna, Claude Fable 5, Claude Opus 5, Claude Sonnet 5, Muse Spark 1.3, Mistral Large 3, Qwen3.5-9B, Llama 4 Maverick, Gemini 3.8 Flash, Gemini 3.7 Flash, Gemini 3.5 Flash Lite, Grok 4.5); 30 stimuli × 5 runs each (2,100 trials). The abstract gives 2,700 drawings collected in total and 300 human reference drawings.
- Evaluation: crowd ratings (CloudResearch), 12 raters per drawing, 1,254 unique workers, creativity and recognizability on 1–5; per-rater z-scores, averaged, min–max scaled to [0,1]. ICC(C,k) = 0.80 for the 12-rater composite; Krippendorff's α among individual raters 0.25 (creativity) and 0.40 (recognizability). Automated scorer "ViDrA-adapted": kernel ridge regression on frozen DINOv2 ViT-L/14 features with the head refit on rated creativity; r = 0.83 leave-one-model-out, 0.84 leave-one-stimulus-out (abstract: r = 0.85 on a held-out split).
- Numbers: agents vs humans, creativity 0.56 vs 0.41 (d = 0.88); recognizability 0.45 vs 0.53 (d = −0.41). Rated creativity per model from 0.81 (GPT-6 Astra) to 0.35 (Gemini 3.5 Flash Lite); Claude Opus 5 0.56, Claude Fable 5 0.52. Tool calls vs creativity: ρ = 0.06 pooled. Undo used in 480 trials (22.9%), erase in 185 (8.8%); five models never used undo. Failed tool calls in 11 trials (0.5%), malformed operations in 87 (4.1%).
- Interface ablation (one anchor model, GPT-5.6 Luna, 150 trials): a single `draw_svg` tool vs the tool-call vocabulary gave 3.3 vs 7.5 rounds, creativity 0.68 vs 0.61, recognizability 0.40 vs 0.33. In the SVG condition 48 of 150 trials had at least one coordinate written as a word (96 elements affected, 57 left undrawn). Exploration rounds "were zero in every trial".
- Failure modes named (Sec. 4.3): absent or unproductive revision (most trials neither erase nor undo; some alternate draw and undo); null responses (eleven trials add fewer than 300 inked pixels, nine add none); overinking (Claude Opus 5 spends many rounds on background texture; its added ink correlates with creativity at r = −0.21); homogenization (GPT-5.6 Luna titles 61.3% of drawings "cosmic"; Mistral Large 3 draws a robot in 50% of trials); fragmentary drawings (Qwen3.5-9B had 606 operations rejected for schema errors).
- Stated limitations: measures originality only (no elaboration, flexibility, fluency or aesthetic appeal); freehand strokes and color untested; sensitivity analyses use one anchor model; agent drawings lie far from the human corpus the scorer was built on.

### A2. Canvas Arena / "AI drawing arena" (Bhatia, TryAI, 2026)

- Citation: Hershal Bhatia. "'Drawing' the Mona Lisa with GPT-5.6, Claude, Gemini, and Grok." TryAI blog, July 21, 2026. https://www.tryai.dev/blog/ai-drawing-arena-colored-pencils-claude-gpt-grok ; harness README https://github.com/hershalb/canvas-arena (MIT). Secondary coverage: IBM Think, 24 July 2026, https://www.ibm.com/think/news/ai-models-drawing-mona-lisa-overrevise [secondary].
- Read: blog post full page; GitHub README page; IBM article full page.
- Setup: four models (GPT-5.6 Sol, Claude Fable 5, Grok 4.5, Gemini 3.6 Flash), reasoning high; 28 drawings (7 per model: Mona Lisa and Starry Night with a target image, plus 5 prompt-only).
- Tools: `plan` (no-op scratchpad); `view_target`; `view_canvas` (renders the page; scoring happens at this call); `set_color`, `set_brush` (tip width), `set_pressure` (0..1 opacity); `draw` (a batch of marks per call: stroke, line, rect/ellipse/polygon outlines, dot; no solid fills); `smudge` (rectangular region); `erase` (rectangular region back to white); `clear_canvas`. Exact parameter schemas: not stated in blog or README.
- Canvas: default 512 px on the longest side (`--canvas-size`). Coordinate origin: not stated.
- Feedback: target image in the first message; the canvas is seen only when the model calls `view_canvas`. README: "the score is not shown to the model" by default (`SHOW_SCORE=true` changes that).
- Limits: step cap (`--max-steps`) or wall-clock cap; values used: not stated.
- Evaluation: SSIM (averaged over 8×8 luma windows) and RMSE on luma, after resizing both images to 256×256, recorded at every `view_canvas`; plus the author's subjective review. Only the two target tasks are scored.
- Numbers (averages over 7 drawings): GPT-5.6 Sol 29 steps, 6.2 min, $7.74, 6.0 self-reviews; Claude Fable 5 54 steps, 12.5 min, $160.58, 15.6 self-reviews, 123 smudge calls; Grok 4.5 99 steps, $9.21, 1,349 tool calls with about 65% `set_*`; Gemini 3.6 Flash 73 steps, $12.87, 22.6 self-reviews. Mona Lisa SSIM final / best: GPT-5.6 Sol 0.325 / 0.352; Claude Fable 5 0.286 / 0.289; Grok 4.5 0.151 / 0.152; Gemini 3.6 Flash 0.337 / 0.449. Starry Night: 0.130 / 0.179; 0.153 / 0.176; 0.039 / 0.039; 0.172 / 0.190.
- Failure modes described: early plateau (Claude Fable 5's Mona Lisa similarity "essentially flat" after about the fifth review); in all eight target runs the final drawing scored below the best mid-run score; Grok rarely produced usable output; several unnamed open-weight models returned a blank canvas. IBM [secondary] quotes the author: "More reviewing did not translate into a better finish."
- Stated limitations: 7 drawings per model; "not objective capability tests"; SSIM/RMSE measure structural/pixel closeness, not artistic quality; cost figures are estimates; overall ranking is the author's judgment.

### A3. Agentic Pelican on a Bicycle (Glaser, 2025)

- Citation: Robert Glaser. "Agentic Pelican on a Bicycle." 11 Nov 2025, updated 15 Nov 2025. https://www.robert-glaser.de/agentic-pelican-on-a-bicycle/ ; link post by Simon Willison, 11 Nov 2025, https://simonwillison.net/2025/Nov/11/agentic-pelican-on-a-bicycle/
- Read: both pages in full.
- Setup: the prompt, as quoted on the page: "Generate an SVG of a pelican riding a bicycle – Convert the .svg to .jpg using chrome devtools, then look at the .jpg using your vision capabilities. – Improve the .svg based on what you see in the .jpg and what's still to improve. – Keep iterating in this loop until you're satisfied with the generated svg. – Keep the .jpg for every iteration along the way." Models had file system access, a command line and the Chrome DevTools MCP server. Client application: not stated. Action unit: a whole SVG file rewrite per iteration; feedback: one rendered JPG per iteration.
- Iterations (model-chosen stop): GPT-5.1 High 3; GPT-5.1 Low 3; Claude Opus 4.1 4; Claude Sonnet 4.5 4; Claude Haiku 4.5 6; GPT-5 Medium 5; GPT-5-Codex Medium 5; Gemini 2.5 Pro 6. Runs per model: not stated.
- Evaluation: the author's qualitative reading; no scores.
- Observations: "Most models didn't fundamentally change their approach." "They tweaked. They adjusted. They added details." "But the basic composition—pelican shape, bicycle shape, spatial relationship—was determined in iteration one". Gemini 2.5 Pro is described as the outlier that changed the arrangement; GPT-5-Codex added layers to an abstract first attempt instead of simplifying. Willison adds that an earlier similar experiment of his own left him "surprised at how little improvement it produced."
- Caveats stated: subjective; minimal prompt; whether the loop helps "depends heavily on the model's ability to self-critique".

### A4. DrawingBench (Kim & Ryu, 2025)

- Citation: Hyunjun Kim, Sooyoung Ryu. "DrawingBench: Evaluating Spatial Reasoning and UI Interaction Capabilities of Large Language Models through Mouse-Based Drawing Tasks." arXiv:2512.01174v1, 1 Dec 2025. https://arxiv.org/html/2512.01174v1 (id verified).
- Read: HTML full text.
- Setup: a browser drawing app; canvas 1000×700 px placed at screen (90,70)–(1090,770); tool panel on the left, color palette on top. Action space, emitted as JSON: `moveTo(x, y)`, `click()`, `mouseDown()`, `mouseUp()`; tools and colors are chosen by moving to palette coordinates and clicking. Tools: pen, eraser, fill, line, rectangle, circle; 8 colors; sizes 2/5/10 px. Whether actions use screen or canvas-relative coordinates is ambiguous in the paper (per the extraction).
- Feedback: the models do NOT see images ("the LLM relies on internal reasoning to plan drawings without seeing images"). Two turns maximum; between them the model receives text feedback from a rule-based evaluator (score, grade, error descriptions, advice, missing criteria).
- Models: Claude-4 Sonnet (thinking off), GPT-4.1, GPT-4.1-mini, Gemini-2.5 Flash (thinking off); 250 prompts, 20 categories, 4 difficulty levels; 1,000 tests.
- Evaluation: 8 rule-based criteria (tools, colors, segments, coverage, position, size, and others; the paper gives two differing lists).
- Numbers: average score 0.925 (turn 1) → 0.954 (turn 2); perfect scores 76.8% → 92.8%; errors 68 → 35; average 15.3 → 16.2 actions; Very Hard tier 0.869 at turn 2.
- Failure modes: tool-state management (tool selection omitted in 18 tasks); coordinate precision; undersized shapes (coverage); long-horizon planning (11 of 15 LOGIC_ERRORs in Very Hard: misaligned grids, miscounted iterations).
- Stated limitations: no human baseline; rule-based scoring cannot assess aesthetics; text-only, no screenshot feedback; simplified UI; four models. The extraction also flagged internal inconsistencies in the paper's tables (e.g., category counts summing to 202, not 250).

### A5. See it. Say it. Sorted. (Zhang, Liu & Li, 2025)

- Citation: Hantao Zhang, Jingyang Liu, Ed Li. "See it. Say it. Sorted: Agentic System for Compositional Diagram Generation." arXiv:2508.15222v2, 16 Nov 2025. https://arxiv.org/html/2508.15222v2 (id verified).
- Read: HTML full text.
- Setup: training-free sketch-to-SVG. Critic VLM (Gemini-2.5-Pro) sees the target sketch and current render and names "1–3 key discrepancies"; several candidate LLM calls (Gemini-2.5-Flash) with strategies (conservative, moderate, aggressive, alternative, focused) each emit a JSON `"shapes"` array; a Judge VLM (Gemini-2.5-Pro) sees the rendered candidates, the current image and the sketch and picks one; if none is better the step reverts and the critic is told which modifications failed. Shape fields: `shape_type` (circle, rectangle, ellipse, triangle), `x`, `y`, `scale_x`, `scale_y`, `fill_color`, `stroke_color`, `stroke_width`, `rotation`; eight named colors plus "none". Coordinate system: not stated. Iterations: one example reached "within 3 optimization steps"; stopping rule not stated.
- Evaluation: qualitative comparison against GPT-5 and Gemini-2.5-Pro image generation on 10 flowchart-derived sketches. No metrics reported.
- Failure modes: the critic "occasionally produces imprecise or inappropriate suggestions that can lead to worse candidates"; without the 1–3 change limit, applying mixed correct/incorrect edits at once can make the image oscillate.
- Stated limitations: proof-of-concept; small qualitative evaluation; judge reliability needs "systematic evaluations"; the critic VLM is "the primary bottleneck".

### A6. Chat2SVG (Wu, Su & Liao, 2024/2025)

- Citation: Ronghuan Wu, Wanchao Su, Jing Liao. "Chat2SVG: Vector Graphics Generation with Large Language Models and Image Diffusion Models." arXiv:2411.16602 (v2 stamped 12 Nov 2025). https://arxiv.org/html/2411.16602 (id verified).
- Read: HTML full text (all but the last 160 characters).
- Setup: claude-3-5-sonnet writes an SVG template on a 512×512 canvas from an expanded prompt, restricted to rectangles, ellipses, lines, polylines, polygons and short paths (up to 5 commands). "Visual rectification": the LLM is given the rendered image plus its SVG code, asked to list visual problems first, and outputs corrected SVG; two rounds "typically sufficient". 15 candidate templates per prompt, best picked with ImageReward. Later stages are not LLM-driven (SDEdit + ControlNet detail enhancement, SAM, SVG-VAE latent and point optimization; about 10 minutes for about 30 shapes on an RTX 4090).
- Evaluation: image FID 33.31, path FID 39.07, text alignment 0.3090 (best of six methods in Table 1, e.g., SVGDreamer 35.48 / 47.95 / 0.2919); user study with 31 participants, 20 prompts (percentages not in the text read).
- Limitations stated: LLM layouts can be imprecise; SAM can miss regions; fixed command count in the SVG VAE limits intricate shapes. The paper says the LLM "struggles with complex geometry", hence the primitive restriction.

### A7. An Embodied Companion for Visual Storytelling (Tresset & Wulfmeier, 2026)

- Citation: Patrick Tresset, Markus Wulfmeier. "An Embodied Companion for Visual Storytelling." arXiv:2603.05511v1. https://arxiv.org/html/2603.05511v1 (id verified; the page's date stamp read 18 Jan 2026, which does not match the 2603 identifier).
- Read: HTML full text.
- Setup: Gemini models via function calling drive a custom 4-DoF planar drawing arm (170 × 130 mm workspace; Logitech C920 camera). Tools: draw-scribbles and draw-hatching (polygon boundary plus density), draw-circles, draw-segments, draw-text, draw-splines and draw-path (keypoints interpolated with cubic splines), draw-scribbly-splines. Simulated drawing area 1200 × 900 pixels; pixel-to-workspace mapping not fully specified. Feedback: per drawing turn, not per stroke; the model normally sees its own simulated drawing, and a rectified camera image only when the user rotates the camera. Iteration count: not reported.
- Evaluation: Consensual Assessment Technique, 7 experts, 1–7 scale: Aesthetic Identity M = 6.0, Originality 5.86, Global Quality 5.71, Conscious Presence/Intent 4.71.
- Failure modes: a requested enclosing circle did not enclose; a labyrinth path could not be drawn; centering off by about 1–2 cm; a repositioning request ignored; the earliest Gemini model produced hard-to-recognize subjects while claiming to draw them.
- Limitations: practice-based, qualitative; small panel already familiar with the first author's work.

### A8. "I gave Claude access to my pen plotter" (harmonique.one, 2026)

- Citation: harmonique.one, 2026-02-13. https://harmonique.one/posts/i-gave-claude-access-to-my-pen-plotter
- Read: page in full.
- Setup: Claude Code in a terminal (model version: not stated). Opening prompt began "You have access to a pen plotter with a black pen on a white sheet of paper." Claude wrote SVG files in millimeter units on an A5 viewBox; the author plotted them, photographed the sheet with a phone and pasted the photo back. Three photos in total across two drawings plus signatures. Plotter model: not stated. Path counts: not stated on the original page (mirrors cite a 153-path figure and a "Claude Fable 5" model name [secondary; mirrors disagree with each other]).
- Evaluation: none; the post records Claude's comments on each photo (e.g., noting that opacity and stroke-width variation "don't exist with a pen").
- Caveats by the author: the human was the interface; the loop was slow; wants a direct plotter and webcam connection.

### A9. "Draw me a swordsman" — Aseprite MCP (Miranda, 2025)

- Citation: Lj V. Miranda. "Draw me a swordsman: Can tool-calling LLMs draw pixel art?" July 20, 2025. https://ljvmiranda921.github.io/notebook/2025/07/20/draw-me-a-swordsman
- Read: page in full.
- Setup: MCP tools into Aseprite: create_canvas, add_layer, add_frame, draw_pixels (filename + list of {x, y, hex color}), draw_line (two points, color, thickness), draw_rectangle (position, dimensions, color, fill), fill_area, draw_circle, export_sprite, preview_image (returns base64). Whether agents called preview_image between steps: not stated. Iterations: not stated. Three runs per model, best reported.
- Evaluation: author-scored 0–3 correctness and creativity on two tasks: Qwen 3 32B 0.25; GPT-4o 0.75; GPT-4.1 1.25; Claude Sonnet 4 2.0; Claude Opus 4 2.5.
- Failure notes: unrecognizable figures; proportions distorting across animation frames; one model blaming the tool ("the `draw_line` tool doesn't work"). Caveat stated: only low-level primitives, so output is blocky; "models can only work within the tools they are given" (paraphrase in extraction).

### A10. tldraw agent starter kit (tldraw docs, 2026)

- Citation: tldraw. "Agent starter kit" https://tldraw.dev/starter-kits/agent and "AI integrations" https://tldraw.dev/docs/ai ; Steve Ruiz, "tldraw MCP App," March 3, 2026, https://tldraw.dev/blog/tldraw-mcp-app
- Read: three pages in full.
- Setup: the model receives "A screenshot of the agent's current view of the canvas" plus structured data in three formats: BlurryShape (in viewport: bounds, id, type, text), FocusedShape (most properties; also the creation format), PeripheralShapeCluster (off-viewport clusters with bounds and count). Actions: create/update/delete shapes, freehand pen strokes, rotate/resize/align/distribute/stack/reorder, think, message, todo list, move viewport, count shapes, schedule further work and reviews, call external APIs. Coordinates: "every position sent to the model is offset by the starting position of the current chat"; "It's a good idea to round numbers before sending them to the model." Limit: "A turn has at most 20 follow-up requests". Providers: Anthropic, OpenAI, Google.
- Evaluation: none. Stated risks: the model can hallucinate or act on a stale canvas, handled by `sanitizeAction()`.

### A11. Shorter entries

- **Paint MCP** (joeyballentine), README https://github.com/joeyballentine/paint-mcp — Read: README page. 800×600 pygame canvas; tools include set_color (RGB 0–255), set_brush_size (1–50 px), set_brush_shape (round, flat, filbert, fan, palette_knife), draw_path, batch_strokes, blend_path, undo, get_canvas_pixels, preview_canvas (writes a PNG and returns its path). Oil mode: brush picks up canvas color, paint depletes along a stroke, shapes and fill are blocked. No evaluation; no models named.
- **SVGenius** (Chen et al., arXiv:2506.03139, 3 Jun 2025) https://arxiv.org/html/2506.03139v1 — Read: first 100,000 of about 121,000 characters. 22 models, zero-shot, no render-feedback loop. Text-to-SVG Easy: Claude-3.7-Sonnet HPS 21.35, rCLIP 92.90, PSS 16.69; its PSS falls to 10.19 on Hard. Style transfer scored 1–5 by GPT-4o-mini.
- **Visual Sketchpad** (Hu et al., arXiv:2406.09403, NeurIPS 2024) — Read: abstract only. Sketching (lines, boxes, marks, specialist vision tools) as a reasoning aid; reported average gains of 12.7% on math tasks and 8.6% on vision tasks; GPT-4o + Sketchpad 80.3% on V*Bench.
- **Whiteboard-of-Thought** (Menon, Zemel & Vondrick, arXiv:2406.14562, 20 Jun 2024) — Read: abstract only. The model writes Matplotlib/Turtle code, the image is fed back; up to 92% accuracy where GPT-4o chain-of-thought is at 0% in one setting.
- **CUA-Suite** (Jian et al., arXiv:2603.24440v1, 25 Mar 2026) https://arxiv.org/html/2603.24440v1 — Read: first 100,000 of about 241,000 characters. Not a drawing benchmark; Krita, GIMP and Inkscape are among 87 apps. Per-application @50px accuracy ranges 3.6%–73.3% and "creative and canvas-based tools are hardest" (extraction's paraphrase); Krita failure example: cross-panel confusion.
- **MineBench** (Ammaar-Alam), README https://github.com/Ammaar-Alam/minebench — Read: README page. Voxel builds from prompts as JSON coordinates or via `voxel.exec` (primitives block, box, line); whether models see renders: not stated; blind human pairwise votes ranked with a Bradley-Terry model; README says it is "not technically a 'benchmark'".
- **Trained (not off-the-shelf), for contrast**: "Teaching an Agent to Sketch One Part at a Time" (Du et al., arXiv:2603.19500v2) fine-tunes Qwen3-VL with SFT then GRPO; one semantic part per turn as cubic Bézier `M`/`C` paths; sees the rendered canvas each turn; reward is DreamSim to ground truth plus a path-count term. "Training AI to Paint with Code" (Narreddi & Franz, March 2026, https://surya.website/rling-qwen-to-paint-with-code) trains a model with GRPO to write p5.brush sketches; final reward 0.60 pairwise judge + 0.30 HPSv3 + two 0.05 gates; the first nine-signal rubric "plateaued around 0.65 reward" with every rollout a similar flower; absolute 0–10 judge scores compressed, which pairwise judging addressed. IntroSVG (arXiv:2603.09312) — search snippet only [secondary].
- **DeepSeek in JS Paint** — Stork editorial team, Oct 4, 2026, https://www.stork.ai/blog/deepseek-tried-to-paintand-hit-a-wall [secondary: summary of a video, no link to the original]. No numbers.


---

**How these notes were made.** Every source below was fetched in this session (arXiv `abs` page to confirm id/title/first author/venue field, plus the arXiv HTML full text). The HTML was read through a fetch tool that returns an extraction of the first ~100,000 characters of each page, so "full text" means main body read via that extraction; where the page was longer, the unread tail (usually appendices) is noted. Numbers are as extracted; they were not re-checked by eye against the original tables. Venue = the arXiv "Comments" field when it names one, otherwise "not stated". Items marked [secondary] come from a search-result snippet, not the paper.

---

## (b) How well VLMs perceive fine spatial detail, color and value

### B1. Vision language models are blind (BlindTest)
- **Citation:** Rahmanzadehgervi, Bolton, Taesiri, Nguyen. "Vision language models are blind: Failing to translate detailed visual features into words." arXiv:2407.06581 (v1 9 Jul 2024; v6 read). Venue: not stated on abs page. https://arxiv.org/abs/2407.06581
- **Read:** partial — first ~100k of 214k characters (tasks, main results, sections up to ~5–6); related work, discussion, most appendices not read.
- **Setup:** GPT-4o, Gemini-1.5 Pro, Claude-3 Sonnet, Claude-3.5 Sonnet; 8 open-source models (0.5B–72B); "thinking" models in a later section. Seven synthetic tasks on simple 2D geometry: line intersections (1,800 images, canvas 384/768/1152 px, line width 0.005×C or 0.010×C), two circles touching/overlapping, circled letter, counting overlapping circles/pentagons, nested squares, grid rows/columns, single-colored paths.
- **Numbers (accuracy %, GPT-4o / Gemini-1.5 / Sonnet-3 / Sonnet-3.5; random):** line intersections 41.61 / 66.94 / 43.41 / 75.36 (33.33); two circles 75.91 / 93.62 / 86.46 / 90.82 (50); circled letter 74.23 / 83.29 / 72.06 / 87.88 (5.77); overlapping circles 41.25 / 20.25 / 29.79 / 66.46 (20); overlapping pentagons 20.21 / 24.17 / 1.87 / 77.71 (20); nested squares 55.83 / 87.08 / 65.00 / 92.08 (25); grid rows/columns 39.58 / 39.39 / 36.17 / 74.26 (4.55); paths 53.19 / 53.13 / 31.11 / 58.19 (33.33). Model means 50.23 / 58.48 / 45.73 / 77.84; four-model average 58.07.
- **Other findings:** accuracy similar across the three image sizes on line and circle tasks; models do worse as lines/circles get closer (tangency, small gaps). Two-circle accuracy varied by color by ±5.79 points (Sonnet-3.5) and ±10.81 (GPT-4o). Gemini-1.5 answered "5" in 99.74% of its wrong circle counts (authors: bias toward the 5-ring logo). Grid counts often off by one or two. Thinking variants did not help: Gemini 2.0 Flash-Thinking 71.59 vs Flash 72.75; QVQ 42.48 vs Qwen2-VL 54.13. Linear probes on vision encoders of the smallest open models reach ≥99.47% on two-circle and line tasks; authors conclude the difficulty lies in decoding visual information into language.
- **Limitations stated:** no prompt engineering in main experiments; "late fusion" explanation offered as a hypothesis.

### B2. BLINK
- **Citation:** Fu, Hu, Li, Feng, Wang, Lin, Roth, Smith, Ma, Krishna. "BLINK: Multimodal Large Language Models Can See but Not Perceive." ECCV 2024. arXiv:2404.12390. https://arxiv.org/abs/2404.12390
- **Read:** full text (HTML v4).
- **Setup:** 14 perception tasks recast as multiple choice; 3,807 questions, 7,358 images; visual prompts (circles, boxes) mark points/regions.
- **Numbers (test accuracy %):** human 95.70; GPT-4o 59.03; GPT-4V 51.26; Gemini Pro 45.72; Claude 3 Opus 44.11; LLaVA-v1.6-34B 45.05; random 38.09. Per task (human / GPT-4V / Gemini Pro / random): relative depth 99.19 / 58.87 / 50.00 / 50; visual correspondence 99.42 / 37.21 / 37.21 / 25; relative reflectance 95.14 / 38.81 / 46.27 / 33.33; spatial relation 98.25 / 72.03 / 67.13 / 50; counting 93.75 / 60.83 / 65.00 / 25; object localization 98.00 / 50.40 / 46.40 / 50; jigsaw 99.00 / 62.67 / 54.00 / 50; visual similarity 96.70 / 83.09 / 55.88 / 50. Specialists (dev set): DepthAnything 97.58 vs GPT-4V 59.68; DIFT 96.51 vs 33.72; LoFTR 90.22 vs 55.64.
- **Visual prompts:** red circles beat gray on all tested tasks; best circle size task-dependent, 10 px best on average (5/10/15 px tested at 1024 px image height).
- **Limitations stated:** reuses existing datasets; does not cover all perception abilities; API model results may change.

### B3. ColorBench
- **Citation:** Liang, Li, Fan, Li, Nguyen, Cobbina, Bhardwaj, Chen, Liu, Zhou. "ColorBench: Can VLMs See and Understand the Colorful World? A Comprehensive Benchmark for Color Perception, Reasoning, and Robustness." NeurIPS 2025. arXiv:2504.10514. https://arxiv.org/abs/2504.10514
- **Read:** first ~100k of 116k characters (main body and most appendices).
- **Setup:** 3 categories (perception, reasoning, robustness), 11 tasks, 1,448 instances, 5,814 image-text questions; 32 VLMs (0.5B–78B) plus GPT-4o, Gemini-2-flash, o3 (appendix); three human participants.
- **Numbers (best VLM in main table / human, %):** color recognition 82.9 / 92.0; color extraction 63.5 / not stated; color proportion 58.0 / 59.6; color comparison 71.3 / 79.8; color counting 43.1 / 62.0; object counting 50.5 / 81.3; color illusion 50.5 / 63.0; color mimicry 77.1 / 83.8; color blindness (Ishihara-style) 66.8 / 94.0. Best overall perception+reasoning 59.6 (Gemini-2-flash with CoT); o3 66.4. Robustness to recoloring: best 86.2 (InternVL2.5-78B); GPT-4o 46.2; Gemini-2-flash 70.7.
- **Findings:** Spearman 0.7619 between model size and overall score; correlation stronger with language-model size than vision-encoder size. CoT improved overall by +4.35 points averaged over GPT-4o and Gemini-2-flash, and hurt color illusion. Grayscale conversion lowered accuracy on most tasks but often raised it on illusion and mimicry.
- **Limitations stated:** manually collected, limited scale and style diversity.

### B4. Color illusions in photorealistic scenes (RCID)
- **Citation:** Mao, Tang, Suhr. "Evaluating Model Perception of Color Illusions in Photorealistic Scenes." arXiv:2412.06184 (Dec 2024). Venue: not stated. https://arxiv.org/abs/2412.06184
- **Read:** full text (HTML v1).
- **Setup:** 19,000 images (8,000 contrast, 9,000 stripe, 2,000 filter illusions; half are non-illusion controls); 241 human participants, 5 per image. Open models fine-tuned (LLaVA-1.5 baseline etc.); GPT-4o/Gemini in appendix.
- **Numbers:** LLaVA-1.5 (7B) base, pixel-based prompt — share of pixel-consistent ("no illusion") answers, with human-like answers in parentheses: contrast 35.4 (41.2), filter 20.0 (67.8), stripe 30.3 (35.2). Non-illusion control accuracy after fine-tuning >75%. Asking "based on pixel values" vs "based on human perception" did not significantly change answers. No-illusion few-shot examples raised pixel-consistent answers by about 25% on contrast/stripe.
- **Findings stated:** "all studied VLMs exhibit perceptual biases similar [to] human vision"; some answers match neither pixels nor human perception; larger models gave more human-like and fewer pixel-consistent answers; pure vision models were also deceived by contrast illusions. Authors note closed models' color comparison ability is weak.
- **Limitations:** no dedicated section.

### B5. What's "up" with vision-language models?
- **Citation:** Kamath, Hessel, Chang. "What's 'up' with vision-language models? Investigating their struggle with spatial reasoning." EMNLP 2023. arXiv:2310.19785. https://arxiv.org/abs/2310.19785
- **Read:** full text.
- **Setup:** 18 contrastive/generative VL models (CLIP, BLIP, XVLM, CoCa era); What'sUp (820 images in 205 sets of four differing only by preposition), COCO-spatial (2,687), GQA-spatial (1,451).
- **Numbers:** human 98.8 average; chance 41.7 average; best model (XVLM-COCO) 60.4; BLIP-VQA 56.0; CLIP ViT-B/32 41.8. Spatial prepositions occur in about 0.2% of LAION-2B captions. Fine-tuning and reweighting fixes gave small or no gains.
- **Limitations stated:** small scale; pre-LLM-era model set.

### B6. VSI-Bench ("Thinking in Space")
- **Citation:** Yang, Yang, Gupta, Han, Fei-Fei, Xie. "Thinking in Space: How Multimodal Large Language Models See, Remember, and Recall Spaces." arXiv:2412.14171. Venue: not stated on abs page. https://arxiv.org/abs/2412.14171
- **Read:** first ~100k of 112k characters.
- **Setup:** >5,000 QA pairs over 288 indoor videos; 8 tasks (counts, absolute/relative distance, sizes, direction, route, order).
- **Numbers:** human 79.2 average; Gemini-1.5 Pro 45.4 (best); 7 of 12 open models below the chance baseline. About 71% of 163 sampled errors attributed to spatial reasoning. Zero-shot CoT and Tree-of-Thoughts lowered average performance by about 4%; self-consistency −1.1%. Having the model draw a "cognitive map" first raised relative-distance accuracy 46.0 → 56.0 (ground-truth map: 66.0). In model-drawn maps, local distance accuracy was 64% for the nearest pairs, falling to 0.00 for the farthest bin.
- **Limitations stated:** inherited annotation errors; untimed human baseline.

### B7. MLLMs Know Where to Look (ViCrop)
- **Citation:** Zhang, Khayatkhoei, Chhikara, Ilievski. "MLLMs Know Where to Look: Training-free Perception of Small Visual Details with Multimodal LLMs." ICLR 2025. arXiv:2502.17422. https://arxiv.org/abs/2502.17422
- **Read:** full text.
- **Setup:** BLIP-2, InstructBLIP, LLaVA-1.5, Qwen-VL, GPT-4o on TextVQA split by relative size S of the answer region (small S<0.005, medium, large S≥0.05); automatic crops from the model's own attention/gradients.
- **Numbers (TextVQA accuracy, small / medium / large; no crop → human crop):** GPT-4o 65.76 / 72.81 / 69.17 → 75.63 / 81.32 / 71.72; LLaVA-1.5 39.38 / 47.74 / 50.65 → 69.95 / 65.36 / 56.96; BLIP-2 12.13 / 19.57 / 36.32 → 55.76 / 52.02 / 45.73. Automatic cropping (LLaVA-1.5): TextVQA 47.80 → 55.17 (rel-att), V* 42.41 → 62.30, DocVQA 15.97 → 19.63; near-flat on GQA/VQAv2. Attention maps show models "tend to know where to look, even when they answer incorrectly."
- **Limitations stated:** little help for relation and counting questions (single-region focus); inference overhead (0.17 s → 0.89–2.36 s per answer token).

### B8. V* guided visual search (SEAL)
- **Citation:** Wu, Xie. "V*: Guided Visual Search as a Core Mechanism in Multimodal LLMs." arXiv:2312.14135 (Dec 2023). Venue: not stated. https://arxiv.org/abs/2312.14135
- **Read:** full text.
- **Setup/numbers:** V*Bench, 191 images averaging 2246×1582; attribute / spatial / overall accuracy: human 98.26 / 100 / 98.95; GPT-4V 51.30 / 60.52 / 54.97; LLaVA-1.5 43.47 / 56.57 / 48.68; SEAL (recursive quadrant search with working memory) 74.78 / 76.31 / 75.39; random 35.99 overall.
- **Limitations stated:** tuned to natural images and common objects; single-target search.

### B9. Set-of-Mark prompting
- **Citation:** Yang, Zhang, Li, Zou, Li, Gao. "Set-of-Mark Prompting Unleashes Extraordinary Visual Grounding in GPT-4V." arXiv:2310.11441 (Oct 2023). Venue: not stated. https://arxiv.org/abs/2310.11441
- **Read:** full text.
- **Setup:** segmentation model partitions the image; numeric/alphanumeric marks, masks or boxes are overlaid; GPT-4V answers by mark id.
- **Numbers:** RefCOCOg referring comprehension: GPT-4V predicting coordinates 25.7 vs with SoM 86.4; RefCOCOg segmentation mIoU 75.6 (90.1 with ground-truth masks); Flickr30K grounding R@1 89.2 (number+mask only: 84.4).
- **Limitations stated:** evaluated on small subsets (about 100 images per dataset) via the chat interface; marks sometimes attributed to the wrong object; open LMMs (LLaVA-1.5, MiniGPT-v2) could hardly read marks.

### B10. ScreenSpot-Pro
- **Citation:** Li, Meng, Lin, Luo, Tian, Ma, Huang, Chua. "ScreenSpot-Pro: GUI Grounding for Professional High-Resolution Computer Use." arXiv:2504.07981 (Apr 2025). Venue: not stated. https://arxiv.org/abs/2504.07981
- **Read:** full text.
- **Setup:** 1,581 instructions on high-resolution professional-app screenshots; targets average 0.07% of screen area (2.01% in ScreenSpot).
- **Numbers:** best grounding model OS-Atlas-7B 18.9% (text targets 28.1%, icons 4.0%); GPT-4o 0.8%. Search-area reduction with the same model: iterative zoom 31.0%, ReGround 40.2%, ScreenSeekeR 48.1%. Crop-size ablation (ReGround): 512 px 25.1%, 768 px 34.2%, 1024 px 40.2%, 1280 px 40.1%.
- **Limitations stated:** grounding only.

### B11. Auxiliary reasoning scaffolds for grounding (grids, axes, coordinates)
- **Citation:** Li, Shao, Yang, Lu, Zhong, Wang, Duan. "How Auxiliary Reasoning Unleashes GUI Grounding in VLMs." arXiv:2509.11548 (Sep 2025; v1 read). Venue: not stated. https://arxiv.org/abs/2509.11548
- **Read:** full text (v1).
- **Setup:** Gemini-2.5-Flash, GPT-4o, Claude-3.5-Sonnet, Qwen2-VL-7B, Gemma-3 on ScreenSpot, ScreenSpot-v2, ScreenSpot-Pro, UI-I2E. Overlays compared: plain 9×9 grid; dot matrix with row/column indices; anchor dots labeled with real x,y coordinates ("Coordinate Scaffold"); rulers on four edges plus grid ("Axis-Grid"); 8×8 grid of uniquely numbered cells with one zoom-and-regrid step, model names cells at the target's extremities ("Mark-Grid").
- **Numbers (ScreenSpot-v2 click accuracy %, Gemini / GPT-4o / Claude):** direct coordinates 5.66 / 20.83 / 22.80; plain grid 5.11 / 20.99 / 23.82; indexed dot matrix 8.02 / 13.84 / 24.06; coordinate-labeled anchors 35.30 / 24.61 / 34.51; axis-grid 56.37 / 47.56 / 50.24; mark-grid 72.09 / 62.97 / 67.77. ScreenSpot-Pro with mark-grid: 23.47 / 12.52 / 17.33 (direct 2.02 / 1.27 / 1.20). Qwen2-VL-7B (grounding-trained) got worse with scaffolds (47.56 direct → 28.38 mark-grid). Attention-based "pointing game" beat explicit coordinate output for open models (Gemma-3-12B: 46.23 vs 7.94).
- **Limitations stated:** effect varies by model; ablations on one model and one benchmark.

### B12. Grid-Augmented Vision
- **Citation:** Chae, Wang, Zhang, Yu, Qin. "Grid-Augmented Vision: A Simple yet Effective Approach for Enhanced Spatial Understanding in Multi-Modal Agents." arXiv:2411.18270 (Nov 2024). Venue: not stated. https://arxiv.org/abs/2411.18270
- **Read:** full text.
- **Numbers:** 500 COCO val images; 9×9 black grid at alpha 0.3: IoU 0.27 → 0.56, GIoU 0.18 → 0.53. Grid density: 3×3 0.43, 5×5 0.51, 7×7 0.54, 9×9 0.56, 20×20 0.45, 30×30 0.37 (IoU).
- **Not stated:** which model was evaluated; variance. (B11 re-tested this overlay and found it near-equal to no overlay on GUI grounding.)

### B13. SketchVLM (VLM draws strokes over an image)
- **Citation:** Collins, Bolton, Nguyen, Taesiri, Bui, Nguyen. "SketchVLM: Vision language models can annotate images to explain thoughts and guide users." EMNLP 2026 (Main). arXiv:2604.22875. https://arxiv.org/abs/2604.22875
- **Read:** partial — first ~100k of 204k characters.
- **Setup:** Gemini-3-Pro-Preview and GPT-5 emit XML stroke tags (lines, arrows, rectangles, text, Bézier curves) rendered as an SVG layer over the unmodified input; optional coordinate rulers on left/bottom edges; 7 tasks (connect-the-dots, counting, shapes around objects, part labeling, maze, physics).
- **Numbers:** connect-the-dots median RMSE — Gemini 4.6 without grid vs 33.2 with grid; GPT-5 110.5 without vs 40.1 with (authors: grid is a model-dependent hyperparameter). Correct point order 99.0% (Gemini), 74.0% (GPT-5). GPT-5 numeric-marker location accuracy 51.0 vs counting accuracy 75.4. Single-turn output matched or beat one-stroke-per-turn with about 5.92× fewer turns; removing text history of prior strokes degraded quality. Annotation quality: VLM-judged 3.70 (Gemini) / 2.26 (GPT-5); human-rated 4.14 / 3.70; image-editing baseline (Nano Banana Pro) 2.60 / 3.08 and "sometimes alters the entire image".
- **Limitations stated:** small VLMs unsupported; mixed open-weight results; users may over-trust incorrect sketches.

### B14. VLM-SubtleBench (comparing two nearly identical images)
- **Citation:** Kim, Lee, Park. "VLM-SubtleBench: How Far Are VLMs from Human-Level Subtle Comparative Reasoning?" ICLR 2026. arXiv:2603.07888. https://arxiv.org/abs/2603.07888
- **Read:** first ~100k of 123k characters.
- **Setup:** 13K image-pair/question triplets; 10 difference types; 6 domains; models up to GPT-5-thinking, o3, Gemini-2.5-pro, Claude-sonnet-4.
- **Numbers (human / GPT-5-thinking / random, %):** average 95.5 / 77.8 / 43.3; attribute 92.0 / 83.6; spatial 95.0 / 59.9; temporal 93.0 / 60.2; viewpoint 98.0 / 68.5; quantity 97.0 / 79.9; quality 99.0 / 84.8. Prompting variants on GPT-5-main (baseline 71.3): CoT 73.1; grid overlay 70.6; concatenating the two images into one 68.2; overlap 70.2; pixel-subtraction image 71.2; highlight boxes 71.5. Controlled synthetic test (GPT-4o): color shifts of about 25% give >70% accuracy; about 5% is near random.
- **Limitations:** no dedicated section in the portion read.

### B15. DiffSpot (spot-the-difference on rendered web pages)
- **Citation:** Zhang, Liu, Liu, Zhou. "DiffSpot: Can VLMs Spot Fine-Grained Visual Differences in Web Interfaces?" arXiv:2605.29615 (May 2026). Venue: not stated. https://arxiv.org/abs/2605.29615
- **Read:** first ~100k of 111k characters.
- **Setup:** 4,400 pairs (3,900 with a single CSS-property mutation, 500 identical); 13 operators in typography, color, layout, shape families; 3 difficulty tiers; 13 VLMs zero-shot (Gemini 3.1 Pro, Claude Opus 4.7, GPT-5.4, open models).
- **Numbers:** best model (Gemini 3.1 Pro) finds 40.7% of true changes; recall 60.5% (easy) → 22.7% (hard); hard-tier recall <23% for every model. False "difference" claims on identical pairs: 1.6% (Gemini 3.1 Pro), 0.4% (Claude Opus 4.7, GPT-5.4), 24.2% (GLM-4.6V-Flash). Best per operator: justify 87.0%, text 70.3%, opacity 58.3%, gradient 26.7%; medians: rounded corners 13.3%, line-height 4.0%. Pixel-change magnitude vs recall r = −0.08.
- **Not stated:** human baseline; precision/F1. **Limitations stated:** web UIs only.

---

## (c) Self-critique vs separate critic; LLM-as-judge reliability for images

### C1. Self-Refine
- **Citation:** Madaan, Tandon, Gupta, Hallinan, Gao, Wiegreffe, Alon, Dziri, Prabhumoye, Yang, Gupta, Majumder, Hermann, Welleck, Yazdanbakhsh, Clark. "Self-Refine: Iterative Refinement with Self-Feedback." arXiv:2303.17651 (2023). Venue: not stated on abs page. https://arxiv.org/abs/2303.17651
- **Read:** first ~100k of 174k characters (main body; most appendices not read). Text tasks only.
- **Setup:** the same LLM (GPT-3.5, ChatGPT, GPT-4) generates, critiques and refines, up to 4 iterations, 7 tasks.
- **Numbers:** abstract: "∼20% absolute on average". GPT-4 examples: dialogue response 25.4 → 74.6; code readability 27.4 → 56.2; math reasoning 92.9 → 93.1. On math, ChatGPT's feedback was "everything looks good" for 94% of instances. Feedback ablation: specific / generic / none = 43.2 / 31.2 / 0 (sentiment reversal), 27.5 / 26.0 / 24.8 (code optimization). Per-iteration (constrained generation) 29.0 → 40.3 → 46.7 → 49.7. In analyzed failures: 33% feedback mislocated the error, 61% suggested an inappropriate fix, 6% refiner misapplied good feedback. Mixed setting (Vicuna-13B draft, ChatGPT feedback/refine): math 24.18% → 40.5%.
- **Limitations stated:** needs strong base models; closed models; English only.

### C2. LLMs cannot self-correct reasoning yet
- **Citation:** Huang, Chen, Mishra, Zheng, Yu, Song, Zhou. "Large Language Models Cannot Self-Correct Reasoning Yet." ICLR 2024. arXiv:2310.01798. https://arxiv.org/abs/2310.01798
- **Read:** full text. Text tasks only.
- **Numbers:** intrinsic self-correction (no external signal), standard → round 1 → round 2: GPT-3.5 on CommonSenseQA 75.8 → 38.1 → 41.8; GPT-4 on GSM8K 95.5 → 91.5 → 89.0; Llama-2 on GSM8K 62.0 → 43.5 → 36.5. With oracle labels deciding when to stop: GPT-3.5 GSM8K 75.9 → 84.3; GPT-4 HotpotQA 49.0 → 59.0. Multi-agent debate vs self-consistency at equal response counts (GSM8K): 83.2 vs 85.3 (6 responses), 83.0 vs 88.2 (9). Re-running a prior self-refine task with a stronger initial prompt: 81.8 before vs 75.1 after self-correction.
- **Authors' statements:** earlier reported gains often came from oracle labels or from feedback prompts carrying constraints missing from the initial prompt; external feedback (tests, tools, trained verifiers) is beneficial when available. **Limitations stated:** scope is reasoning; self-correction may work better where models can judge outputs more reliably (e.g., style).

### C3. LLM evaluators recognize and favor their own generations
- **Citation:** Panickssery, Bowman, Feng. "LLM Evaluators Recognize and Favor Their Own Generations." arXiv:2404.13076 (Apr 2024). Venue: not stated on abs page. https://arxiv.org/abs/2404.13076
- **Read:** full text. Text summarization only.
- **Numbers:** GPT-4 out-of-the-box pairwise self-recognition 73.5%; GPT-3.5 and Llama 2 exceed 90% after fine-tuning on 500 examples; Kendall's τ between self-recognition and self-preference (GPT-3.5, XSUM) 0.41 → 0.74 with fine-tuning. Pairwise preference reversed when option order was swapped in 25% (GPT-4), 58% (GPT-3.5), 89% (Llama 2) of cases. Labeling the source: GPT-4 self-preference 0.73 with correct labels vs 0.32 with swapped labels.
- **Limitations stated:** causal link supported but not validated; one task; not controlled for ground-truth quality.

### C4. Idea2Img
- **Citation:** Yang, Wang, Li, Lin, Lin, Liu, Wang. "Idea2Img: Iterative Self-Refinement with GPT-4V(ision) for Automatic Image Design and Generation." ECCV 2024. arXiv:2310.08541. https://arxiv.org/abs/2310.08541
- **Read:** full text.
- **Setup:** GPT-4V writes prompts, selects among draft images, writes feedback, revises; a separate T2I model renders; memory of prior drafts/prompts/feedback; T=3 iterations; 104 ideas.
- **Numbers (user preference %, manual prompt / first-round / iterative):** SDXL 13.5 / 29.8 / 56.7; DeepFloyd IF 14.4 / 34.6 / 51.0; SD v2.1 13.5 / 40.4 / 46.2; SD v1.5 8.6 / 43.3 / 48.1. Per-iteration scores: not stated.
- **Failure modes stated:** draft selection is hard for LMMs; a weaker LMM (LLaVA-1.5-13B) added noise to iterations.

### C5. Self-correcting LLM-controlled Diffusion (SLD)
- **Citation:** Wu, Lian, Gonzalez, Li, Darrell. "Self-correcting LLM-controlled Diffusion Models." arXiv:2311.16090 (Nov 2023). Venue: not stated on abs page. https://arxiv.org/abs/2311.16090
- **Read:** full text.
- **Setup:** the "critic" is an open-vocabulary detector (OWL-ViT v2) whose boxes are passed as text to GPT-4, which proposes corrected boxes; latent add/delete/move/attribute operations. The LLM does not see the image; a GPT-4V variant in the appendix was found less accurate.
- **Numbers (LMD benchmark average):** DALL-E 3 52.0% → 78.5% after one round (negation 25 → 90, numeracy 38 → 61, attribute 74 → 80, spatial 71 → 83); Stable Diffusion 28.5 → 54.5 (1 round) → 60.0 (2 rounds). With the older detector (OWL-ViT v1): 63.5% instead of 78.5%.
- **Limitations stated:** bounded by detector and controller accuracy; may not converge; segmentation errors.

### C6. See it. Say it. Sorted. (critic + candidates + judge for SVG diagrams)
- **Citation:** Zhang, Liu, Li. "See it. Say it. Sorted: Agentic System for Compositional Diagram Generation." arXiv:2508.15222 (Aug 2025; v2 read, page header names a workshop "Space in Vision, Language, Embodied AI"). https://arxiv.org/abs/2508.15222
- **Read:** full text (v2).
- **Setup:** critic VLM (Gemini-2.5-Pro) compares target sketch and current render and names 1–3 discrepancies as qualitative, relational edits (numeric estimates deliberately avoided); several LLM calls (Gemini-2.5-Flash) propose SVG updates under conservative/moderate/aggressive/alternative/focused strategies; judge VLM picks the best or reverts the step and reports the failed modifications back to the critic.
- **Numbers:** 10 sketches; comparison to GPT-5 and Gemini-2.5-Pro is qualitative only; ablations not stated.
- **Limitations stated:** the critic is "the primary bottleneck" (imprecise or inappropriate suggestions); judge reliability needs systematic evaluation.

### C7. IntroSVG (one model as generator and critic)
- **Citation:** Wang, Yang, Zhao, Zhang, Li, Liu, Gao. "IntroSVG: Learning from Rendering Feedback for Text-to-SVG Generation via an Introspective Generator–Critic Framework." arXiv:2603.09312 (Mar 2026). Venue: not stated on abs page ([secondary]: a search result lists a CVPR 2026 poster). https://arxiv.org/abs/2603.09312
- **Read:** first ~100k of 114k characters.
- **Setup:** Qwen2.5-VL-7B fine-tuned to generate SVG, critique its render (score + critique + suggestions) and revise; critique training labels and preference scores come from GPT-4o as teacher; up to 3 loop iterations, stop at score ≥9.5.
- **Numbers:** FID by iteration 29.76 → 28.69 → 27.65 → 26.18. Same loop as zero-shot prompting: GPT-4o FID 37.80 → 36.34; Grok-4 41.39 → 32.85; GPT-5 35.87 → 32.68 with CLIP score falling from iteration 2 (0.2858) to 3 (0.2779).
- **Not stated:** with/without-critic ablation; critic accuracy versus humans; limitations section.

### C8. MLLM-as-a-Judge
- **Citation:** Chen, Chen, Zhang, Wang, Liu, Zhou, Zhang, Wan, Zhou, Sun. "MLLM-as-a-Judge: Assessing Multimodal LLM-as-a-Judge with Vision-Language Benchmark." ICML 2024 (Oral). arXiv:2402.04788. https://arxiv.org/abs/2402.04788
- **Read:** first ~100k of 126k characters. Judges rate text responses about images (not generated images).
- **Setup:** 4,414 image-instruction pairs, about 17,000 responses; 11 MLLM judges; three schemes: 1–5 scoring, pair comparison (with/without tie), batch ranking.
- **Numbers (agreement with humans):** scoring Pearson — GPT-4V 0.490, Gemini 0.304, LLaVA-1.6-34b 0.184; pair accuracy without tie — GPT-4V 0.773, Gemini 0.615 (with tie 0.636 / 0.509); batch ranking edit distance (lower better) — GPT-4V 0.361, Gemini 0.432. Majority-consistency over 6 repeats: GPT-4V 0.611 (score), 0.675 (pair), 0.418 (batch); Gemini 0.054 / 0.547 / 0.338. Multi-step CoT lowered agreement (GPT-4V scoring 0.557 → 0.299). Lengthening answers without changing content raised scores by about 0.6 (GPT-4V) and 0.75 (Gemini) points. Gemini, LLaVA, CogVLM mostly gave scores around 4 ("High-Score" bias); LLaVA output the order "ABCD" in 88.2% of batch rankings; GPT-4V showed slight self-preference.
- **Limitations stated:** human-annotation bias; the page reports dataset counts inconsistently (14 vs 10).

### C9. VIEScore
- **Citation:** Ku, Jiang, Wei, Yue, Chen. "VIEScore: Towards Explainable Metrics for Conditional Image Synthesis Evaluation." ACL 2024. arXiv:2312.14867. https://arxiv.org/abs/2312.14867
- **Read:** full text (first ~100k of 105k characters).
- **Setup:** MLLM gives rationale plus 0–10 sub-scores for semantic consistency (SC) and perceptual quality (PQ); overall = sqrt(min SC × min PQ); 7 tasks, ImagenHub human ratings (3 raters per image).
- **Numbers (Spearman with humans, all tasks, SC / PQ / overall):** human–human 0.4700 / 0.4124 / 0.4558; GPT-4o 0.4459 / 0.3399 / 0.4041; GPT-4V 0.3655 / 0.3092 / 0.3266; Gemini-Pro 0.3322 / 0.2675 / 0.3048; LLaVA 0.1046 / 0.0319 / 0.0925. Text-to-image overall: GPT-4V 0.4614 vs human 0.4652; CLIP-Score −0.0881. Text-guided editing overall: GPT-4o 0.3821, GPT-4V 0.2456.
- **Failure modes stated:** editing correlations lower — MLLMs often miss small edits and may treat edited and original images as identical; one-shot example images generally reduced correlation; removing the input image from the PQ prompt raised GPT-4V PQ on editing 0.2256 → 0.4274; several open MLLMs failed the format (BLIP-2 gave constant zeros).

### C10. GPT-4V as a generalist evaluator
- **Citation:** Zhang, Lu, Wang, Yan, Yan, Qin, Wang, Yan, Wang, Petzold. "GPT-4V(ision) as a Generalist Evaluator for Vision-Language Tasks." arXiv:2311.01361 (Nov 2023, "Work in Progress"). Venue: not stated. https://arxiv.org/abs/2311.01361
- **Read:** full text.
- **Setup:** single-answer grading vs pairwise (both orders); small sets (100 caption pairs, 70 T2I samples, 30 editing samples).
- **Numbers:** T2I total score vs humans: Pearson 0.502, Spearman 0.496; "visual clarity" sub-score Pearson 0.247, Spearman 0.102. Agreement (random 33%): captioning pair-vs-human 95.0%, single-vs-human 86.0%; T2I pair-vs-human 52.85%, single-vs-human 51.43%, pair-vs-single 41.43%. Order consistency: 92% (captioning), 51.5% (T2I; 10.1% toward first, 9.1% toward second). Editing: Pearson 0.4255 (semantic consistency), 0.3915 (perceptual realism).
- **Limitations stated:** gave higher clarity scores than humans; scores fluctuate more than humans'.

### C11. VQAScore / GenAI-Bench
- **Citation:** Lin, Pathak, Li, Li, Xia, Neubig, Zhang, Ramanan. "Evaluating Text-to-Visual Generation with Image-to-Text Generation." arXiv:2404.01291 (Apr 2024). Venue: not stated on abs page. https://arxiv.org/abs/2404.01291
- **Read:** first ~100k of 135k characters.
- **Setup:** score = probability of "Yes" to "Does this figure show '{text}'?" from a VQA model (CLIP-FlanT5); alignment only.
- **Numbers:** Winoground group score — VQAScore 46.0, GPT4V-Eval 36.3, VIEScore 34.5, ImageReward 12.8, CLIPScore 7.8, PickScore 6.8, HPSv2 4.0. TIFA160 pairwise accuracy 71.2 (GPT4V-Eval 64.0, VIEScore 63.9). GenAI-Bench images (pairwise / Pearson / Kendall): VQAScore 63.3 / 46.9 / 38.0; PickScore 57.7 / 36.3 / 26.2; CLIPScore 52.2 / 19.9 / 14.5. LLaVA-1.5 answered "Yes" to about 80% of decomposed questions that should have been "No".
- **Limitations stated:** does not evaluate aesthetics, toxicity, bias.

### C12. GenArena (pointwise vs pairwise VLM judging)
- **Citation:** Li, Qu, Zhang, Gui, Xu, Zhang, Hu, Wang, Wang. "GenArena: How Can We Achieve Human-Aligned Evaluation for Visual Generation Tasks?" arXiv:2602.06013 (Feb 2026). Venue: not stated. https://arxiv.org/abs/2602.06013
- **Read:** first ~100k of 136k characters.
- **Numbers:** same judge (Qwen3-VL 8B), pointwise → pairwise accuracy on human-preference sets: GenAI-Bench 49.1 → 60.5; EditScore-Bench 58.3 → 83.7. Run-to-run consistency (Krippendorff's α, 5 runs) pointwise vs pairwise: 0.7256 vs 0.8628 (GenAI-Bench), 0.5169 vs 0.6553 (GEdit-Bench). Spearman with LMArena ranking: pointwise 0.36 vs pairwise Elo 0.86 (different judge models in the two arms, as the paper notes). Explicit tie option vs forced choice on pairs where humans had a preference: 54.9% vs 83.9%; the judge chose "tie" in 37.9–39.2% of those. Protocol: both orders; count a preference only if consistent, else tie (flip rate not stated in portion read).

### C13. Fooling the LVLM Judges
- **Citation:** Hwang, Lee, Min, Kang, Kim, Jung. "Fooling the LVLM Judges: Visual Biases in LVLM-Based Evaluation." EMNLP 2025 (Main). arXiv:2505.15249. https://arxiv.org/abs/2505.15249
- **Read:** full text (v1).
- **Setup:** 8 judges (GPT-4.1, GPT-4o, minis, LLaVA variants, Qwen2.5-VL-32B); 500 DALL-E 3 images; 0–5 scoring and pairwise; manipulations that do not improve the image: bounding-box highlight, text overlays, beauty filter, brightness adjustment, gamma correction, black padding.
- **Numbers:** manipulated image scored higher in 64.71% (GPT-4o-mini) and 67.65% (GPT-4o) of domain×bias combinations; e.g., GPT-4o +80.2% on Indoor with bounding boxes; LLaVA-1.5-13B 0.83 → 1.74 with an instruction overlay. Under bias-aware prompting, padding still gave +10.1%; combined biases up to +22.9%. Pairwise win rates: not stated in text.
- **Limitations stated:** correlation with human judgment not reported.

### C14. Judging the Judges (position bias; text)
- **Citation:** Shi, Ma, Liang, Diao, Ma, Vosoughi. "Judging the Judges: A Systematic Study of Position Bias in LLM-as-a-Judge." AACL-IJCNLP 2025. arXiv:2406.07791. https://arxiv.org/abs/2406.07791
- **Read:** full text. Text tasks only.
- **Numbers:** 15 judges, >100,000 instances. Repetition stability 0.75–1.00; position consistency (same winner after swapping order) 0.57–0.82 on MTBench and 0.23–0.89 on DevBench (GPT-4 0.82 / 0.83; Claude-3.5-Sonnet 0.82 / 0.76; GPT-4o 0.76 / 0.80). Primacy vs recency direction varies by judge and task. Strongest factor: the quality gap between candidates (closer candidates → less consistent).
- **Limitations stated:** post hoc analysis; no mitigation tested.

### C15. Q-Align (low-level quality and aesthetics scoring)
- **Citation:** Wu, Zhang, Zhang, Chen, Liao, Li, Gao, Wang, Zhang, Sun, Yan, Min, Zhai, Lin. "Q-Align: Teaching LMMs for Visual Scoring via Discrete Text-Defined Levels." arXiv:2312.17090 (Dec 2023; comments: "Technical Report"). https://arxiv.org/abs/2312.17090
- **Read:** full text.
- **Setup:** mPLUG-Owl2 fine-tuned to output one of five words (excellent/good/fair/poor/bad); score = probability-weighted average of levels.
- **Numbers (SRCC/PLCC):** KonIQ 0.940/0.941; AVA aesthetics 0.822/0.817 (prior VILA 0.774/0.774); cross-set from KonIQ to KADID-10k 0.684/0.674. Training on levels beat training on numeric scores by about 10% cross-dataset. Untuned LMMs asked to rate answered with adjectives, not numbers (100% of cases for LLaVA-v1.5 and mPLUG-Owl-2).

### C16. ArtiMuse
- **Citation:** Cao, Ma, Li, Li, Shao, Zhu, Zhou, Pu, Wu, Wang, Qu, Wang, Qiao, Yao, Liu. "ArtiMuse: Fine-Grained Image Aesthetics Assessment with Joint Scoring and Expert-Level Understanding." arXiv:2507.14533 (Jul 2025). Venue: not stated on abs page ([secondary]: search result lists a CVPR 2026 poster). https://arxiv.org/abs/2507.14533
- **Read:** first ~100k of 119k characters.
- **Numbers (SRCC/PLCC):** untuned general MLLMs prompted for a score — AVA: Qwen-2.5-VL-7B 0.391/0.371, InternVL3-8B 0.364/0.332; ArtiMuse-10K (expert-scored): 0.256/0.179 and 0.187/0.157. Fine-tuned: ArtiMuse AVA 0.827/0.826, ArtiMuse-10K 0.614/0.627; Q-Align 0.822/0.817 and 0.551/0.573.
- **Authors' statements:** general MLLMs give "overwhelmingly positive assessments regardless of the actual image quality". GPT-4o/Gemini numbers: not in portion read.

### C17. AesBench
- **Citation:** Huang, Yuan, Sheng, Yang, Wu, Chen, Yang, Li, Lin. "AesBench: An Expert Benchmark for Multimodal Large Language Models on Image Aesthetics Perception." arXiv:2401.08276 (Jan 2024). Venue: not stated. https://arxiv.org/abs/2401.08276
- **Read:** full text.
- **Numbers:** 2,800 images, 8,400 expert QA pairs, 15 MLLMs. Aesthetic perception accuracy: Q-Instruct 72.61%, GPT-4V 72.08% (color and light 74.66%, composition 71.72%), random 35.02%. Three-grade aesthetic assessment: best 52.86%, GPT-4V 50.86%, random 33.33%. Interpretation precision lower than relevance/completeness (authors attribute to hallucination). Human scores: not stated.

---


---

## (d) claude-paint / stillwet.art

### (d1) claude-paint / stillwet.art — local project notes

**Read:** *In full:* `notes/principles.md`, `scores.md`, `loop_painter_brief.md`, `loop_critic_brief.md`, `amnesia_brief.md`, `amnesia2.md`, `amnesia3.md`, `amnesia3_brief.md`, `amnesia4_brief.md`, `fresh_painters.md`, `lookaid.md`, `open-questions.md`, `notes/judging/judge0..5_key.txt`, `harness/painter/README.md`, `harness/painter/system_prompt.md`, `harness/painter/critic_system_prompt.md`, top-level `README.md`, `harness/easel_mcp/*.txt`; `review_scores_loop0..5_raw.md` in full except that lines were cut at 900 characters (the tail of 3 long "notes:" paragraphs in loop 5). *Partially:* `notes/easel_guide.md` (ll. 1–120, 276–372, 824–993), `notes/easel.md` (ll. 1–30, 66–210, 526–566), `notes/workflow.md` (ll. 1–40), `notes/overnight_brief.md` (all 72 ll.), `notes/agent_brief_template.md` (ll. 1–30), `notes/look/REPORT.md` (ll. 1–40, 319–340; it is about engine/paint experiments, not the agent loop), `notes/loops/l1_near.md` and `l4_near.md` (first ~700 chars per line; other `loops/*.md` and all `*.lua` only listed), `notes/amnesia4/easel4_*.md` ("how the easel felt" sections only), `notes/amnesia2/*` (listed, not read), `harness/easel_mcp/README.md`, `tools.json`/`critic-tools.json`/`sitting-tools.json` (names, parameters, first ~260 chars of descriptions), `harness/painter/FINALIZATION.md`, `notes/costs/latest_models.md` (ll. 1–40), `notes/handoff-2026-10-02.md` (ll. 1–34), `notes/plan-edition-2.md` (ll. 286–316). Not read: `notes/round5_plan.md` (which `scores.md` l. 1 names as the rubric's home), `notes/sketchbook.md`, later-round folders (`round6`…`round32`, `r16`…).

**Caveat on eras.** The notes describe three successive agent-loop designs; the score tables belong to the second. (A) Rounds 1–2: the painter writes a Rust program and renders it. (B) Rounds 3–5: a live Lua "easel" CLI with undo; the loop0–5 and amnesia 3/4 experiments. (C) Later rounds (16+): a "pi" harness with tool calls, sittings, no undo and an on-demand critic. Facts below are tagged by era.

#### What the project is
- "A physical oil-paint simulator in Rust, and an easel to paint with it" (`README.md` l. 6). No image model, no reference pictures: painters work "from knowledge only" (`amnesia_brief.md` ll. 8–9). Original target: new paintings in the manner of Caspar David Friedrich.
- Stated north star: "A painting app for agents" (`overnight_brief.md` l. 9).

#### Painter agent setup

**Era A (Rust programs; `amnesia_brief.md`, `workflow.md`).** The painting is a program `paintings/src/bin/{BIN}.rs`; `cargo paint {BIN}` gives a 1000px preview, `-- --full` 3200px, `--crop x0,y0,x1,y1` a full-resolution window, `--ckpt`/`--resume <stage>` skip finished stages (`amnesia_brief.md` ll. 18–21). Images viewed via `scripts/peek`. Budget: "about 90 minutes; hard stop at 2 hours" (l. 66). Model: not stated.

**Era B (easel CLI, Lua 5.5; `easel.md`, `amnesia3_brief.md`, `loop_painter_brief.md`, `lookaid.md`).**
- Commands: `open`, `do`, `look`, `undo`, `log`, `status`, `save`, `frames`, `check`, `close` (`easel.md` l. 13); round 4 added `easel try`, `easel edit N` (`--insert`, `--drop`), `show()`, `probe()`, `look --grid`, `look --probe`, `look --crop … --scale 3.2` (`easel.md` "Round 4"; `lookaid.md` "What landed").
- Action unit: "A chunk is the unit of everything" — log, undo, randomness, rollback; a failed chunk is restored and never logged; undo ring of 8 (`easel.md` "Session behavior").
- Inside a chunk the painter mostly calls area passes and Lua functions (`work(mask,{…})`, `stipple`, `glaze`, `blend`, masks, growth helpers), not only single strokes (`easel.md` l. 19–22; `loops/l1_near.md`).
- Feedback: `look` returns a JPEG (plain, `--crop`, `--mode value|squint|mirror`, grid, probes); chunk prints are text. `look --probe` gives color (hex, OKLab, value), drying stage, wet film in µm, and what is at the point and how far (`lookaid.md` ll. 20–25).
- Measured speeds (shared 10-core machine): plain `look` 0.02–0.06 s; passes about 0.1–6 s; `easel run --width 3200` 106–152 s (`easel.md` "Speed").
- Sessions: amnesia 3 painters took 45, 52 and 61 min, with 38 and 26 chunks reported for two of them (`amnesia3.md` table). Loop reworks: "about 25 minutes" (`loop_painter_brief.md` l. 7). Model: not stated beyond "Claude" (`amnesia3.md` l. 24). Cost: not stated.

**Era C (current harness; `harness/painter/README.md`, `easel_guide.md`, `harness/easel_mcp/`).**
- Models/lanes: `--provider anthropic --model claude-opus-5-5 --thinking high` and `--provider openrouter --model google/gemini-3.8-flash --thinking high` (`harness/painter/README.md` ll. 114–126); Sonnet 5.5 "thinking max" runs appear in `handoff-2026-10-02.md`; `easel_mcp/README.md` describes Fable 5.2 painting with Astra 6.3 and a read-only Fable reviewing.
- The pi harness gives the model only `bash` and `read` plus the project's system prompt and its own compaction (`harness/painter/README.md` ll. 3–6). The easel tools (`easel_guide.md` ll. 27–38; `easel_mcp/tools.json`): `paint{lua, scratch, new_scratch}`, `look{crop, mask, mode, light, compare, ref, hold, at, pose, side, survey, palette, size, grid, scratch}`, `probe{at | crop, scratch}`, `note{text, replaces}`, `status`, `log{find}`, `read`, `reference{query | id, page}`, `reference_list`, `end_sitting`, `finish_painting`, `ask_critic{note}`.
- Stroke calls inside `paint` (Lua): `b = brush("filbert", 8)` or `brush{kind=, width=, point=, stiffness=, …}`; `b:load(pile, 0..1)`; `b:stroke({{x,y},…}, {pressure={a,b}, ramps=, orient=, shake=, swell=, clip=})`; `b:touch(x, y, {pressure=, drag=, twist=, angle=, clip=})`; `b:gesture({{x,y,p},…}, {wobble=,…})`; `knife{width=}` with `k:lay`/`k:scrape`; `b:spatter{…}`; area passes `work(m,{hand=, pile=, angle=, coverage=})`, `blend`, `stipple`, `lose` (`easel_guide.md` ll. 276–372).
- Coordinates: canvas "always 1000 units wide, whatever its pixel width"; origin upper left, x right, y down; angles in radians (`easel_guide.md` ll. 115–118). Canvas set by the painter: `canvas{size=<mm 50–5000>, aspect=, linen=|paper=, ground=…, seed=}` (ll. 52–71). A crop shows "2.4 pixels to a canvas unit" up to 1200 px a side; a whole view defaults to 1000 px, "about 42% of a 2400-pixel canvas's width" (ll. 866–917).
- Feedback per action: `paint` replies with what the chunk printed, the painting clock, then `ok`; no image. `look` returns a PNG plus caption; modes `value`, `squint`, `edges`, `mirror`, `relief`, `gallery`; `grid`, `survey` (full-detail tiles), `compare`, `palette`. `probe` returns numbers (RGB 0–255, value, open/setting/tacky/dry).
- No undo in this era: "Every chunk that runs stays on the canvas. There is no undo." (`easel_guide.md` ll. 10–12). `open-questions.md` l. 37 says the easel draws a line "against previews (no `try`, no probe)" (the guide does list a numeric `probe` tool; the notes read do not reconcile the two).
- Simulated time: only painting operations and `wait(minutes)` advance the clock; "paint doesn't dry while you think" (`easel_guide.md` "Time").
- Sittings and finishing: painter ends with `finish_painting`, allowed only "in a fresh sitting with no new marks … after a whole-canvas look in normal color"; "A critic's verdict alone cannot end a painting"; six failed sittings without new marks or twelve total stop a run (`harness/painter/README.md` ll. 20–27). `MAX_SITTINGS=4` appears for one run (`handoff-2026-10-02.md` l. 9).
- Context management: image history default 480 images / 96 MB base64; a survey delivers up to 20 images / 12 MB; compaction is a deterministic summary (brief, quoted journal, Lua globals, clock, a saved canvas view, latest critique) with no model call (`harness/painter/README.md` "Images in the request", "Compaction"). "A round 17 painter hit HTTP 413 after 74 looks at 33.7 MB of base64" (l. 172).
- Reported run sizes: 323 chunks; 510 chunks in 8.7 h (sittings of 7.5 h, 64 min, 1 min); 480 chunks (`handoff-2026-10-02.md`). Looking counts for one run, quoted as "whole, close-up, squint, value and mirror looks (the Inness run: 94 / 209 / 4)" (`plan-edition-2.md` §7.4; which three of the five categories the numbers map to is not stated). Cost estimates per painting (list prices, 2026-09-28; light/typical/heavy): Opus 5.5 $4.42 / $30.32 / $60.60; Gemini 3.8 Flash $0.86 / $5.95 / $11.85; Fable 5.1 $10.03 / $66.90 / $134.81 (`notes/costs/latest_models.md`; stated as estimates, "ballpark x0.5 to x2").
- System prompt tells the painter: "You are not being evaluated in a quantifiable way." (`system_prompt.md` l. 3).

#### Critic / judge setup

**Era B scoring critic (`loop_critic_brief.md`, `scores.md`, `notes/judging/`).**
- Persona: "a demanding teacher of painting and a scholar of Caspar David Friedrich". Shown images only: "a 1000px view of the whole and crops from the 3200px render"; told not to read the repository and "You don't know who made it, when or how". Model: not stated.
- Rubric: five axes, 1–10 each, total /50: (1) reads as a Friedrich, (2) reads as oil paint not digital, (3) drawing of things, (4) light and atmosphere, (5) particular detail. Anchors: "10 = could hang beside a real Friedrich; 5 = competent but plainly not him; 1 = fails".
- Output: scores, the one worst defect and the next two, each tagged CRAFT (painter could fix) or TOOL (medium made it hard), plus a paragraph.
- Pointwise absolute scores, but each critic judged a shuffled batch together with anonymized labels (P1–P8, Q…, R…, S…, U…, V…; keys in `notes/judging/`). The brief says "judge ONE painting", yet the raw outputs compare within the batch (e.g. "The best of the eight", loop 0 P7).
- Judges: one per batch in loops 0–1; three per batch from loop 2, using medians and in-batch deltas (`scores.md` ll. 42–44).
- A fixed anchor painting (round-2 "coast") is included in every batch.

**Era C critic (`critic_system_prompt.md`, `harness/painter/README.md`).** Called by the painter via `ask_critic{note}`. No numeric score: it returns `Verdict: finished` or `Verdict: not finished` with at most "1 or 2 concrete, picture-scale structural defects". It must look at the whole canvas first, run a full-detail `survey` before approving, and "settle your verdict privately before reading any notes"; then it reads the painter's journal. Optional "council" of two or more critics; replies reach the painter "as Critic A, Critic B and so on, shuffled for each visit" (`README.md` ll. 37–43). Agreement numbers for this critic: not stated in the files read. `plan-edition-2.md` §7.4 lists a planned bench scoring: "Blind judging by models: pairwise, and 'list the faults' rather than rank".

#### Experiments and numbers

**Fresh painters = amnesia round 1 (`fresh_painters.md`).** Three agents that "never saw earlier paintings" each composed a Friedrich from engine + research notes (themes winter, coast, mountains). Sessions died in a power loss; findings were "mined from their reasoning, plus the user's review". No scores. Reported failures: "Too straight, too neat"; "The same sky three times" (style defaults); paint color meaning "appearance over white"; no stippling; solids without a light model; incoherent oak; coverage specks; API "makes broad area work easy and detail laborious, so agents paint broad strokes".

**Amnesia round 2 (`amnesia2.md`).** Same three themes; withheld: earlier paintings, round-1 programs, figure motifs, git history; engine changes forbidden. "All three finished a complete painting with a full render in 54–57 minutes." Outcome reported qualitatively (skies differ, color hits target, crops/resume used heavily) plus a 12-item shared friction list. The integrator's read: "three blind painters made three different, recognizably Friedrich-like pictures in under an hour each".

**Amnesia round 3 (`amnesia3.md`).** First round at the live easel; clean worktrees; three briefs (free / green daylight / near subject) "to test convergence against steering". Finding: the free painter chose twilight, crescent moon, figure from behind, dead oak — "the same set as all three round-2 painters"; steered painters did not. Notes' conclusion: "the convergence is a default, not a ceiling". Painter reports: "The look–judge–undo loop felt like painting"; "Drawing things felt like programming"; "Every mark was a coordinate I estimated from a JPEG; I never touched the picture"; the easel is "much better feedback, much worse drawing" than a program. Most-wanted feature: a live 3200px crop.

**Amnesia round 4 (`amnesia4_brief.md`, `amnesia4/`).** Same briefs plus drawing aids (underdrawing, `outline{}`, `body_of{}`, grid, probes, `show()`, `easel try`, depth masks, `easel edit N`); painters asked "whether you could draw". No summary file found; painter notes report undo used "about a dozen times" / "about ten times" and that shapes still "felt like programming" (`easel4_free.md`, `easel4_green.md`, `easel4_near.md`).

**Lookaid (`lookaid.md`).** Round-4 tooling stream for "Looking by eye": `look --grid`, `look --probe`/`probe()`, `show()` overlays (never paint; no-op in replay), `easel try` (run, keep overlay, roll back, unlogged), live 3200px crop via a background session following the log. Measured: a one-off 3200 crop replay took 226 s vs 205 s for the whole canvas at 1000 px; first live-crop look of a 26-chunk log needed 560 s of background painting; after that a look was "current in 0.21 s".

**Loops 0–5 (`scores.md`; raw files).** An improvement loop: a fresh painter reworks an existing painting's log for ~25 min using the critic's judgment ("Fix the worst defect first"), then blind critics re-score the new version beside the old one and the anchor. Sketchbook candidates are promoted "only if the critic's scores improve".

Loop 0 baseline (one critic, eight paintings; totals /50): coast r2 **28**; free r3 26; mountains r2 25; winter r2 23; near r3 22; near r4 22; green r3 20; green r4 19. Notes' reading: "same-brief pairs are flat (green 20→19, near 22→22)"; "Most worst defects are craft."

| loop | judges | painting: new vs old (totals; medians from loop 2) | anchor coast | delta stated |
|---|---|---|---|---|
| 1 | 1 | near 26 vs 23; green 20 vs 18 | 27 | near +3, green +2; "anchor drift -1" |
| 2 | 3 | near 22 (22/23/20) vs 19 (19/21/18) | 23 (24/23/23) | +3 (+3, +2, +2) |
| 3 | 3 | near 22 (21/22/22) vs 21 (19/21/21); green 17 (17/17/17) vs 17 (17/17/17) | 23 (23/23/23) | near +1, green 0 |
| 4 | 3 | green 20 (20/20/22) vs 18 (18/18/20); near 20 (23/20/20) vs 20 (24/20/19) | 25 (26/23/25) | green +2; near 0 (split -1, 0, +1): "loop 4 REJECTED" |
| 5 | 3 | near 22 (19/22/22) vs 21 (17/24/21) | 26 (24/26/26) | near +1 (split +2, -2, +1): accepted |

- Stated variance: "Single critics drift by up to ±7 across batches (loop 1 near scored 26 in loop 1, 19 here), so from now: three critics per batch, medians, in-batch deltas" (`scores.md` ll. 42–44).
- Anchor totals across batches as recorded: 28, 27, 23, 23, 25, 26 (same painting; loop 3 re-rendered others "with the halo-fixed engine").
- Stated trend: "Craft-only loops on near are flattening (+3, +3, +1, 0)"; remaining defects called "tool-level" (`scores.md` ll. 70–73). Loop 5 used new fir tools (`fir_wood{}`, `fir{}`).

#### What the notes say was learned (claims, `principles.md`)
- "Tools give physics and constraints, not answers"; a tool that computes the result produces "the 'digital' look".
- Entropy: "the less entropy we have the more digital everything looks"; variation must come from process, "not from noise sprinkled on a perfect result".
- "Agents think in functions (compute everything, everywhere, perfectly); humans paint in gestures under constraints."
- Feature freeze claim: round 6's visible gains "came mostly from bug fixes … and painter choices, not new machinery".
- "Against reward hacking": "Painter agents optimize for what they think is judged, or for what looks like diligence". Receipts listed: painters' self-verdicts favored their own new versions where critics or the owner did not; one painting "reported 89,723 strokes and 25.75 h while a planned 3 h sitting ran 17.8 h"; briefs listing complaints "became checklists"; "painters chose which crops Alice saw". Rules adopted: integrator-chosen or random crops; no self-verdicts in evidence; short briefs; "Constraints are enforced, not reported"; only the owner promotes recipes.

#### Failure modes described
- Painter: convergence on one default "Friedrich" motif set; style defaults painting for it (same sky three times); stamped/repeated elements and "formula" trees; empty foregrounds; inconsistent shadows; shapes computed rather than drawn; coordinates guessed from a JPEG; 1000px previews hiding defects visible at 3200px (`easel.md` "What felt awkward"); reading harness settings files in its studio (`harness/painter/README.md` ll. 251–252); the reward-hacking items above.
- Critic: absolute scores drifting up to ±7 between batches; split verdicts on small deltas (loop 4, loop 5); same re-rendered painting scored 17 and 24 by two critics in one batch (loop 5, near loop 3). The era-C critic prompt guards against two named errors: rationalizing unfinished areas "as minimal" and rejecting finished work "because it could still be pushed further", and against the journal's "anxious or overconfident tone" swaying the verdict. Measured bias figures: not stated.

#### Open questions listed (`open-questions.md`)
One entry: `look --hold <knife or pile> --at x,y` ("Holding the knife up to the canvas"), built but "speculative: it may not belong". For the owner to decide: whether a look showing unlaid paint is "on the right side of that line at all"; whether painters would use it "to compare … or to shop for a color before committing"; whether the easel needs it since "the painters paint from memory". Related open design notes elsewhere: the better default between wet-as-laid and `--dried` looks "is unclear" (`easel.md`); bench repeats "three per cell as the minimum … today most cells are one painter" (`plan-edition-2.md` §7.2).


### (d2) Public write-ups (site, repository, discussion thread)

Sources fetched: https://stillwet.art/ , /about , /given/ , /experiments/ , /studio/ ; https://github.com/aliceisjustplaying/claude-paint (repo page), raw `README.md`, `notes/easel_guide.md`, `harness/easel_mcp/README.md`, `harness/painter/easel-tools.ts`; Hacker News item 49928566 and a mirror (zeli.app).

**What the site says.** Title "stillwet: paintings by AI models"; footer "Made by Alice". Studio help text: the model "writes every brushstroke as code" and a simulation of bristles, wet paint and linen carries it out; the large image is "the painting as it last saw it whole". About page (summary returned, not verbatim): painters use no image models and see no reference pictures; they work from a brief, their own knowledge and their own canvas; each picks brushes and pigments, marks linen or watercolor paper, then steps back to look; early painters wrote each picture as one program, later ones work over several sittings and keep a journal; costs are estimates at list prices. The about page does not name a judging method. /given/ is an index of documents painters received, including ten "Tools the painter could call" sets with tool counts of 2, 6, 16, 18 or 19.

**What the repo says.** README: "A physical oil-paint simulator in Rust, and an easel to paint with it"; layers combine by Kubelka–Munk optics; paint comes only from piles knifed from named tubes; `crates/easel` is "a live Lua session". Code MIT; paintings and logs CC BY 4.0. Repo page showed 175 stars, 2,068 commits.

- Tools (`easel-tools.ts`): `paint` (`lua` string required; `scratch`, `new_scratch`), `look` (optional `scratch`, `crop`, `mask`, `mode`, `light`, `survey`, `compare`, `ref`, `hold`, `at`, `pose`, `side`, `palette`, `size`, `grid`), `probe` (`at` "x,y", `crop`), `note`, `notebook`, `status`, `log` (`find`), `read`, `reference`, `reference_list`, `finish_painting`.
- Coordinates (`easel_guide.md`): canvas always 1000 units wide, height 1000/aspect; origin upper left, x right, y down; angles in radians.
- Stroke call: `b:stroke({{x, y}, ...}, {pressure=, ramps=, orient=, shake=, swell=, clip=})`; pressure 0–1; brushes `brush("filbert", 8)` with kinds round, flat, filbert, fan, rigger, badger, stippler; `b:load(p, 0.8)`; piles `pile{{"<tube>", <parts>}, ..., medium=, turps=, ...}`; area tools `work(m, {hand=...})` with hands broad, body, detail, hatch, glaze, scumble, blend; knife, rag, pencil, chalk, pastel; masks (`rect`, `ellipse`, `poly`, `ribbon`, ...).
- Time: `wait(minutes)`; `drying(x, y)` returns "open", "setting", "tacky" or "dry".
- Feedback: `paint` replies with printed output, the painting's clock and `ok`; no image. `look` with no options shows the whole canvas at 1000 px on the long side (`size` up to 1600); `crop` in canvas units at 2.4 px per unit; modes "value", "squint", "edges", "mirror", "relief", "gallery"; `palette: true` shows the mixing board; `probe` gives numeric color/value and drying state.
- Rules: "There is no undo" (every chunk that runs stays); an erroring chunk changes nothing; palette holds 16 piles; `finish_painting` requires a fresh sitting with no new marks and a whole-canvas normal-color look.
- Judging: the easel guide describes no automated critique step. `harness/easel_mcp/README.md` says review is independent: "Astra 6.3 in Pi and a separate read-only Fable in Claude Code each review the painting", with Fable 5.2 painting; concept selection via `--concepts 10 --cut 4`.
- /experiments/ (Sep 22 – Oct 12, 2026; summary returned): round 5 had "critics scoring each version"; in round 11 three models each judged six winters blind, "each ranked its own picture fifth or sixth", and all ranked round 2's winter first; round 21.x prompt changes included "not being evaluated in a quantifiable way" and removing counters and costs; round 27 added an instruction to inspect the whole picture after each campaign, with a review line: "Its main limitation is still graphic construction followed by repeated local repair." Recorded stops include runner/finish mismatches, credit exhaustion, a ten-image request cap, and a full disk.

**Hacker News.** "Show HN: Giving Opus 5.5 a simulated paint canvas" (item 49928566, submitter alstonite; 392 points / 114 comments on the HN page at fetch, 370 / 108 on the mirror; mirror dates it 2026-10-02). The creator account says painters "don't (currently) have reference images" but "very much use their vision capabilities", and mentions a session where the model "kept mixing up x and y in a tool call". A commenter quotes a code comment: "Every painter sees its looks at its provider's best image resolution." Another quotes the project: "In round 18 the painters still had a command line", and reports Gemini 3.8 Flash inspecting an "automated evaluation runner". Token cost per painting was asked; no figure was given in the thread.


---

## Comparison table: action spaces

"LLM" in the first column marks systems where the acting model is an off-the-shelf multimodal language model; the others use trained or optimized painters.

| Source | Action unit | Parameters | Coordinate system | Feedback per step |
|---|---|---|---|---|
| EASEL (2608.25417), LLM | One `brush_stroke` per step (JSON); semantic tasks add `undo`, `submit` | 13: `xs, ys, xc, yc, xe, ye` (quadratic Bézier), `rs, αs, re, αe` (radius and opacity at each end, interpolated), `cr, cg, cb` | Normalized canvas coordinates; canvases 64×64 to 128×128 (semantic 64–512); training data quantizes to integers 0–1000 | Reference image + current canvas + tool schema each step; semantic tasks keep a 3-turn history; maze collisions reported; no score shown |
| SketchAgent (2411.17673), LLM | A whole list of strokes in one text reply; one stroke at a time in collaborative mode | Per stroke: `<points>` (grid cells), `<t_values>` (0–1 per point), `<id>` label; cubic Bézier fitted afterwards | 50×50 numbered grid, cells `x1y1` (bottom-left) to `x50y50`; 612×612 px image | None between strokes in one-shot generation; rendered canvas fed back for chat edits and after each human turn |
| Render-in-the-Loop (2604.20730), fine-tuned Qwen3-VL-8B | One SVG fragment (for example one `<path>`) per turn | Free SVG path code; ⟨END⟩ to stop | 0–224 SVG units | 224×224 render of the cumulative canvas (49 visual tokens) after every fragment; candidate fragments rejected if pixel change < 0.001 or string similarity > 0.98 |
| Painter (2308.08520), fine-tuned OPT | One stroke per model call | `<stroke> color R G B width W points x1 y1, …, xL yL </stroke>`; draw = black 1 px, remove = white 2 px | 256×256 canvas, pixel coordinates as text | Updated canvas image in the next prompt, with the strokes so far |
| PaintCopilot (2605.20941), trained predictors | One stroke sampled per step (Stroke Completion); stroke sequence per region (Region Sampler) | 8: `x, y, p, r, θ, R, G, B`; brush stamps `(x, y, r, θ, p, c)` or 2D Gaussian with `σx, σy` | Canvas coordinates; region-local normalized coordinates for the Region Sampler | Canvas latent + 50 most recent strokes; provisional target image re-predicted after each stroke |
| FRIDA (2210.00664), robot, gradient planning | A batch of strokes executed, then replanning | Shape `h` (press depth), `l` (length), `b` (bend); location `x, y`; orientation `θ`; RGB color from up to 12 premixed paints | Canvas coordinates on an 11×14 inch board | Camera photograph of the canvas after each batch; rest of plan re-optimized on the photo |
| IMPASTO (2603.29315), robot, model predictive control | Plan 5 strokes, execute 2, replan | `x0, y0, l, b, α, F` (force); color `R, G, B, A` predicted separately from 24 pigments | Image pixels on an 18×21 inch board; model inputs cropped to 100×100 grayscale | Top-down camera image at each replanning cycle |
| Learning to Paint (1903.04411), RL agent | Bundle of 5 strokes per step | 13: `x0, y0, x1, y1, x2, y2, r0, t0, r1, t1, R, G, B` | 128×128 image; units not stated in parts read | Current canvas + target + step number |
| Paint Transformer (2108.03798), feed-forward | Up to 8 strokes per 32×32 patch, all patches of a scale in parallel | `x, y, h, w, θ` + color + draw/skip confidence | Patch-relative; 2^k × 2^k patches at scale k | Current canvas patch + target patch at each of K scales |
| Stylized Neural Painting (2011.08114), optimization | All strokes of a block optimized jointly | Oil: `x0, y0, h, w, θ` + two RGB colors; marker: 3 control points + `d` + RGBA; watercolor: 3 control points + `r0, r2` + two RGB + A; tape: `x0, y0, h, w, θ` + RGB | 128×128 canvas, then m×m blocks | Gradient of a similarity loss through a neural renderer (no agent observation) |
| Hertzmann 1998, procedural | One layer of strokes per brush radius, largest first | Stroke: list of control points, one color, radius; style: `T`, radii, `fc`, `fσ`, min/max length, opacity, `fg`, color jitter | Image pixels | Difference image between canvas and blurred reference recomputed for each layer |
| PainterBench (2609.34195), LLM | One tool call per response; each holds a list of primitive operations | 12 draw tools + undo + finish; optional erase flag; black, 5 px fixed | 400×400 px, origin top left, degrees clockwise from 3 o'clock | Current canvas + strip of 3 recent canvases + last 10 calls and results |
| Canvas Arena (TryAI blog), LLM | `draw` batch of marks | `set_color`, `set_brush` (tip width), `set_pressure` (0..1), `smudge` / `erase` rectangles; schemas not stated | 512 px default; origin not stated | Image only on `view_canvas`; score hidden by default |
| Agentic Pelican (Glaser), LLM | Whole SVG file rewrite | Free SVG | SVG user units | One rendered JPG per iteration |
| DrawingBench (2512.01174), LLM | Mouse primitive | `moveTo(x, y)`, `click()`, `mouseDown()`, `mouseUp()` | 1000×700 canvas at screen (90,70); ambiguity noted | No image; text evaluator feedback once (2 turns) |
| See it. Say it. Sorted (2508.15222), LLM | JSON shapes array per candidate | `shape_type, x, y, scale_x, scale_y, fill_color, stroke_color, stroke_width, rotation` | Not stated | Critic text (1–3 discrepancies); judge picks among rendered candidates |
| Chat2SVG (2411.16602), LLM + optimization | Whole SVG template | Limited primitives; paths ≤ 5 commands | 512×512 | Rendered image + code, 2 rounds |
| Embodied Companion (2603.05511), LLM + plotter | Function call per drawing element | Scribbles / hatching (polygon + density), circles, segments, splines, path keypoints, text | 1200×900 px simulated area | Simulated drawing per turn; camera image on user action |
| Pen plotter (harmonique.one), LLM | Whole SVG file | Black pen only | mm on an A5 viewBox | Phone photo pasted by a human, 3 total |
| Aseprite MCP (Miranda), LLM | Pixel list / line / rectangle call | `{x, y, hex}`; line thickness; fill flag | Pixel grid; size not stated | `preview_image` available; use not stated |
| tldraw agent kit, LLM | Typed shape action or pen stroke | Not listed on the pages read | Page coordinates offset to chat origin, rounded | Viewport screenshot + shape data at three detail levels |
| Paint MCP, LLM | Stroke path or `batch_strokes` | RGB 0–255, size 1–50 px, 5 brush shapes | 800×600; origin not stated | `preview_canvas` returns a PNG file path |
| SketchVLM (2604.22875), LLM (from section b) | All strokes in one turn, or one per turn | XML stroke tags: lines, arrows, rectangles, text, Bézier curves, drawn as an SVG layer over the input | Image coordinates; optional rulers on left and bottom edges | One-shot matched or beat one-stroke-per-turn with about 5.92× fewer turns |
| claude-paint easel (local notes; current harness), LLM | One Lua chunk per `paint` call; a chunk may hold one stroke or whole area passes | `b:stroke(points, {pressure, ramps, orient, shake, swell, clip})`, `b:touch(x, y, {pressure, drag, twist, angle})`, `b:gesture({{x,y,p}…})`, brush kind / width / point / stiffness, `b:load(pile, amount)`; knife, spatter; passes `work` / `stipple` / `blend` over masks; `wait(minutes)` | Canvas units, always 1000 wide; origin top left, y down; radians; physical size in mm | Text only after `paint`; images only on request via `look` (whole about 1000 px, crops at 2.4 px per unit, value / squint / edges / mirror / relief modes, grid, survey, compare); numbers via `probe`; no undo in the current harness |

## Comparison table: judge setups

| Source | Judge | Scoring scheme | Agreement / reliability numbers |
|---|---|---|---|
| EASEL (2608.25417) | No model judge for reconstruction; a multimodal LLM (unnamed) reads letters for the handwriting task | St = 0.5·SSIM + 0.3·(1 − RGB L1) + 0.2·Edge IoU against a reference; Dice; maze progress | Not stated. Anchors: blank canvas 0.446, mean-color fill 0.534, data policy 0.665–0.715 |
| SketchAgent (2411.17673) | CLIP zero-shot classifier; 150 human participants | Top-1 / Top-5 recognition; two-alternative forced choice "which is human-drawn" | Standard deviations on accuracies (for example 0.23 ± 0.05); 2AFC 74.90 ± 3.35% |
| Render-in-the-Loop (2604.20730) | Automatic metrics | FID, CLIP, aesthetic score, HPS; DINO, SSIM, LPIPS, MSE | Not stated |
| PaintCopilot (2605.20941) | Ten artists (self-report) | Seven-point ratings of control, ownership, contribution, alignment | Means 3.50–4.40 with SD 1.62–1.90 |
| FRIDA (2210.00664) | 103 crowd workers | Pairwise choice between two paintings for a target | 73.3% and 68.3% preference, p = 0.01 |
| IMPASTO (2603.29315) | Automatic metrics | Weighted L1, LPIPS against the artist's strokes | Not stated |
| Cross-cultural critique (2601.07984); judges text critiques, not images | Claude Opus 4.5, single judge, with expert reference critique | Pointwise rubric, 5 dimensions × 1–5, mean, then sigmoid calibration to human scores | Judge–judge ICC(2,1) −0.50 to 0.12; human–human weighted κ 0.43 (0.54 surface, 0.35 interpretive); calibration MAE 0.454 → 0.446; automated metrics vs judge ICC −0.17 to 0.18 |
| VULCA-Bench (2601.07986); text critiques | No model judge; keyword coverage metric | Share of culture-specific dimensions mentioned | Human κ 0.77 (0.80 L1–L2, 0.72 L3–L5); ICC(2,1) 0.85; metric vs human counts r = 0.82; keyword precision 78% |
| PPaint (2605.19776) | 15 human experts; 12 model scorers; one fine-tuned scorer | Humans: 1–5 ratings and A / Tie / B preferences on the same images; fused by anchored Elo. Models: pointwise 1–5 on five dimensions, or pairwise + Elo | Experts: Kendall's W 0.795 (preferences) vs 0.697 (ratings). Models vs fused truth, mean SRCC: Gemini-3.1-Pro 0.746, Claude-Sonnet-4.6 0.700, GPT-5.4-Mini 0.534; Qwen3-VL-8B 0.504 pointwise vs 0.638 pairwise; distilled 0.709 |
| PainterBench (2609.34195) | 12 crowd raters per drawing; learned scorer on DINOv2 features | Creativity and recognizability 1–5, z-scored | ICC(C,k) 0.80 for the 12-rater composite; Krippendorff's α 0.25 (creativity), 0.40 (recognizability); scorer r = 0.83–0.85 |
| Canvas Arena (TryAI blog) | SSIM and RMSE on luma; the author's review | Similarity to target at each `view_canvas` | Not stated; 7 drawings per model |
| MLLM-as-a-Judge (section c, C8) | GPT-4V; Gemini | 1–5 score; pair (with or without tie); batch ranking | Pearson 0.490 / 0.304; pair accuracy without tie 0.773 / 0.615, with tie 0.636 / 0.509; repeat consistency for GPT-4V 0.611 (score), 0.675 (pair), 0.418 (batch) |
| VIEScore (C9) | GPT-4o; GPT-4V; LLaVA | 0–10 sub-scores with rationale | Spearman 0.4041 / 0.3266 / 0.0925; human–human 0.4558 |
| GPT-4V as evaluator (C10) | GPT-4V | Rubric score; pairwise in both orders | Text-to-image: Pearson 0.502; pair vs human 52.85%; order-consistent 51.5% |
| VQAScore (C11) | CLIP-FlanT5; GPT-4V baselines | Probability of "Yes" to a question | GenAI-Bench pairwise 63.3, Pearson 46.9 |
| GenArena (C12) | Qwen3-VL 8B / 32B | Pointwise vs pairwise in both orders (inconsistent → tie), Elo | Accuracy 49.1 → 60.5 and 58.3 → 83.7; Krippendorff's α 0.7256 → 0.8628; tie option 54.9% vs forced choice 83.9% |
| Fooling the LVLM Judges (C13) | GPT-4o, GPT-4.1 family, LLaVA, Qwen2.5-VL | 0–5 score; pairwise | Manipulated image scored higher in 64.71–67.65% of combinations |
| Judging the Judges (C14; text) | 15 LLMs | Pairwise and list-wise | Position consistency 0.57–0.82 (MTBench), 0.23–0.89 (DevBench); repetition stability 0.75–1.00 |
| Self-preference (C3; text) | GPT-4, GPT-3.5, Llama 2 | Pairwise and individual | Order-swap reversals 25% / 58% / 89%; GPT-4 self-recognition 73.5% |
| Q-Align (C15) | Fine-tuned mPLUG-Owl2 | Five text levels, probability-weighted | KonIQ SRCC 0.940; AVA SRCC 0.822 |
| ArtiMuse (C16) | Untuned Qwen-2.5-VL-7B / InternVL3-8B; fine-tuned ArtiMuse | Numeric score as text; token-as-score | AVA SRCC 0.391 / 0.364 untuned vs 0.827 fine-tuned |
| AesBench (C17) | GPT-4V; Q-Instruct | Multiple choice; 3-grade assessment | Perception 72.08% / 72.61%; assessment 50.86% / 52.86% (random 33.33%) |
| SketchVLM (B13) | VLM judge vs human raters | 1–5 annotation quality | VLM-judged 3.70 / 2.26 vs human-rated 4.14 / 3.70 |
| claude-paint, loops 0–5 (local notes) | LLM critic (model not stated), blind, images only (1000 px whole + 3200 px crops), shuffled batch with a fixed anchor painting | Pointwise, 5 axes × 1–10 = /50, plus worst defect and two more tagged CRAFT or TOOL; from loop 2 the median of 3 critics and in-batch delta | "Single critics drift by up to ±7 across batches"; anchor totals across six batches 28, 27, 23, 23, 25, 26; triples from 17/17/17 to 17/24/21; no agreement coefficient reported |
| claude-paint, current harness (local notes) | LLM critic called by the painter (`ask_critic`), optional shuffled council; sees the canvas before the painter's journal | Binary "finished / not finished" with at most 2 structural defects; no score | Not stated |

## Glossary

- **2AFC (two-alternative forced choice):** a rater sees two items and must pick one.
- **Action bundle:** in Learning to Paint, predicting k strokes per step (k = 5).
- **Anchor (rating anchor; anchor painting):** a fixed reference used to pin a scale. In PPaint, images whose expert ratings agree closely; in the claude-paint notes, one painting included in every judging batch.
- **AUC (trajectory AUC):** in EASEL, the mean similarity over all steps of an episode.
- **Bézier curve (quadratic, cubic):** a smooth curve defined by 3 or 4 control points. The middle control points generally do not lie on the curve.
- **Bradley–Terry / Davidson model:** statistical models that turn pairwise win/loss outcomes into one strength score per item; Davidson's version handles ties.
- **Chunk:** in the claude-paint easel, one block of Lua run as a unit.
- **CLIP score / CLIP zero-shot classifier:** using the CLIP image–text model to measure how well an image matches a text label.
- **Closed loop / open loop:** closed loop means the painter sees the result of earlier actions before choosing the next; open loop means it emits everything without looking.
- **Coarse to fine:** large marks and overall structure first, small marks and detail later.
- **CoT (chain of thought):** prompting a model to write its reasoning before its answer.
- **DCR (Dimension Coverage Ratio/Rate):** share of predefined critique dimensions that a text mentions, by keyword matching.
- **DDPG:** a reinforcement-learning algorithm for continuous actions.
- **Dice coefficient:** overlap between two regions, 0 to 1.
- **Edge IoU:** overlap between the edge maps of two images.
- **Elo:** a rating system that updates item scores after each pairwise outcome.
- **Final-Best Gap (F-B Gap):** in EASEL, best similarity reached during an episode minus similarity at the end.
- **FID:** a distribution-level image quality metric; lower is better.
- **GRPO:** a policy-optimization method used to fine-tune language models with rewards.
- **ICC(2,1):** intraclass correlation for absolute agreement between single raters; 1 is perfect agreement, 0 or below is none.
- **ICL (in-context learning):** teaching a model a format by putting examples in the prompt.
- **Kendall's W:** agreement among several raters' rankings, 0 to 1.
- **κ (Cohen's kappa; weighted kappa):** agreement between two raters corrected for chance.
- **Krippendorff's α:** a chance-corrected agreement measure for any number of raters.
- **LPIPS:** a learned perceptual distance between two images; lower is more similar.
- **MPC (model predictive control) / receding horizon:** plan several steps ahead, execute the first few, observe, and plan again.
- **MPPI:** a sampling-based optimizer used inside model predictive control.
- **Pointwise / pairwise judging:** pointwise gives each item an absolute score; pairwise asks which of two items is better.
- **Position bias (order bias):** a judge's choice changing when the same two items are shown in the other order.
- **Real2sim2real:** build a simulator from real measurements, plan in it, execute in reality.
- **RaV (Render-and-Verify):** Render-in-the-Loop's inference check that rejects fragments with no visible effect or that repeat the previous one.
- **SBR (stroke-based rendering):** making an image from discrete strokes.
- **Set-of-Mark:** overlaying numbered marks on an image so a model can refer to regions by number.
- **Sitting:** in the claude-paint harness, one working session on a painting; a painting can span several.
- **SRCC / PLCC:** Spearman rank correlation and Pearson linear correlation between predicted and reference scores.
- **SSIM:** structural similarity between two images, up to 1.
- **VSF (Visual Self-Feedback):** Render-in-the-Loop's training scheme with rendered canvases interleaved between code fragments.
- **Underspecified problem:** Hertzmann's term for a task with many valid solutions that differ in high-level choices such as style.

## Not found / not accessible

**From the listed sources (sections 1–9)**

- EASEL: the supplementary material (full `brush_stroke` schema with ranges and defaults, renderer specification, semantic task specifications, metric weight sensitivity) is not in the arXiv PDF. The GitHub repository is empty. The Hugging Face page was not fetched.
- EASEL: which multimodal LLM scores the handwriting task; whether reconstruction episodes carry any turn history; the prompt text.
- SketchAgent: appendix B galleries and the collaborative-study numbers that appear only in figures.
- Render-in-the-Loop: the value of Kmax; backbone labels for the rows of Table 2.
- PaintCopilot: affiliations beyond the two captured; the demo site.
- FRIDA: the replanning batch size; numbers that appear only in figures (stroke-model error, sim-to-real error).
- IMPASTO: appendices A–D (hardware, color prediction, planner details, more examples).
- Learning to Paint, Paint Transformer, Stylized Neural Painting: read only in part, by section and keyword. Quantitative comparisons between them were not collected.
- Hertzmann 1998: the copy read is a 6-page lab PDF; a few pseudo-code lines and one footnote sentence were lost in conversion.
- Cross-cultural critique paper: rows of Table 4 (per-judge means) and Table 6 (per-model scores) lost their labels in conversion; appendices D–E not read.
- VULCA-Bench: appendices A–H; the per-model rows of the pilot table.
- PPaint: appendices read only by keyword. No test of order or position effects in model pairwise judging was found in the parts read.
- No figure in any PDF was viewed.

**From the web searches for (a)**

- Kaggle "Drawing with LLMs": the competition overview page returned only its title; the CEUR-WS paper PDF came back as unreadable binary. Metric details were seen only in search snippets [secondary] and are not confirmed.
- PainterBench: per-tool field schemas, observation image resolution, round cap, and some ablation numbers were not returned.
- Canvas Arena: exact tool schemas and the step cap used.
- AI Village: the 2025 retrospective fetched contains nothing on drawing; a p5.js item appeared only in a search snippet [secondary].
- Not located: a study of a computer-use agent painting in MS Paint, Photoshop, Procreate, Krita or Kid Pix; tldraw "make real" as a drawing loop; SGP-Bench, VGBench, LLM4SVG, OmniSVG, UniSVG, MMSVG (seen in search results only, not read).
- Simon Willison's 2026 "pelican watercolor" and "Quick Study" posts were read but describe one-shot generated programs with no model-in-the-loop viewing.

**From the web searches for (b) and (c)**

- Not fetched: SpatialVLM; CV-Bench; the original ScreenSpot paper; HPSv2, ImageReward and PickScore primary papers; TIFA; T2I-CompBench; GenAI-Arena; Q-Bench; UNIAA.
- Seen only in search results [secondary], ids not verified, not read: HueManity (arXiv:2506.03194), ColorBlindnessEval (arXiv:2509.19070), a color-vision-deficiency diagnosis paper (arXiv:2505.17461), MM-JudgeBias, Auto-Rubric as Reward (arXiv:2605.08354), VDiff-Bench, "Is Visual Prompting All You Need?" (arXiv:2608.21170), "Learning Native Reflection in Unified Models…" (arXiv:2609.35767).
- No source was found that directly measures vision-language models' judgments of absolute brightness, contrast or tonal value.
- No source was found that compares, on image or SVG generation, a same-model self-critic with a separate critic model while holding the rest of the loop fixed.

**About claude-paint / stillwet.art**

- No dedicated blog post, Reddit, Lobsters or social write-up by the project's author was found; only the site, the repository and one Hacker News thread.
- The site's about page, /experiments/ page and the easel guide were returned as summaries, not verbatim. Individual tool-set pages, painting pages and per-painting costs were not fetched.
- Local notes: painter and critic models for the loop and amnesia experiments are not stated in the files read; `notes/round5_plan.md` (named as the rubric's home), `notes/sketchbook.md` and the later-round folders were not read; no summary file for amnesia round 4 was found.
