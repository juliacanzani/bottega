# Plan

The build plan for Bottega's first scope, written as a brief for the agent
that builds it. Read this file and [DECISIONS.md](DECISIONS.md) in full before
starting. Decisions are cited here as D1, D2 and so on.

Written 2027-01-01. Milestones 1 to 4 are built.

## What Bottega is

A local studio where an AI agent paints a picture with simulated physical
media, through tools, inside a fixed budget of turns. A second agent
criticizes the result. Julia and Claude read what the critic and painter
report and improve the studio.

The goal is the same quality as
[claude-paint](https://github.com/aliceisjustplaying/claude-paint) or higher,
from a leaner, quicker system (D3). Nothing in claude-paint is taken as
gospel, and the engine is written from scratch (D4): do not copy its code.

## First scope

Oil paint on primed canvas, five brushes (D55, D59, D65), a handful of pigments (D17). Studio
mode only (append-only, D10). One painter harness. One critic.

Not in this plan: Factory mode, other media and supports, failure modes
beyond what milestone 5 names, pairwise comparison (D23), the browser viewer
(see Q4), and everything under "Maybe later" in DECISIONS.md. Build nothing
for them, but do not make choices that rule them out: the model in D34 to D36
and D38 is the shape everything must fit.

## How the pieces fit

```
painter harness ──MCP──> studio ──appends──> painting file (SVG)
                           │                       │
                           │ calls                 │ read by
                           ▼                       ▼
                         engine ──────────────> picture (PNG)
                           
runner: launches the harness, writes the run record
critic: sees only the picture, writes a defect list
```

- **Painting file.** An SVG with extended attributes (D9). It is the score:
  what was done, in document order (D27), with a paint-clock start time on
  each mark (D39). It holds what is needed to perform the painting and
  nothing else (D41). A plain SVG viewer shows it as the flat preview (D11).
- **Engine.** Performs the file into a picture. Deterministic on one machine
  for the same file, seed and engine version (D28). Physics is separate steps
  over shared state (D35), selected by tool, medium and surface configs (D36).
- **Light.** A viewing condition, not part of the painting (D46). A light
  config turns the performed surface into a picture. One standard light is
  used for every run (D47).
- **Studio.** An MCP server (D24). It owns the painting file, the turn budget
  and the paint clock. One call is one turn (D13).
- **Runner.** Launches a harness pointed at the studio and records the run
  (D25, D30, D32). It knows nothing about painting.
- **Critic.** A separate harness run that sees only the picture and lists
  defects, each marked craft or tool (D20). No scores.

## Constraints on the build

- Rust, with GPU rendering, able to run headless and in the browser (D15).
  The engine crate must compile for `wasm32-unknown-unknown` from milestone 1
  on, checked in CI, even though nothing uses that build yet. The engine does
  no file or network access itself.
- Runs use subscriptions or local models only. No paid API calls, in the
  product or in tests (D26).
- Local only (D1). No telemetry, no hosted services.
- US spelling in the repository. No local machine paths in any committed
  file.
- Every parameter with a physical meaning is stored in physical units
  (meters, pascals, seconds on the paint clock), so values from the research
  notes can be used directly.

## Working rules

- One pull request per milestone step, each gated on its stated checks. Julia
  reviews, edits, and you merge.
- Any change to how a picture looks goes to Julia as before-and-after images
  first.
- Report what was checked and what was not. If a check fails, say so with the
  output.
- When something here turns out wrong or undecided, do not settle it
  silently. Add it to "Open questions" below, use the stated default if there
  is one, and carry on. When Julia answers, record it in DECISIONS.md.
- Before starting subagents, say how many and ask which model (D18).
- Check facts about harnesses, crates and licenses against their current
  documentation, not from memory.
- The research notes are a neutral collection. Their tags say how far each
  claim was verified; most were not re-checked. Treat numbers from them as
  starting values to tune, not as truth.

## Suggested layout

A default, not a decision. Change it if the work shows a better shape, and
say so in the pull request.

| Crate | Holds |
|---|---|
| `bottega-score` | Reading, validating and appending to the painting file |
| `bottega-engine` | Shared state, the physics steps, the configs, the renderer |
| `bottega-studio` | The MCP server: tools, turn budget, paint clock |
| `bottega` | Command line: render a file, start a run, run the critic |

Configs (tools, media, surfaces) are data files, not code. Adding a pigment
or a brush should not need a recompile.

## Milestones

The order is decided (D44). Its point is that a painter loops on a crude
engine before the physics is refined: the largest unknown is whether an agent
can paint well at all (see `research/agent-loop.md` on the EASEL benchmark,
where the best agent scored 0.535 against 0.534 for a flat fill of the mean
color).

### 1. File format and renderer, one stroke

Build:
- The painting file format: header (support, medium, seed, engine version,
  constraints flag; D41, D42) and marks as SVG paths with extended attributes
  (tool, pigment load, pressure along the path, start time).
- A validator: well-formed, times never run backwards (D40), and in Studio
  mode a file may only grow at the end.
- A crude engine: state grids for the support height, paint height and
  pigment amounts; a stroke deposits paint along its path; a renderer lights
  the height field and turns pigment into color.
- `bottega render <file>` writing a PNG, headless.
- Lights as config files like the other three kinds (D46): the standard
  light and a raking light. `bottega render` takes a light by name and uses
  the standard one when none is given. Color and relief only; gloss may stay
  uniform until milestone 5 (D48).

Keep the physics crude on purpose. Contact is a stamped footprint, force is
deposit only, flow and setting do nothing yet.

Checks:
- A hand-written file with one stroke renders to a PNG that shows a stroke
  with visible relief.
- The same file renders to identical bytes twice on the same machine.
- The validator rejects a file with a time running backwards and a Studio
  file edited in the middle.
- The file opens in a browser as a recognizable flat preview.
- CI runs formatting, lints, tests and the wasm build of the engine.
- The same file under the standard light and the raking light gives two
  different pictures, each repeatable, and the painting file names neither.
- Render time for the test file is printed and recorded in the pull request.

Read first: `research/engines.md` (how ten engines structure this),
`research/fluid.md` (height-field paint layers, Kubelka–Munk, pigment
mixing), `research/surfaces.md` (canvas structure).

### 2. The studio

Build:
- An MCP server over stdio holding one painting.
- Tools, as a starting set: paint (append a passage of marks), look (the
  performed picture under the standard light, or another light by name; D47), preview (the flat picture of a draft passage, before
  appending; D11), probe (numbers about a region: paint thickness, wetness,
  color; D33), wait (move the paint clock forward; D40), note (a process
  note, optionally flagged as a tool problem; D21), finish.
- The budget: every call but a preview counts as a turn (D13, D56); every result carries the
  progress reminder and says the painter may finish at any time (D12, D31);
  the last few turns carry a warning; calls after the limit are refused and
  the painting is left as it stands (D14).
- The studio stamps mark times from the paint clock (D40).

As built:
- The painter works in millimeters and microliters. A stroke is a list of
  points the brush passes through, not curve control points, which models
  place badly. The studio converts to the file's units.
- The color and width of the flat preview are worked out from the pigments and
  the tool, so a painter cannot write a preview that disagrees with them.
- The probe reports thickness, cover and color. It says that wetness is not
  known, since nothing computes it until milestone 5.
- Pictures carry no ruler or grid. Each comes with its size in millimeters per
  pixel. Add a ruler only if milestone 3 shows marks landing in the wrong
  place.

Checks:
- A scripted MCP client makes calls up to the limit: each result carries the
  right turn count, the warning appears when it should, and the next call is
  refused without changing the file.
- A passage sent to paint appears at the end of the file with stamped times,
  and the file still validates.
- Nothing the client can send changes or removes an earlier mark.
- look returns the same picture as `bottega render` on the same file.

Read first: `research/agent-loop.md` (tool designs that worked and failed
elsewhere), `research/engines.md` (the four engines with agent interfaces).

### 3. The painter loop

Build:
- `bottega run`: takes a prompt, a turn limit and a harness name; starts the
  studio; launches the harness with the studio attached; waits; writes the
  run record.
- The run record (D30, D32, D41): run id, date, prompt, mode, turn limit,
  turns used, harness, model, compute time, and a pointer to the painting
  file. It repeats nothing the painting file holds.
- One harness adapter, for a harness that runs on Julia's subscription (Q1).
  The adapter is the only harness-specific code (D25).
- The painter's instructions, as a file in the repository.

As built:
- A run's folder is `runs/<date and time>/`, kept out of the repository. Beside
  the files the checks name, it holds the instructions as they were, a log of
  every call, and all the harness said.
- The instructions are two files handed over as one: `painter.md` on the studio,
  and Julia's handbook on painting, word for word. A run's `instructions.md`
  holds both as they were.
- The studio writes the log of calls. Turns used and how the run ended are read
  from it, so they are known even if the harness crashes.
- The painter gets the studio's tools and nothing else: no files, no shell, no
  settings, memory or instructions of whoever runs it. Claude Code still adds
  the account's email address and a few lines about the computer, which it
  offers no way to leave out.
- A stroke's points are the middle of the brush, so its paint reaches half a
  width past them, round ends included. Painters were not told this at first and
  drew scalloped edges; the tool and the instructions now say so. The studio's
  preview follows the pressure along a stroke, so its edges match the painting's.
- No painter in the first seven trials used the preview. It is now free (D56).
- The three runs (2027-01-01-135134, -135540 and -135542: Claude Opus 5.6, "A
  lemon and a blue cup on a windowsill, morning light", 40 turns) finished by
  themselves after 8 to 11 turns and about 105 strokes, in 3 to 4 minutes each,
  for 1 to 2% of a five-hour allowance. The first ran without the color advice,
  the others with it; it made no clear difference, since the first already had
  ultramarine in 77% of its strokes. To watch: the three share one composition
  and palette, tones do not blend, and the ridges of covered strokes show
  through everything laid over them.
- Two runs of an open prompt, "The feeling just before rain" (2027-01-01-144120
  before the small brush, -145032 with it), used 18 turns each and 269 and 315
  strokes. Both chose a field, a strip of pale yellow light under slate cloud,
  rain on the right, a washing line and one red accent, so the sameness is the
  model's as well as the subject's. The second used the small brush for half its
  strokes and filed two notes: no soft edges or blending, and no finer or
  pointed brush.
- No API key is passed on. A run stops itself when the subscription's allowance
  is used up, because Claude Code would go on at a cost (D26).

Checks:
- One command produces a run folder holding the painting file, the picture,
  the painter's notes and the run record, from a real harness run.
- The run ends cleanly in three cases: the painter finishes early, the
  painter hits the limit, the harness crashes.
- Three runs of the same prompt go to Julia as pictures. This is the first
  look at blind spot one; expect the pictures to be poor.

Read first: `research/agent-loop.md` in full.

### Side step: flow-field test paintings

Built. `bottega flow` turns noise fields into ordinary painting files. Three are
kept: `examples/flow-long.svg` (long curves of
close colors), `flow-short.svg` (short strokes, strong colors meeting) and
`flow-angular.svg` (directions in steps). The same seed gives the same file. It
is a tool for us and not part of the studio.

Perform all three before and after each milestone 5 change. On an Apple M4 they
take 7 to 14 seconds each at 1000 to 1500 strokes, much of it in the large
brush, so they also show what a change does to speed.

### Side step: a die for ideas

Built. `bottega run` rolls a twelve-sided die and tells the painter the number.
The painter lists twelve ideas and paints that one (D61). The number is kept in
`run.toml`.

The two rain paintings shared one idea. Nothing leaks between runs: the whole
first request, caught on its way out, holds only the instructions, the tools,
the prompt and what Claude Code adds. The idea is the model's habit. Claude Opus
5.6, asked six times each way for two sentences on what it would paint for "The
feeling just before rain":

| Asked to | What came back |
|---|---|
| Just paint it | A washing line 6 times, a lone woman 6 times |
| Think of five and avoid the obvious one | An emptied swimming pool 4 times |
| Start from a particular place and hour | An allotment 4 times |
| Use three random words | A washing line 6 times |
| List twelve and paint the die's number | Six different pictures |

Being told to be original moves a model to its next habit; only a choice made
outside it does more. With "A lemon and a blue cup on a windowsill, morning
light" the die gave five different pictures in six.

### Side step: hiding covered ridges

Built. The ridges of covered strokes showed through everything laid over them
like a weave. A brush now lays more paint in valleys and less on ridges, so a
thick coat hides what it covers and a thin one still shows it. A stroke's own
grooves, and its total volume of paint, are unchanged. It costs no measurable
time. It stands in for the force step of milestone 5, which will move paint that
is already on the canvas.

### 4. The critic

Build:
- `bottega critique <run>`: launches a harness that is given only the picture
  under the standard light (D47) and the prompt, and writes a defect list
  into the run folder. Each defect
  has a description, where it is, and a mark of craft or tool (D20). No
  numeric scores.
- The issue-extraction instructions (D22): a file of instructions run
  manually over a batch of runs. It reads defect lists and painter notes and
  writes dated entries that cite run ids. Julia and Claude accept or reject
  them.

As built:
- Each critique gets its own folder in the run, `critiques/<date and time>/`,
  with `critique.toml` (the list), the critic's instructions as they were and
  all the harness said. A run can be judged again without losing the first list.
- The picture is the run's own `painting.png`, shrunk to 1600 pixels and sent
  inside the message. The critic has no tools but the one that hands in its list,
  and the command stops if the harness says it has any other.
- The harness holds the critic to a form: a kind, a place in words, a box in
  percent of the picture and a description. There is no field for a score. A
  list that does not fit the form is refused.
- `instructions/critic.md` says what counts as craft and what as tool, and
  `instructions/issues.md` how to draw issues from a batch of runs. The entries
  go to `runs/issues.md`.
- Seven paintings from milestone 3 were judged by Claude Opus 5.6, each in about
  15 seconds, with 10 to 13 defects each. Two were judged twice. For one, the
  second list had 11 of the first one's 12 defects, with the same marks. For the
  other, the main defects came back, but three changed between craft and tool
  and about three were new. The boxes drawn over those two paintings land on what
  they describe.
- To watch: the critic finds about a dozen defects whatever the painting, so the
  length of a list says nothing about how good a picture is.
- The first batch gave 12 entries. The most widespread is the even grooves on
  every surface, found in all seven runs.

Checks:
- The critic's harness has no access to the painting file, the notes or the
  studio.
- The defect list parses and every defect carries a craft or tool mark.
- Extraction over the runs from milestone 3 produces entries that cite real
  run ids.

Read first: `research/agent-loop.md` (model judges of artwork; pairwise
against pointwise).

### Side step: a kit, a palette and dirty brushes

Designed, not built. It carries out D67 to D71. Questions 15 to 20 below are open,
and the defaults there are what gets built unless Julia says otherwise.

**What the painter sees.** One new call to start with, one new tool, and small
changes to paint. Everything else stays.

| Call | Change |
|---|---|
| `choose_tubes` | New. `{"tubes": ["titanium-white", "ultramarine", …]}`. Painting and previewing wait until it has been called. |
| `paint`, `preview` | `tool` names one brush of the kit, such as `small-round-hog 2`. An optional `mixes` names recipes. |
| `clean` | New. `{"brushes": ["small-round-hog 2", "flat-hog 1"]}` |

**Named mixes.** A passage may define mixes, and a mix's name then works wherever
a pigment's does, in strokes and in other mixes:

```json
{ "mixes": { "sky": { "titanium-white": 6, "ultramarine": 1 },
             "sky-light": { "sky": 1, "titanium-white": 1 } },
  "passage": [{ "tool": "large-round-hog 1", "pigments": { "sky-light": 1 }, … }] }
```

Parts are by volume and a named mix counts as one paint, so `sky-light` is half
sky and half white. Painted passages keep their mixes for later calls; previewed
ones do not. A name can be given a new recipe, which changes nothing already
painted, and may not be a pigment's. There is no separate tool for it, so saving
a color costs no turn.

**What stays on a brush.** Two rules:

- Loading the color the brush already holds tops it up. What was on it stays.
- Loading another color first sheds the old paint down to a remnant, as a painter
  wipes off most of it on the rim of the palette. The rest of the load is new.

Every stroke still starts with the load the painter asked for, so its thickness
and length are as today. Only the color differs. The remnant leaves as paint is
used and replaced, so a tint fades over several strokes by itself.

The first rule alone would not work. In the last five runs the middle stroke used
only 8 to 20% of its paint. If all the rest stayed, a new color would hardly show.

The remnant is the one made-up number. The research notes describe brushes that
carry old paint (`research/brush.md`, 7.1, 8.3 and 8.4) but none gives a measured
amount; the nearest is a painting program that refills its brush by 5% per stamp.
Default, by eye: a remnant of 5% of the brush's full load (0.1 mm thick over its
width and release length), as a value in each tool's config.

Small amounts matter a great deal, because dark pigments are strong:

| On the brush | Loaded next | Clean | 1% left | 2% | 5% | 10% |
|---|---|---|---|---|---|---|
| Ultramarine | White | `#f8f3e1` | `#bfdbe1` | `#abcee0` | `#8bb7df` | `#71a0dc` |
| Ultramarine and umber, 1:1 | Cream (12 white, 1 ochre) | `#ebca9a` | `#cac398` | `#b9bd96` | `#9dad92` | `#839b8a` |
| White | Ultramarine and umber, 1:1 | `#302814` | `#312917` | `#312a19` | `#322d20` | `#34312a` |

So going from light to dark is nearly free and dark to light is not, which is
what real brushes teach.

Five past runs replayed on paper with these rules, never cleaning. A stroke counts
as visibly off when its color moves by more than 10 units in CIELAB:

| Remnant | Strokes visibly off, one brush of each kind | With the default kit, always using the best brush |
|---|---|---|
| 2% | 0 to 7% | 0 to 4% |
| 5% | 0 to 14% | 0 to 9% |
| 10% | 2 to 22% | 2 to 16% |

The first column is a painter who pays no attention, as those five had no reason
to. The second is one who picks the best brush every time but never cleans.

**Where the line is.** Carry-over from the brush's own last load comes now: it
needs only what is on the brush. Picking paint up from the canvas needs wet paint
and waits for the force step of milestone 5. That step adds to the same record of
what a brush holds, so nothing here is thrown away.

**Seeing the brushes.** Results of paint, preview, clean and choose_tubes end with
one line on the brushes that are not clean, and say nothing of the others:

> On the brushes: large-round-hog 1: sky. small-round-hog 2: cream, 3% from before.

A preview draws each stroke in the color it will really have, working forward from
the brushes as they are, and names the strokes that are visibly off:

> passage[2] on small-round-hog 2 starts tinted: #9dad92, not the #ebca9a you mixed.

Once milestone 5 lets brushes pick paint up, a flat preview can only show the
carry-over and will have to say so.

**Cleaning takes time**, one minute of paint time for each brush, by eye. It means
nothing until paint dries. The file records when it starts.

**Where things are kept** (D41):

- In the painting file: which brush made each mark, and each cleaning. The engine
  works out the tints from those, so a stroke's recipe stays what the painter asked
  for, and D28 holds. See "Planned" in [docs/painting-file.md](docs/painting-file.md).
- In the run record: the kit and the tubes chosen. The suggestion was to put tubes
  and mixes in the file. They are not needed to perform it, since each mark already
  spells out its recipe in pigments.
- In the log of calls: named mixes, so that we can study how painters use them.

**The kit** is a file in `kits/`, chosen with `bottega run --kit`: the brushes and
how many, the tubes on offer, and how many of them may be chosen. It is not a config
in the sense of D51, since no picture depends on it. A generated palette becomes a
kit with its own tubes.

**With constraints off** brushes are always clean and come one of each kind, all
tubes are there, `choose_tubes` and `clean` are not offered, and marks carry no
brush number. The same calls give the same file and picture as today. The runner
gets the flag too; today only `bottega studio` has it.

**Engine version.** Existing files have no brush numbers, and a mark without one is
made with a clean brush, as now. So every old painting looks the same and this is
a patch version (D52). Changing the remnant later is a minor one.

**Order.** One pull request each:

1. Named mixes. Useful alone, and touches neither the file nor the engine.
   Checks: mixes of mixes come to the right parts; a circle of names, an unknown
   name and a pigment's name are refused; the file holds only pigments.
2. Brush numbers, cleaning and carry-over in the file and the engine. Checks: old
   files perform byte for byte as before; a stroke after a cleaning matches one
   from a new brush; a stroke after another color has the tint worked out by hand;
   a tint fades with use; volume of paint is unchanged. Julia gets one painting
   with and without carry-over, at remnants of 2, 5 and 10%.
3. Kits, the clean tool, the brush line and the tinted preview. Checks: the
   preview's colors match the performed ones; one call cleans several brushes for
   one turn; with constraints off the same calls give the same file as today.
4. Choosing tubes, and the painter's instructions for all of this. Checks: a tube
   not chosen is refused; the run record holds the kit and the tubes.
5. A trial: one prompt, without a die, two runs with constraints on and two with
   them off, by the same model, and one with them on by a weaker model. The critic
   judges all five. Julia gets the pictures, how many turns went on cleaning, and
   how often a color came out other than meant.

What could go wrong: painters may spend turns on cleaning that they need for
painting, or paint around the rule by using each brush for one color only. The
trial is there to show it. Strokes wholly off the canvas will be refused, since
they would be a free way to wipe a brush.

### 5. Physics refinement

Replace the crude steps with the first-scope material model (D43). One pull
request per step, each with before-and-after pictures of the same painting
files, since the score does not change when the engine does.

| Step | Build | Read first |
|---|---|---|
| Contact | The brush footprint from a deformation table (D16), by pressure, tilt and direction. No measured bristle stiffness was found, so the first table is authored by hand and tuned by eye. | `research/brush.md` |
| Force | Two-way transfer: the brush deposits, picks up and plows paint, so color mixes on the canvas and on the brush. | `research/brush.md` (pickup maps), `research/fluid.md` |
| Flow | A thresholded leveling pass. Paint moves only where local stress exceeds its yield stress. Yield stress comes from the medium config: pigment, and the ratio of pigment to oil. | `research/yield-stress-and-leveling.md`, `research/pigment-and-liquid.md` |
| Setting | Each mark moves from wet to tacky to touch-dry on the paint clock, by thickness and oil content. Wet paint mixes, tacky paint drags, dry paint is painted over. | `research/pigment-and-liquid.md`, `research/deformation-and-failure.md` (time constraints) |

Wicking stays off for primed canvas.

The canvas state has to change first. Today each new mark flattens everything
beneath it to one color and one height, no cell knows its wetness, age or oil,
and the engine ignores a mark's start time. Force and setting need all of
these, so the first pull request of this milestone replaces the cell's
contents with layers that keep their pigments, oil and time laid. Code outside
the engine uses only `thickness` and `color` of a cell, so it can stay.

Gloss follows the setting step (D48): how much a cell mirrors light depends
on its wetness and oil content, so wet paint shines and dry or oil-poor paint
goes matte. Read first: `research/fluid.md` (specular models used with
Kubelka–Munk; linseed oil reflects about 4% head-on).

Checks:
- Flow: a ridge of the size measured on a Van Gogh (85 µm deep, 0.6 mm
  spacing, in a 100 µm layer) holds when the paint's yield stress is well
  above 120 Pa and levels when it is well below 7 Pa.
- Flow: total paint volume is unchanged by leveling.
- Setting: a stroke over wet paint mixes with it; the same stroke after a
  long wait does not.
- Force: a clean brush dragged through wet paint comes out carrying that
  paint's pigment.
- Every step: determinism still holds, and time per look is reported against
  milestone 1.
- The probe reports wetness and thickness that match the engine's state.
- Gloss: a fresh stroke beside a dry one of the same paint is visibly
  shinier under the standard light, and the difference fades as it dries.

The flow step has no published precedent for thick paint on a canvas height
field. It is new work and will need tuning by eye; plan for several rounds
with Julia.

After milestone 5, repeat the three prompts from milestone 3 and send Julia
both sets side by side.

## Open questions

Numbered. Each has a default the build may proceed on. An answered question
keeps its number and points at its decision.

1. **Which harness first?** Answered: D54.
2. **Physical size and resolution of the canvas.** Answered: D49. Measured at
   milestone 1 on an Apple M4, for a 400 by 300 mm canvas with 500 short
   strokes:

   | Cell | Picture | Performing | Lighting | Whole command | Memory |
   |---|---|---|---|---|---|
   | 0.2 mm | 2000 × 1500 | 1.6 s | 0.05 s | 2.3 s | 0.3 GB |
   | 0.15 mm | 2667 × 2000 | 2.8 s | 0.07 s | 4.0 s | 0.5 GB |
   | 0.1 mm | 4000 × 3000 | 6.3 s | 0.2 s | 9.2 s | 1.1 GB |
   | 0.075 mm | 5333 × 4000 | 10.7 s | 0.3 s | 15.1 s | 1.9 GB |
3. **Simulation on the processor or the graphics card?** D15 settles GPU
   rendering, not where the physics steps run. Default: physics on the
   processor first, since it makes D28 simple; move a step to the graphics
   card only when its measured time calls for it.
4. **When does the browser viewer arrive?** D15 requires that the engine can
   run there; no milestone builds it. Default: after milestone 5; until then
   Julia looks at PNGs and the flat SVG.
5. **Do notes cost a turn?** D13 says every call does. Default: yes. Revisit
   if painters stop writing notes to save turns.
6. **Pigment mixing model.** Options are recorded in `research/fluid.md`.
   Default: the simplest one that makes blue and yellow give green, with its
   license checked before use. Milestone 1 uses Kubelka–Munk in three bands
   (red, green, blue), written from the published equations, with pigment
   values first set by eye. No outside code. Pigment data is CC BY-NC 4.0 since 0.4.0.
   Still open: three bands or more. One engine in `research/engines.md`
   uses 12 wavelength bands. Default: stay at three until a picture shows a
   color fault that more bands would fix.
   Since engine 0.4.0 the pigments are fitted to measured oils
   (`research/color-mixing.md`, section 3). Three bands match mixes with white
   closely, except phthalo blue and cadmium yellow, whose colors lie outside
   sRGB. Mixes between colors have no measurements to hold them against.
7. **How the painter sees the picture.** Size and format of what look
   returns. Lights are settled (D46, D47): the standard light by default,
   raking light on request. Default, built in milestone 2: one PNG with its
   longest side at 1200 pixels (about 2 MB for a busy canvas), and a close look
   at any region, never enlarged past one pixel per cell. Confirmed in milestone
   3: Claude Code passes these pictures to the painter as they are.
8. **Pressure has no physical unit.** The plan asks for physical units, but no
   measured bristle stiffness was found, so a force in newtons would be made
   up. Default: pressure is a fraction of the tool's full working pressure.
9. **Are configs part of the engine version?** Answered: D51.
10. **How big is the one brush?** Answered: D50, then D55 and D59.
11. **What does each part of the engine version mean?** Answered: D52.
12. **Should the standard light lift the darks?** Answered: D53.
13. **How much does fresh paint hide the ridges beneath it?** Answered: D58.
14. **Where do accepted issues live?** The entries describe runs, and runs stay
   out of the public repository (D64). Default: all of them stay in
   `runs/issues.md`, and an accepted one is acted on through this plan.
15. **Is the palette finite?** Filling it could mean squeezing out set amounts that
   run out, or only picking tubes. Default: only picking. The file already holds
   how much paint each stroke took, so amounts can be added later.
16. **Does choosing tubes cost a turn, and how many may be chosen?** Default: it is
   the first call, costs a turn like any other (D13), and the kit sets the limit,
   at six with white counted. The last five runs used 8 to 10 of the ten. One
   teacher in `research/color-and-palettes.md` likes 6 to 9, and a paint maker
   reportedly says five or six teach more than a large set.
17. **Can the painter add a tube later?** Default: yes, by calling choose_tubes
   again for a turn, as long as the limit is not passed. None can be put back.
18. **What is in the starting kit?** Default: 4 small rounds, 3 middle rounds, 2
   large rounds, 2 flats and 2 hairlines. Small brushes need the most, since they
   carried 16 to 38 different mixes in the last four runs.
19. **How much old paint stays on a brush given a new color?** Default: 5% of a full
   load, by eye, settled when Julia has seen step 2's pictures.
20. **Do runs with constraints off get named mixes?** They are a help and not a
   constraint, and leaving them out would make the two kinds of run differ in two
   ways at once. Default: yes, as an option that changes nothing when unused.

## Maybe later

Kept in DECISIONS.md under the same heading.
