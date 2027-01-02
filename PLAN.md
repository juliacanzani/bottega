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

Graphite and then watercolor come after oil (D109, milestone 6).

Not in this plan: Factory mode, media and supports beyond those, failure modes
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

Built, and tried in five runs. It carries out D67 to D73, D76 and D77.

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
a color costs no turn. A mix made from another keeps what it was made of when the
other is given a new recipe, and none may be made from itself.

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
The remnant is 2% of the brush's full load (0.1 mm thick over its width and release
length), chosen by eye from pictures (D76), as a value in each tool's config.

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

> passage[2] starts tinted by what was on small-round-hog 2: #b9bd96, not the #ebca9a you mixed.

A preview draws the draft over the canvas as it has become, in flat color without
light or relief (D100). It does not show the paint other brushes pick up, and says so.
A soft brush without paint works the preview as the engine works the canvas, only more
coarsely (D125). The preview knows how much wet paint lies at each place, not only its
color. The brush has 48 parts with paint of their own, and wherever it is pressed down
each part picks some up and lets go of some. It starts with what is on it already and
keeps what it carries from one stroke to the next. So a thin line of thick paint spreads
into an opaque band, as it will on the canvas. Missing are streaks, and thick paint
pushed aside: one straight pass over a thick line spreads it wider than the preview
shows.

**Cleaning takes time**, one minute of paint time for each brush, by eye. It means
nothing until paint dries. The file records when it starts.

**Where things are kept** (D41):

- In the painting file: which brush made each mark, and each cleaning. The engine
  works out the tints from those, so a stroke's recipe stays what the painter asked
  for, and D28 holds. See "Brushes that stay dirty" in [docs/painting-file.md](docs/painting-file.md).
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
brush number. The same calls give the same file and picture as today. Both
`bottega studio` and `bottega run` take `--no-constraints`.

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
trial is there to show it. Strokes wholly off the canvas are refused, since
they would be a free way to wipe a brush.

**The trial.** "A lemon and a blue cup on a windowsill, morning light", no die, 40
turns, engine 0.5.1:

| Run (2027-01-01-) | Constraints | Painter | Turns | Of those, tubes and cleaning | Strokes | Strokes visibly off |
|---|---|---|---|---|---|---|
| 170651 | on | Claude Opus 5.6 | 20 | 6 | 237 | 0 |
| 170654 | on | Claude Opus 5.6 | 17 | 3 | 234 | 0 |
| 170652 | off | Claude Opus 5.6 | 13 | | 221 | |
| 170656 | off | Claude Opus 5.6 | 15 | | 226 | |
| 170658 | on | Claude Haiku 5.5 | 19 | 1 | 50 | 0 |

- No color came out visibly other than meant, and no preview had to warn of one.
  The painters planned around the rule: Opus cleaned several brushes at once, and
  Haiku spread its colors over ten brushes and never cleaned.
- No turn limit was near, so cleaning took nothing from the painting. It would at a
  tighter limit.
- The critic found 11 and 12 defects with constraints on, 13 and 11 with them off,
  and no defect of color in any. With two runs of each, no difference in the pictures
  can be told.
- The four by Opus again share one picture, down to the lemon at the left of the mug.
- All five painters left notes, and all five asked for the same thing: soft edges, or
  blending on the canvas. That is the force step of milestone 5.

### Side step: what painters need before the physics

Seeing mixes, the ways of looking and the first facts are built; the rest is
designed. It comes from two sources: the stillwet experiments
(`research/stillwet-experiments-and-materials.md`) and an outside test of Bottega,
24 runs by four models on engine 0.4, in a harness where painters had a shell.
Questions 21 to 27 below belong to it.

**Seeing a mix before painting with it.** Painters in the outside test were
surprised by their mixes after painting: darker and stronger than expected, or green
where a sky was meant. One painter of our trial found its pale blues far too strong, and
caught it in a preview. Preview shows a mix only as it looks when thick, and only
inside a passage. The `mix` call shows up to twelve recipes as swatches,
each thick and thin over a light and a dark ground, with its color in numbers:

```json
{ "mixes": { "sky": { "titanium-white": 6, "ultramarine": 1 }, "deep-sky": { … } } }
```

It paints nothing and keeps no names, as with preview. Thin is 5 µm, as a nearly
empty brush leaves, and the optics that paint the canvas work it out. With a kit
it shows clean mixes of the painter's own tubes; the preview still tells what a dirty
brush does to them.

**Notes.** No painter called note in the outside test. Our own painters do: each of
the last nine runs that finished left one or two. So the wording works here, and the other harness is the likelier cause. See question 22.

**Ways of looking.** `look` takes `"as": "grays"` (the picture without color, to
judge lights against darks) or `"as": "squint"` (blurred, to judge the large
masses). Both are made from the picture `look` already has. Mirror and comparing with
an earlier look wait until these two turn out to be used.

**Uneven mixes.** Every load of one recipe is now exactly the same color. Stillwet
varies each load by about 6%. Here the amount would be a value in the tool's config,
drawn from the seed and the mark's place in the file, so a picture still repeats
(D28). It changes every picture, so it is a minor engine version, and Julia sees one
painting with and without it first.

**What paint does here.** A short list of facts in `instructions/painter.md`, each
checked against the engine before it goes in, with no advice and no subjects. The
first three:

- Ridges of an underlayer show through thin paint laid over them, and less through
  thick.
- Paint thinner than about 0.05 mm shows what is beneath it. White over ultramarine is
  `#dbdad4` at 0.02 mm and `#edece0` at 0.05 mm.
- The standard light barely changes a color. Thick titanium white measures `#f8f3e1`
  before the light and `#f6f2e0` under it.

The third answers a report that whites look muted. The light is not at fault: the
paint is a warm white, and thin coats of it show the ground.

**How painters make strokes.** In the outside test painters had a shell, and the model
that wrote small programs to generate its strokes made the most paint-like pictures
and was the quickest and cheapest. Averages for a painting, with four runs by hand
from our kit trial below:

| Painter | Time | Cost at list prices | Tokens, cache included | Strokes | Strokes for a dollar |
|---|---|---|---|---|---|
| GPT-6.3 Astra, with programs | 3 min 49 s | $0.83 | 773,000 | 2,178 | 2,600 |
| Gemini Neon | 16 min 1 s | $3.63 | 7,050,000 | 1,275 | 350 |
| Claude Fable 5.2 | 10 min 13 s | $4.65 | 4,280,000 | 1,128 | 240 |
| Grok 4.7 | 8 min 30 s | not known | not known | 258 | not known |
| Claude Opus 5.6, ours, by hand | 5 min 58 s | $1.52 | 617,000 | 230 | 150 |

Models, prompts, harness and engine version all differ, so how much is due to the
programs is not known. Most of our tokens are the conversation read again at each
step, so the number of steps counts as well as the length of a call. Our painters
have only the studio and write every stroke by hand.

| Way | What it takes | What it risks |
|---|---|---|
| By hand, as now | Nothing | Few strokes for the tokens, so sparse surfaces |
| Generated passages: fill this area with strokes along these directions | An area and a few settings in place of a list of strokes, built from what `bottega flow` does | The method's hand shows in every picture, and looks digital |
| A small language inside `paint`, with loops, arithmetic and seeded chance | A sandboxed interpreter with limits on time and strokes, its manual in the instructions, and errors a painter can act on | Patterns that are too regular; weaker models may write it badly |

Generated passages are tried first (D80), and built (D108), in
`crates/studio/src/fill.rs`. In a passage, a group gives a `fill` in place of `strokes`:

```json
{ "tool": "round-hog 2", "pigments": { "sky": 1 }, "load": 120,
  "fill": { "area": [[0, 0], [400, 0], [400, 140], [0, 160]],
            "directions": [{ "at": [0, 80], "angle": 10 }, { "at": [400, 80], "angle": -20 }],
            "spacing": 8, "length": 60, "pressure": [0.9, 0.4] } }
```

One direction gives hatching, and a second group at another angle crosses it. Several
give a field that turns between them. Spacing, length and angle vary a little from
stroke to stroke, by the seed. The preview shows the strokes before they are painted,
and the file holds them like any others, so the engine does not change.

- **How:** lines are traced through the area side by side, then cut into strokes that are
  painted in no order. This spaces them more evenly than the scattered starts of `bottega flow`.
- **Paint keeps to the area,** since the middle of the brush keeps half its width from the outline, less
  a hair so that areas which share a border meet.
  Where strokes run nearly along an edge, the nearest ones follow it, as when cutting in. Hatching just
  stops there. Edges still come out a little ragged, and corners round. With `"edge": true`, strokes run
  around the area first and give a clean outline (D113).
- **Round shapes:** with `"curved": true` the outline bends through its points like a stroke, and a point
  given twice stays sharp (D128). Petals came out with corners before.
- **Broken color:** `paints` takes the place of the group's `pigments` and lists several. Each stroke takes
  one by chance (D113). One brush paints them all, so each picks up a little of the last.
- **Loose and clumped:** a painter found that short strokes came out in rows "like kernels". `loose`,
  from 0 to 1, lets each stroke stray in angle, length, place and pressure. `clumps` gathers strokes into
  tufts about that far apart, each leaning to one of the `paints` and some tighter than others. Both are
  by eye, and both are off unless asked for, since hatching should be even (D117).
- **Past the border:** an area may reach beyond the canvas. Strokes wholly outside are left out.
- **The same group gives the same strokes,** so a preview holds. Changing anything in it changes them.
- **Limit:** 400 strokes for each fill. A sheet of about 230 strokes took 9 s to paint; large brushes and oily paint take longer.

Before `fill` came a smaller one, built (D92): circles along a line, for blending. A
stroke takes `circles`, how wide they are in millimeters, and its points are then the
line. The studio draws them a quarter of the brush's width apart (D97). By hand, two passes along an
edge took about eight points for every 9 mm.

To judge it: the same prompt by the same model with and without `fill`, side by side
for Julia, with the critic's list, the tokens with cache included, and the number of steps. A small language is worth building only if
painters want passages that this cannot make.

Judged once, one run each, so these say little about `fill` itself (lemon and blue cup, Opus 5.6, 40 turns):

| | With `fill` | Without |
|---|---|---|
| Tokens, with cache | 2.08 million | 1.24 million |
| Tokens written | 45,786 | 36,433 |
| Steps | 32 | 22 |
| List price | $2.21 | $1.68 |
| Critic's list, craft and tool | 9 and 2 | 9 and 1 |

The painter tried `fill` first for the sky, hills, sill and wall, saw bare wedges along their edges in the
preview, and did those by hand. It kept `fill` for small shapes. With the wedges fixed, a second painter
with `fill` took 0.82 million tokens, 30,565 written, 18 steps and $1.26, and the critic listed 10 and 2. It
used `fill` for cast shadows and smaller shapes. That is cheaper than by hand, still from one run each.
Its notes led to `edge` and to borders that meet.

**What a painting costs.** In the kit trial, strokes by hand took:

| Run (2027-01-01-) | Tokens written | Strokes | Written in calls, characters | Of those, strokes sent before, unchanged |
|---|---|---|---|---|
| 170651 | 49,182 | 237 | 71,120 | 23% |
| 170654 | 40,027 | 234 | 57,327 | 26% |
| 170652 | 35,465 | 221 | 48,352 | 23% |
| 170656 | 46,442 | 226 | 67,010 | 25% |

So there are two savings. Generated passages replace a list of strokes, about 300
characters each, with one area. And a painter wrote a passage out to preview it and
again to paint it, often with one group changed.

The second is built (D81). `{"previewed": [0, 1, 3]}` in place of a group takes those
groups from the last preview, with its mixes, even if that preview failed. Replayed on
paper, whole groups and mixes sent again were 23 to 34% of what those four runs wrote
in calls. The run record now holds the steps, the tokens and their list price.

**Picking up a run that died.** Not possible today. The painting file holds everything
up to the last call, but the studio refuses a file that exists, and the clock, the
turns used, named mixes and chosen tubes are not read back. The log holds the last
three and the file nearly gives the first. It waits until a run is lost: they take
minutes, so starting again is cheap.

**Plain answers.** Checked: every failed call starts with "… did nothing:" and the
reason, and a painted one with "Painted". A preview starts with "Flat preview" and
says that nothing was painted. A failed call that should have brought a picture says
that there is none.

**Order** (D78), one pull request each: seeing mixes, and the two ways of looking
with the facts, both built; then milestone 5 up to its force step, since every painter of the trial
asked for blending; then generated passages and uneven mixes.

### 5. Physics refinement

Replace the crude steps with the first-scope material model (D43). One pull
request per step, each with before-and-after pictures of the same painting
files, since the score does not change when the engine does.

| Step | Build | Read first |
|---|---|---|
| Contact | The brush footprint from a deformation table (D16), by pressure, tilt and direction. No measured bristle stiffness was found, so the first table is authored by hand and tuned by eye. | `research/brush.md` |
| Force | Two-way transfer: the brush deposits, picks up and plows paint, so color mixes on the canvas and on the brush. | `research/brush.md` (pickup maps), `research/fluid.md` |
| Flow | Comes before `fill` (D101). A brush pushes wet paint along as it passes: built (D102), with furrows and ridges at its sides (D105). Wet paint then levels where it is too soft to hold its shape: built (D104). How much it bears comes from its pigments and from added oil (D106). | `research/yield-stress-and-leveling.md`, `research/pigment-and-liquid.md` |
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

#### How the brush holds its hairs

A design for the contact and force steps together, after an outside test compared
our marks with filmed ones. It found that our outlines are too regular, that hairs
never separate, that nothing is picked up from the canvas, and that light pressure
hardly narrows a brush. Pickup and the bundles are built (steps 1 to 3 below).

**The unit is a bundle:** a group of hairs that moves, touches and holds paint as
one. A brush has about 32 to start with. The prototype already
divides the brush into 32 even strips across the path, each carrying its own paint.
Bundles replace the strips and, in the end, the grooves: a groove is the gap between two bundles.

As built, the tips of the hairs also differ in length, so ends are ragged and sides
waver, and hairs that barely touch or are short of paint skip the hollows of the
surface. These were set by eye beside three of the filmed strokes in
`research/stroke-reference` (21-21, 21-22 and 22-02).

Small brushes have fewer bundles, and the grooves stay as the hairs within
them. One thing is simpler than designed: paint a brush was loaded with is shared
out among its bundles again at each mark, and only what it lifts stays with its bundle.
Width follows the square root of pressure for round brushes since 0.9.0 (D95).

| What a bundle has | Changes | Where it comes from |
|---|---|---|
| Place on the brush, width, reach (how far its hairs extend) | never, not even between paintings (D85) | the brush's kind and number |
| How it gathers with its neighbors | each time the brush is loaded | the painting's seed, the brush, and how many marks it has made |
| Paint: volume and pigments | as it lays and picks up | kept on the brush from mark to mark |
| Contact: whether it touches, and how widely | along the stroke | pressure, tilt, its reach and the surface beneath |
| Bend | along the stroke | lags behind pressure as the brush lifts |

- **Rotation.** A round is turned in the hand each time it is loaded, so the next mark
  meets the same bundles from another side. A flat shows one of its two faces. Both are
  drawn from the painting's seed. A brush used again as it is stays as it was held, also
  when the stroke goes back the other way (D98).
- **Hairs rub and stray.** As a brush drags, bundles side by side trade lifted paint, and
  hairs stray sideways a little. So a brush run along an edge between two wet colors
  softens it, more with each pass and in streaks (D98). How much is set by eye.
  Paint stays with its bundle, so a brush can be dirty on one side.
- **Lines come from travel.** A brush set down and lifted straight up leaves the uneven
  print of its tip, with no lines across it, as Julia saw that our dabs have. So a
  bundle has a place along the tip as well as across it, and draws a line only as the
  brush moves.
- **Splitting.** As pressure falls each bundle leaves the surface at its own moment,
  and each runs out of its own paint. Wisps then open near the lift, not in a loaded
  body. A single cutoff on remaining paint broke up strokes that should stay solid.
- **Pressure is how deep the brush is pressed,** from 0 to 1. On about 200 real
  brushes the stained area grows in a straight line with depth, whatever the size
  (`research/brush.md`, 8.7). If a round's contact stays round, its width then grows
  with the square root of pressure: 10% of full width at 1% pressure, where ours has
  31%. A flat keeps its width and gets a longer contact.
- **Paint given up follows the width of the track.** A flat drawn edge-on leaves a
  narrow line and lasts longer. A dab lays the same at any angle.
- **Tilt** makes the contact smaller and moves it toward one edge. Pulling trails the
  hairs; pushing splays them.
- **Numbers.** The same measurements give a stiffness that hardly depends on size,
  203 ± 114 N/m pressing and 27 ± 15 N/m lifting. They do not separate kinds of
  hair, so nothing here assumes that hog is stiffer than sable. The gap between
  pressing and lifting supports a bend that lags, but not how long it lags. That,
  the spread in reach and the gathering are set by eye.

**What goes in the painting file.** Only what the painter chooses. Everything else
follows from the brush, the seed and the order of the marks, so a painting replays the same.

| Attribute | Meaning | Without it |
|---|---|---|
| `b:angle` | The way the edge of a flat lies on the canvas, in degrees, as stops like `b:pressure` (D120). | Across the path (D65) |
| `b:tilt` and `b:lean` | How far the handle leans from upright, and which way on the canvas, in degrees, as stops. Leaning the way it goes pulls, and against it pushes (D119). | Upright |

The way it leans is measured from the canvas, since a hand keeps its lean while it hatches back and forth or
goes around a curve. Older files have none of these and can still be performed.

**What is on a tool** is today a record of paint alone. It becomes the tool's
condition: what is on it, and its shape. A brush's shape does not change during a run.
The point of a pencil will, and sharpening then fits beside cleaning.

These two come next, ahead of raised edges and the rest of setting (Julia). Pencils need a lean too, to
shade with the side of the lead, so the file has them for both (D123).

**How a held brush touches,** built in `contact.rs`. The contact is an ellipse, or a rectangle for a flat, which
may be turned against the path. Its bundles share its width across the path, and it gives up paint by that width.

- Leaning lays the hairs on their side: up to 0.35 of their length each way, and no more than 1.5 times the
  brush's width, by the square of the sine of the tilt. Across that a round narrows to 0.7.
- A flat leaned toward its face gets a longer contact, and leaned along its edge stands on a corner, at 0.35 of its width.
- Trailing hairs run up to half smoother and pushed ones up to half rougher.
- **By eye:** all of these numbers. No measurement of a leaning brush was found.
- **Left:** hairs on their side should skim the tops of the weave and ridges more than they do. That is step 5 below.

**Order.** Pickup goes before flow, as the table above already has it, and before the
contact step too. Every painter of the trial asked for blending, a prototype shows
that it works with the brush as it is, and the bundles need the same record of paint
across the brush. Each is a pull request with pictures for Julia first:

1. Layers that keep their pigments and the time they were laid. No picture changes.
2. Pickup: brushes lift wet paint, carry it strip by strip and lay it down. Paint
   dries by the clock. Paint left on the brush stays there for its next mark. An
   empty brush can blend, and gets dirty from what it lifts (D84).
3. Bundles: uneven strips with their own reach, contact and paint, and rotation.
4. `b:angle`, `b:tilt` and `b:lean`: the engine performs them. The studio offers them for a group of strokes (D122), previews the outline the held brush
   sweeps, and the painter's instructions tell when to use them. Pencils lean too, see milestone 6.
5. Bend that lags on lifting, and light strokes that skim the tops of ridges.

Generated strokes (D80) come after step 3. Flow, the rest of setting, and gloss follow.

Checks, beyond those below:
- Pickup: a brush drawn across a wet stripe, half red and half blue, leaves two separate trails.
  One that misses the stripe, or crosses a dry one, carries nothing.
- Pickup: each pigment's volume, on brush and canvas together, stays the same apart from
  paint lost over the edge. Shorter steps along the path do not lift more.
- Pickup: the same pass carries less over setting paint than over wet, and none over dry.
- Bundles: a dab has no lines across it, and they appear as the brush travels.
- Bundles: a dense, loaded short stroke stays solid while a longer one splits near its
  lift. Judged by where it splits, not by how much.
- Every picture is judged in three views: lit, flat color and thickness. A change of light
  alone moved one measure of the edge tenfold.

Checks:
- Flow: a ridge of the size measured on a Van Gogh (85 µm deep, 0.6 mm
  spacing, in a 100 µm layer) holds when the paint's yield stress is well
  above 120 Pa and levels when it is well below 7 Pa.
- Flow: total paint volume is unchanged by leveling.
- Grooves (D74, D75): the same painting before and after the force and flow steps, for
  Julia to judge. The critic found the grooves too even in every run so far. If
  they still are, the cause left is the contact step, which sets
  the spacing and depth of the grooves.
- Setting: a stroke over wet paint mixes with it; the same stroke after a
  long wait does not.
- Force: a clean brush dragged through wet paint comes out carrying that
  paint's pigment.
- Every step: determinism still holds, and time per look is reported against
  milestone 1.
- The probe reports wetness and thickness that match the engine's state.
- Gloss: a fresh stroke beside a dry one of the same paint is visibly
  shinier under the standard light, and the difference fades as it dries.

From stillwet, as starting points for the setting step. Its own notes call them
estimates:

- The clock moves only with work and waiting, never while the painter thinks: 2.5 s
  to load a brush, 20 s to make a mix, a stroke by its length and width. Cleaning
  already takes a minute here.
- Paint is open for the first 30% of its time to touch-dry, setting until 60%, then
  tacky. Twice the thickness takes 1.6 times as long. Each pigment has its own rate.
- Painting in several sittings, each a new session with a journal from the last, is
  worth trying only once paint sets.

Paint can be thinned with oil: built, see "How paint is thinned" below.

The flow step has no published precedent for thick paint on a canvas height
field. It is new work and will need tuning by eye; plan for several rounds
with Julia.

#### How a brush sinks into wet paint

As built in `force.rs` and `perform.rs`. The source is `research/furrows-and-side-ridges.md`.

- **The tip of each hair is a small flat plate** (Julia). Such a plate sinks into stiff paste until
  yield stress × width³ ÷ (2 × force) is left beneath it. Stiff paint holds hairs up, and soft paint lets them down.
- **Painters give pressure from 0 to 1 for every brush.** 1 is all that its hairs bear before they
  bend away, worked out from their width and length. How tightly they are packed cancels out.
  In between, force goes up in a straight line.
- **What that gives** in tube white (450 Pa): about 1 µm left under a firm hog brush, 14 µm at a tenth
  of the pressure, and 9 µm under a firm soft brush.
- **Furrows come last.** The back of the contact cuts them and heaps the paint right beside them.
  A brush full of its own paint rides on it and cuts none.
- **Side ridges:** some of what is pushed near the sides slides off and stays there as a ridge.
- **Measured:** the stiffness of human hair, used for all hair. **Guessed:** hair widths and lengths. **By eye:** how
  much is pushed, cut and spilled. Nobody seems to have measured furrows or ridges from a brush in paint.
- **A dab squeezes paint out to a rim** (D118). Between two discs a paste comes to rest when
  2 × yield stress × radius ÷ (3 × pressure) is left: about 60 µm for tube white under a firm 12 mm hog
  brush, and next to nothing for oily paint. What is thicker goes to the rim, the brush's own paint and the wet paint
  beneath alike, apart from what rises between the hairs. As it lifts, the brush pulls up small peaks,
  which stiff paint keeps and soft paint loses as it levels. **Guessed:** that half of a brush is hair.
  **By eye:** the share that rises between the hairs, the shape of the rim, and the peaks.
- **A loaded stroke raises its own edges** (D124). A brush that moves already shears the paint beneath it, so the
  least pressure moves it aside too, and not only what is thicker than the limit for a dab. It goes aside by as much
  of its way as the pull to the side is of the whole pull. A round brush so loses about thickness ÷ (4 × what would
  stay beneath a dab) of its paint to its sides, apart from what rises between the hairs. What is squeezed out at the
  ends goes around them. The fuller the brush, the more: an empty one scrapes instead.
- **A dab that slips** keeps its rim and its peaks, and loses them gradually as it goes as far as the contact is long.
- **Guessed:** that flowing adds 300 Pa to what the paint bears, as 0.3 Pa s would at 10 cm a second. Without it, oily
  paint would all run out to the sides. **By eye:** the width of the ridges, 0.7 mm and less for narrow strokes.
- **Known limits:** every stroke goes at the same speed, and the ridges at the ends of a long one are faint.

#### How wet paint levels

As built in `crates/engine/src/level.rs`. Sources are in
`research/yield-stress-and-leveling.md` and `research/leveling-recovery-colors-and-methods.md`.

- **What pulls:** surface tension alone. Gravity is left out, as in the sources.
- **What holds:** each cell's wet paint stays put until the pull times its thickness is
  more than its yield stress. So close, deep grooves in thick paint sink first, and wide ridges hold.
- **Why it runs to rest after each mark, with no clock:** by the viscosities measured,
  relief this fine levels in well under a minute. The next mark comes later than
  that. Stepping it by the paint clock would cost time and show nothing.
- **Why not one formula over blurred bands,** as claude-paint does: bands need a wavelength
  chosen for them, and ridges between bands get the wrong one. Steps toward rest need
  none, and cost nothing when the paint holds.
- **Stiffness does not recover with time.** Paint that has stood is stiffer, but leveling is over
  before that matters, and a brush breaks it down again. Paint does bear more as it sets, and set paint never moves.
- **Edges stay put.** Wet paint does not creep onto bare canvas or dry paint by itself.
- **Measured:** the ridge in the check below, the 120 and 7 Pa limits, and ultramarine at
  48% by volume (130 Pa). **Guessed:** every other pigment's yield stress, the surface tension to within
  a few mN/m, and the rule that mixtures lie between their pigments by ratio. One measurement
  disagrees with that rule: a little cobalt blue halved what zinc white bears.
- **Known limits:** grooves only three or four cells apart level somewhat less than they should,
  since the grid blunts them. Very soft paint takes longer to work out, since
  broad marks sink slowly. Patches at rest are skipped, and paint that bears next to nothing takes
  uneven steps, small ones and then large. A long stroke thinned with oil still takes about four
  times as long as one from the tube.

#### How paint is thinned

As built in `configs/pigments/linseed-oil.toml` and `Canvas::can_move`.

- **Oil is one more thing in a mix,** by parts, so mixes, brushes and the painting file hold it as
  they hold any pigment. It is always at hand and is not one of the six tubes.
- **Color:** oil spreads the pigment out, so a film of the same thickness hides less. Nothing
  else is added for glazes.
- **Stiffness** falls with the share that is pigment paint, to the power 5.3. One part of oil to one of
  paint leaves a fortieth. So thinned paint lets hairs deeper, and its brush marks sink.
- **Thin films cling.** How fast a film flows goes with the cube of its thickness, so paint leaves
  the threads of the canvas slowly and gathers between them, and does not drain them bare.
- **Measured:** the power, from ultramarine in linseed oil at 18, 32 and 48% by volume. Other pigments
  measured lie between 3 and 7. **Estimated:** the film that clings, 3 µm, from the viscosity of oil. **By eye:** the
  color of the oil.
- **Left for the rest of setting:** paint with much oil should dry more slowly, and a solvent such as
  turpentine should evaporate. Neither exists yet.
- **A brush short of paint** skips the valleys and keeps most of what it holds, from 40% of a full load
  down. That holds for paint that bears 100 Pa, the pull of surface tension on the weave, which every
  tube does. The less it bears, the less paint is enough, so a glaze reaches the valleys (D129). Before,
  a glaze of 120 µl from the large brush left 1 µm on the canvas.
- **The preview** lays each stroke as thick as its brush will, paler where a brush short of paint leaves gaps, over the canvas as it is, so glazes and
  emptying brushes show what lies beneath (D107). The color in the painting file is still that of thick paint.

#### How a press is shared among cores

As built in `contact::each` and `canvas::Rows`. Blending in circles with a 40 mm brush took most of
the time of a painting: a stroke goes meters, with thousands of presses of some 50,000 cells each.

- **A wide contact is cut into strips of whole rows,** about 4,000 cells each, and the cores work on them
  at once. What falls from one strip onto another waits until all are done.
- **The strips depend on the contact and not on the computer,** and their sums are joined in order. So a
  painting comes out the same on any number of cores.
- **Small contacts stay whole,** since sharing them out costs more than it saves.
- **Brushes that stir press half as often** as others. Their contact fades out, so the presses do not show.

After milestone 5, repeat the three prompts from milestone 3 and send Julia
both sets side by side.

### 6. Graphite, then watercolor

Under way. Both are materials in the same engine as oil, on the same surface (D34, D36, D114), so a
pencil drawing can lie beneath paint. What follows is a proposal, and the questions it raises are 36
to 39 below.

**Graphite first,** because nothing in it flows, soaks or dries. What the sources give, from
`research/other-media.md` or `research/graphite-saturation-sheen-and-grooves.md` unless another file is
named:

- **How much comes off:** the volume worn from a lead goes with force times distance, divided by how
  hard the lead is. Measured on printer paper.
- **How hard leads are,** in megapascals: 6B 50, 4B 117, HB 600, 2H 884, 4H 1,100. So at one force a 6B
  touches the paper over twelve times the area an HB does.
- **How dark it looks** is how much of the paper the graphite covers. Coverage is about 6.6 × force ÷
  (hardness × area of the tip). Hard pencils stray from this. The flecks are far smaller than one of
  our cells, so a cell can hold a share covered and need not draw each fleck.
- **Where it lands:** on the tops of the paper's tooth first. Blending pushes it into the hollows, which
  looks smoother and darker.
- **How hard people press:** about 0.8 to 3.2 newtons when writing and drawing on a screen (a search
  summary of an IBM study, not yet read). Another study has 0.38 on average for handwriting.
- **How fast it fills up:** each pass over one track adds less, about 150 nanometers on the first, 15 by
  the tenth and 8 by the thirtieth, leveling off near 500 in all. The paper also gets smoother, from
  about 5.2 to 1.3 micrometers after 50 passes, and then takes less. Worked out from the wear of the lead
  and read off a plot by eye.
- **How black it gets:** ordinary 8B reflects about 5% of the light at its darkest.
- **How well it rubs out:** machines took off 89 to 99% of the darkness in five rubs.

| Step | Build |
|---|---|
| 1. Pencil on paper | **Built, see below.** A sheet with tooth, pencils of a few grades. Each stroke lays graphite and presses the paper down, both by pressure (D112). Coverage is checked against the measurements by grade and force. |
| 2. Sheen | **Built, see below.** Early, because graphite without it reads as gray paint (D110). |
| 3. Layers | Tooth fills and flattens, so each pass adds less, and soft over hard skates. |
| 4. Tip | Held upright or on its side: **built, see below.** Blunting as it wears is left. |
| 5. Moving it | Stump and finger smudge; a kneaded eraser lifts. Erasing makes it the first medium where something can be undone. |

**As built in `crates/engine/src/graphite.rs`** (`examples/pencils.svg` shows every ordinary grade):

- The point presses into the paper until the paper pushes back with the whole force. Paper springs by a
  law that was measured (Kananen and others), about 20 µm under a firm point, and stays dented by part of
  that. Each spot takes lead by how hard it is pressed, and all of them together take the share measured
  for that grade and force. So a light touch skims the tops of the tooth, and a firm one reaches most of
  the line. Contact adds up within a pass, and one pass lands on another by chance.
- The thickness of the sheet, 0.2 mm, and its tooth, bumps of 0.4 mm about 10 µm high, are by eye.
- The grooves follow from the force over the area of the point. Hard leads dig deeper because their
  points stay narrow. The widths of the points and how far paper gives are by eye; the deepest groove
  comes to about what ballpoints leave.
- Covered paper looks darker than the share covered, because light that enters between the flecks is
  caught on its way out. That is a known rule for printed dots (Yule and Nielsen), used here from
  general knowledge and not from our research notes.
- A free hand drifts, trembles and varies its pressure, all by eye, unless the mark is ruled (D116).
- Graphite lies beneath paint laid over it and shows through a glaze. It holds to dry paint and not to
  wet. Wet paint does not lift it yet.
- 2B is set between HB and 4B, since the source measured it harder than B.

**In the studio:** `--medium graphite` gives a painter six pencils and a sheet, from
`kits/pencils.toml`, `configs/media/graphite.toml` and `instructions/drawer.md`. It has the same turns,
preview, `fill` and looks as for oil, and nothing of paint: no tubes, mixes, cleaning or waiting. A kit holds
pencils or brushes, not both yet, because a file's marks either all have brush numbers or none do. `--size`
sets the sheet of any medium.

**Sheen, as built.** Graphite is made of flat flakes that mirror light, where paper scatters it. Each cell
now says how much of it mirrors as graphite and how much as the medium, and bare paper mirrors nothing.

- A flake mirrors 32% of the light that meets it head on, from graphite's measured optical constants.
- How far the flakes tilt is fitted to 8B strokes: they measured 16 to 23 gloss units at 60 degrees, and
  gave back only 4.8% of the light from 45 degrees. A solid patch of our 6B comes to about 20 units, and
  the tooth under it is counted in that. To meet both numbers the shine has to fall off fast away from
  the mirror angle, so it has a shape of its own and not that of oil's gloss.
- Shine was found to set in once a layer has no gaps. So it goes with the square of the share covered, and
  flakes tilt more where there is little. Both are by eye. Light lines hardly shine.
- We look from straight above under a light set off to the side, which mirrors nearly all of it away from
  us. So a drawing gets a second view (D111), the `sheen` light: a lamp near the sheet, which dense
  graphite mirrors in one pool of light with darks around it. Photographs that Julia found of pencil
  drawings look so, and are taken dark enough that the shine is brighter than the paper; the view is too.
  Where the lamp stands and how dark the picture is taken are by eye. A run writes it to `sheen.png`
  beside `painting.png`, and painters can look under it. Oil painters are not offered it.
- Not in it: graphite also mirrors the room around it, which a drawing shows as a faint veil. Nor is what
  extra oil in a lead does to its shine, which nobody seems to have measured, nor the glint of single flakes.

**Recipes, as built (D121).** Each pencil says what its lead is made of: graphite, clay, soot, and wax. How
black it is and how much it shines follow from that.

- Each part shows by its volume. Graphite mirrors 32% of the light head on, soot 16%, clay 5% and wax 4%.
  That alone gives 20 gloss units for an ordinary 8B and 8 and 9 for the matte 8B and 14B of Faber-Castell,
  which measured 19, 7 and 8. Nothing was fitted to the matte ones.
- Blackness comes from how much each part absorbs and scatters (Kubelka and Munk, as for paint), fitted to
  the same three leads, which gave back 4.8, 3.5 and 2.3% of the light.
- So ordinary grades are almost equally black where they cover the paper, 2H included, and differ by how
  much they cover. Shine goes up with graphite: 6B mirrors about a quarter more than 2H.
- A matte 8B joins the kit. Its hardness is by eye, and ordinary grades take the recipes that pencil makers
  gave Sousa and Buchanan.
- Lead rubbed over lead hides it, as far as the newer one touches. By eye, until layers are built.

**The side of the lead, as built (D123).** `b:tilt` and `b:lean` work for pencils as for brushes, and painters
give them for a group of strokes.

- A pencil is sharpened to a cone, which measured 27 degrees on Derwent pencils. A lead wears flat where it is
  held, so what touches is a slice through that cone, as far up as the slice that makes the worn point of an
  upright one. So the touch follows from the tilt: half again as long at 45 degrees, twice and a half at 60,
  five times at 70, and from 76 the whole side lies down.
- The side is as long as the thickness of the lead makes it, 6 mm for a 2H and 8 for a 6B. Leads go from 2 mm
  for 9H to 4 for 8B, as pencil makers told Sousa and Buchanan.
- Much more lead comes off than from the point, as more of it touches (Julia): each part of the side meets the
  paper as hard as a point would, but for a hand that is up to 30% lighter when it lies down. So one stroke with the
  side lays 5 to 10 times as much, over a track that much broader. Measured wear goes with force and not with area,
  but that was on small worn tips, and would leave the side far too pale.
- The paper is dented only by the force of the whole hand spread over the side, so hardly at all.
- By eye: how much lighter the hand gets, and that a worn side is at least as wide as the point. That the lead has
  already worn to the way it is held is a simplification until points blunt.
- The middle of the touch follows the path, as for brushes.

Julia will photograph a real pencil patch with the lamp in a few places, later, and that is the thing to
match, since nobody gives the angle at which a mark turns from dark to bright.

**Conté and laid paper, as built (D130).** `--medium conte` gives a painter six square crayons, from
`kits/conte.toml`, and a rough laid paper. `--surface` picks another paper, for any medium.

- A crayon is a pencil whose lead is a square stick. It has a long `edge` in place of a sharpened `core`:
  upright it draws with a worn corner, and leaned as far as it goes it lies on that edge.
- Its recipe names pigments from `configs/pigments`, beside clay and gum (Julia agreed). Their color is the
  paint's own, scaled so that ivory black is about as strong as soot is in a pencil.
- Laid paper has fine ribs across the sheet and a broader one about every inch down it, where the wires of
  the mold were tied. Ribs and tooth add to the height of the sheet, and the crayon catches on them as it
  does on any tooth. Nothing else was needed for the broken strokes of Seurat's drawings.
- The crayon is as soft as it takes for a firm stroke to fill the tooth as far as in the maker's charts, where a
  broad band covers nearly nine tenths of the paper (Julia).
- By eye: its recipes, its corner and edge, and how high the ribs are. Nobody seems
  to have measured any of them. Found: the sticks are pigment, clay and a cellulose gum, the lines down the
  sheet are about an inch apart, and Seurat cut his sheets in four.
- The colors are by eye against the maker's charts that Julia found. Those differ among themselves, and
  sanguine Medicis is a purple in one and an orange in the other, so it is left out. So are the grades
  HB, B and 2B of black and white, since nothing says how they differ.
- What touches is a bar with small round ends, so a broad band has crisp sides, as in the charts.
- Not in it: crayons do not blunt, smudge or come off yet.

**Embossing.** A firm pencil stroke presses a groove into the paper, with its graphite in it. How deep
depends on pressure, so this is part of every stroke and not a technique of its own. A light stroke
only skims the tops of the tooth and springs back; a heavy one leaves a groove for good, and hard
grades flatten the tooth. The groove catches a low light, stays after erasing, and a later light stroke
skips over it. So the sheet's height has to be something a stroke changes, as D7 allows, and not a
fixed texture. A line pressed with an empty stylus, which stays white when shaded over, is the same
thing without lead.

**Nobody seems to have measured the groove that a pencil leaves,** so depth by pressure and grade is
ours to set by eye. What there is to go by:

- Ballpoints press grooves 21 to 32 micrometers deep and 106 to 141 wide in office paper. Other pens range
  from 2 to 50. Their tips are hard and do not wear, so this gives the rough size and no more.
- Depth goes up with pressure, closely (a correlation of 0.94 across ten writers, no units given).
- Hard pencils leave clear grooves, and soft ones smear with little dent. A softer backing deepens them.
- Paper stays thinner after its first squeeze, with no sharp line between springing back and staying
  dented. Loads above about 2.5 newtons dented printer paper for good in the pencil wear tests.
- Shading across a groove skips it, and shading along it partly fills it. One tutor says so; it was not
  measured.

`fill` already hatches and should carry over unchanged.

**What else nobody seems to have measured:** how sheen changes with pressure, grade and angle, how much
graphite smudging and blending move, the darkest value of each grade, and the roughness of artists'
papers. Those would be by eye.

**Watercolor second.** Water spreads, soaks in, carries pigment and leaves dark edges as it dries. The
best known model is Curtis and others, 1997 (`research/fluid.md`, section 4). It needs its own round of
research first.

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
5. **Do notes cost a turn?** Reopened as question 22.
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
15. **Is the palette finite?** Answered: D72.
16. **Does choosing tubes cost a turn, and how many may be chosen?** Answered: D72.
17. **Can the painter add a tube later?** Answered: D72.
18. **What is in the starting kit?** Answered: D73.
19. **How much old paint stays on a brush given a new color?** Answered: D76.
20. **Do runs with constraints off get named mixes?** Answered: D77.
21. **Does looking at mixes cost a turn?** Answered: D79.
22. **How do notes get easier to leave?** Answered: D88.
23. **Do grays and squint cost a turn?** Default: yes, as any look does.
24. **Do mixes vary from load to load?** Default: yes, if Julia prefers the picture with
   it, starting at 6%.
25. **Who may add a fact to what paint does here?** Default: Claude proposes each in a
   pull request with the check that shows it, and Julia merges it.
26. **May painters generate strokes?** Answered: D80.
27. **Does thinning with medium come before the force step of milestone 5?** Answered: D106.
28. **May a passage reuse groups from the last preview?** Answered: D81.
29. **How much does a very short stroke lay?** Answered: D82.
30. **How strongly does a brush lift wet paint?** Answered: D83.
31. **May painters stroke with an empty brush, to blend?** Answered: D84.
32. **Does a brush have the same hairs in every painting?** Answered: D85.
33. **Do bundles come before generated strokes?** Answered: D86.
34. **Is the angle of a flat measured from its path or from the canvas?** Answered: D120.
35. **How stiff is each paint from the tube?** Only ultramarine has a measured value near
    tube strength. Default: the guesses in `configs/pigments`, white stiffest and
    ultramarine softest.
36. **How big is a sheet, and how fine?** A pencil line is about 0.5 mm wide, and oil's cells are 0.15 mm.
    Built as the default: A4 at 0.1 mm, about as many cells as the oil canvas has, or any size that
    `--size` asks for.
37. **Which pencils?** Built as the default: 2H, HB, 2B, 4B and 6B, of which 2B is the odd one, since it was
    measured harder than B.
38. **Can a drawing be erased, when nothing in oil can be undone?** Default: yes, with a kneaded eraser
    as a tool like any other. It lifts some and leaves a trace, and the file stays append-only.
39. **Does a blunting tip come with the first pencils?** Default: no, in step 4.
40. **How does a still picture show sheen?** Answered: D111.
41. **May a painter turn or tip the brush within one stroke?** The file can hold it, as stops along the
    mark. Default: not yet. A group has one hold (D122), and painters' notes will tell whether that is too little.

## Maybe later

Kept in DECISIONS.md under the same heading.
