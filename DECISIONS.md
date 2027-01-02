# Decisions

A record of what has been decided for Bottega and what is still open. This is not a plan; the plan is in [PLAN.md](PLAN.md).

Last updated 2027-01-02.

## Decided

| # | Decision | Source |
|---|---|---|
| 1 | Runs locally only. | Julia |
| 2 | Private repository on Julia's personal GitHub, named Bottega. | Julia |
| 3 | Goal: the same quality as claude-paint or higher, from a leaner, quicker system. Nothing in claude-paint is taken as gospel. | Julia |
| 4 | The engine is built from scratch. | Julia |
| 5 | Paint is the first medium. Others may follow (pencil, ink, charcoal, lithography, woodblock and so on). | Julia |
| 6 | Supports beyond canvas are wanted: wood, cardboard and paper. | Julia |
| 7 | The support can deform (graphite, printing). | Julia |
| 8 | Research comes before design, and is kept as a neutral collection separate from any plan. | Julia |
| 9 | A painting is stored as SVG with extended attributes, and a custom rendering layer turns it into the picture. | Julia |
| 10 | Two modes. Studio: append-only, no undo or changes. Factory: changes allowed. | Julia |
| 11 | The flat (unsimulated) SVG preview counts as a look, and may be used on a draft before it is appended. | Julia agreed |
| 12 | Every run has a turn limit, which may vary between experiments. Each turn the agent is reminded of its progress. | Julia |
| 13 | One turn is one call to the studio. A call may carry a whole passage. (Revised from "one model response" once the budget moved into the studio.) | Julia agreed |
| 14 | The turn limit is a hard stop: the painting is left as it stands, with a warning on the last few turns. | Julia agreed |
| 15 | Engine language: Rust with GPU rendering, built to run both headless for the agent and in the browser for the viewer. | Default accepted |
| 16 | Brush model: measured deformation tables, not simulated bristles. | Default accepted |
| 17 | First scope: oil on primed canvas, one brush, a handful of pigments. | Default accepted |
| 18 | Before fanning out subagents, state the count and ask which model. | Julia |
| 19 | Three roles: painter, critic and toolmaker. The engine starts small and grows when a tool problem is raised. The toolmaker is Julia and Claude. | Julia agreed |
| 20 | The critic sees only the picture and lists defects, each marked as a craft problem or a tool problem. There are no numeric scores in the loop. | Julia |
| 21 | Painters can file process notes, and can flag a note as a tool problem. | Julia |
| 22 | Issues are extracted by a set of agent instructions run manually over a batch of runs. Output is dated entries that reference run ids. Julia and Claude accept or reject them. | Julia |
| 23 | Pairwise comparison of pictures is a separate evaluation process, not part of making a picture. | Julia |
| 24 | The studio is an MCP server and the budget lives in it: it counts calls, adds the progress reminder to every result, and refuses calls after the limit. | Julia agreed |
| 25 | Provider-agnostic: any agent harness that speaks MCP can paint. The runner only launches a harness and records the run, including which harness and model were used. | Julia agreed |
| 26 | Runs use subscriptions or local models. No paid API usage. | Julia |
| 27 | Document order is layer order. Timing is explicit metadata; it is not inferred from order. | Julia |
| 28 | The renderer is deterministic: the same file, seed and engine version give the same picture on the same machine (visually equivalent, not bit-identical, across different graphics hardware). The file records the seed and engine version. | Julia agreed |
| 29 | Physical constraints (drying, failure) are on in both modes, with an optional off flag for individual runs. | Julia |
| 30 | Run metadata captures the starting conditions (medium, support, ruleset, prompt, turn limit and so on) so that later pairwise comparison can take them into account. | Julia |
| 31 | Finishing early is allowed, and unused turns are not a failure. The progress reminder says the painter may finish at any time; its wording can vary between experiments. | Julia agreed |
| 32 | Three separate clocks: turns (the agent's budget), paint time (simulated) and compute time. Compute time is recorded per run in the run record. | Julia agreed |
| 33 | Failure modes are included when they follow from surface state, are gradual and visible before they bite, and make overworking costly. The numeric probe reports surface condition so the painter can perceive the risk. | Julia agreed |
| 34 | Every medium is made of three ingredients: pigment, liquid and binder. Any of the last two may be absent. | Julia agreed |
| 35 | Physics is a set of separate steps over shared state (contact, force, flow, wicking, setting), not one solver. Only the relevant steps run. | Julia agreed |
| 36 | Three configs. A tool describes how material is applied and owns the contact and force steps. A medium describes the material (pigment, liquid, binder and their ratio) and owns the flow, wicking and setting steps. A surface describes what receives it and supplies the values those steps read. The steps that run for a mark are the tool's plus the medium's. A stick is a tool made of its own medium. (Revised from "steps switched on per tool".) | Julia agreed |
| 38 | Compatibility between medium and surface is not listed; it follows from the physics. Each medium names a default surface. | Julia agreed |
| 37 | Further research passes on the material model run on Sonnet, three at a time, with no nested helpers. | Julia |
| 39 | Timing is stored as a start time on the paint clock for each mark. Waits are the gaps between those times and are not stored separately. | Julia agreed |
| 40 | The studio stamps the times; the painter moves the clock by waiting. Time never runs backwards down the file. | Julia agreed |
| 41 | The painting file holds what is needed to perform the painting (support, medium, seed, engine version, constraints flag). A separate run record holds what is needed to compare runs (prompt, mode, turn limit, harness, model) and points at the file. No value is stored in both. | Julia agreed |
| 42 | The constraints switch is a single on/off flag per run. | Julia agreed |
| 43 | First-scope material model (oil, primed canvas, one brush). Contact: the brush footprint comes from the deformation table and is pressed onto the paint height field. Force: the brush deposits, picks up and plows paint in both directions, so colors mix on the canvas and on the brush. Flow: paint stays where the brush left it unless local stress exceeds its yield stress, which is derived from the pigment and the oil ratio; a thresholded leveling pass, not a fluid solver. Wicking: off. Setting: each mark goes from wet to tacky to touch-dry on the paint clock, by thickness and oil content; wet paint mixes, tacky paint drags, dry paint is painted over. | Julia agreed |
| 44 | Build order: file format and renderer showing one stroke; the studio server with the turn budget; the painter loop; the critic; physics refinement. A painter loops on a crude engine before the physics is refined. | Julia agreed |
| 45 | Research is closed for the first scope. The plan lives in PLAN.md and the build is handed to an Opus agent. | Julia |
| 46 | Light is a viewing condition, not part of the painting. The engine performs the file into a surface (height, pigment, wetness); a light config, a fourth kind beside tool, medium and surface, turns that surface into a picture. The painting file holds no light, and one painting can be viewed under several. The promise in decision 28 holds per light. | Julia |
| 47 | There is one standard light, the same for every run. The critic, and any later pairwise comparison, see only that view. Other lights, such as raking light, are extra views for the painter. | Julia |
| 48 | Light has three parts: color (light through pigment layers), relief (the height field catching light) and gloss (the surface mirroring light). Color and relief come with the first renderer. Gloss that follows wetness and oil content comes with the setting step in milestone 5, so the painter can see what is still workable. | Julia agreed |
| 49 | The canvas is 400 by 300 mm with 0.15 mm cells for now. Julia notes that this is small in practical terms, so expect it to grow. | Julia |
| 50 | The one brush of the first scope is a 12 mm round. | Julia |
| 51 | Configs are part of the engine version: changing a shipped config in a way that alters pictures needs a new engine version. | Julia |
| 52 | Engine version rules. Major: an older painting file can no longer be performed; this stays at 0 through the first scope. Minor: an existing painting may look different under any light, whether from code or from a config. Patch: every existing painting looks the same (speed, fixes that change no picture, new configs). | Julia agreed |
| 53 | The standard light is fairly accurate to gallery lighting. The lamp is above the painting and a little to the left, with its beam 30 degrees from the wall, the usual museum angle. Glare that a gallery would not show is fixed by placing the light correctly, not by taking it away in the renderer. | Julia |
| 54 | The first painter harness is Claude Code, run headless on Julia's subscription. | Julia agreed |
| 55 | The first scope gets a second brush, a large round for broad areas, after the first agent painting left stripes with the 12 mm one. Changes decision 50. It is 36 mm, set by eye. | Julia |
| 56 | A flat preview costs no turn, because it is the artist thinking before a stroke. Looking at the performed painting still costs one. Changes decisions 11 and 13. | Julia |
| 57 | Phthalo blue, alizarin crimson, burnt sienna and ivory black join the first six pigments, making ten. | Julia |
| 58 | Fresh paint hides the ridges beneath it: a coat of 60 µm hides 63% of them, for every brush. Lower values hide more but fray the edges of strokes that cross ridges. | Julia agreed |
| 59 | A third brush, a 4 mm round, for detail, thin lines and edges, after a painter left a face blank because its smallest brush was too wide. Changes decision 55. | Julia agreed |
| 60 | Painters are asked to file a note whenever the tools make them leave something out or settle for less, not only when a tool is at fault. | Julia agreed |
| 61 | By default a run rolls a twelve-sided die: the painter lists twelve ideas and paints the one with that number. The number can be set or the die left out. Without it, paintings of an open prompt share one idea. | Julia agreed |
| 62 | Pigments come from measured Michael Harding oils and not by eye, with a scattering value for each of the three bands. | Julia agreed |
| 63 | Painters get Julia's handbook on painting beside the instructions about the studio. Changes to its wording go to her first. | Julia agreed |
| 64 | The repository is public since 2027-01-01. Code and notes are under the MIT license. The Michael Harding paint data, and the pigment configs fitted to it, stay under CC BY-NC 4.0 with credit. Runs stay out of the repository, since transcripts can hold account details. Changes decision 2. | Julia |
| 65 | Two more brushes, after painters asked for them in their notes: a 12 mm flat for square ends and straight edges, always held across its path, and a 1.5 mm hairline for thin lines, 0.3 mm at the lightest touch. | Julia |
| 66 | The critic is Claude Opus 5.6, the painters' own model. It lists what is wrong without scores. | Julia agreed |
| 67 | A run has a kit: which brushes the painter holds and how many of each, and which tubes are on offer. Brushes are single objects, not kinds. The kit is a recorded starting condition (D30). | Julia |
| 68 | The painter picks its tubes from those on offer, at the start, and fills its palette with them. Everything else in the kit is the run's choice. | Julia |
| 69 | Brushes stay dirty: each remembers the paint on it, and a new color loaded onto a used brush is tinted by what was left. | Julia |
| 70 | Cleaning is a tool and costs a turn. One call cleans every brush it names, and leaves them fully clean. | Julia |
| 71 | Dirty brushes and the limit on tubes are constraints, so the constraints flag turns them off (D29, D42). | Julia |
| 72 | The palette is not finite: painters pick tubes, and amounts may come later. Choosing is the first call and costs a turn. The limit is six tubes, white included, and a painter with room left may add one later for another turn. | Julia agreed |
| 73 | The starting kit is 4 small rounds, 3 middle rounds, 2 large rounds, 2 flats and 2 hairlines. | Julia agreed |
| 74 | The even grooves on every surface are not fixed on their own. They wait for the force and flow steps of milestone 5, which may settle them. | Julia |
| 75 | Hairs clump: grooves drift, lie closer or wider and vary in depth, and are shallower on average, after Julia chose this over the same depth with clumps. What is left of the evenness waits for milestone 5. Changes decision 74. | Julia |
| 76 | A brush given a new color keeps 2% of a full load of the old paint. No measurement was found; it was chosen from one painting at 2, 5 and 10%, where 2% already showed a dirty brush plainly. | Julia |
| 77 | Runs with constraints off get named mixes too. They are a help and not a constraint, and without them the two kinds of run would differ in two ways at once. | Julia agreed |
| 78 | After the kit trial come two small things, a way to see mixes and two ways of looking, and then milestone 5. Everything else from the stillwet notes and the outside test waits until its force step lets paint blend. | Julia agreed |
| 79 | Seeing mixes before painting with them costs no turn, like a preview. | Julia agreed |
| 80 | Generated strokes are worth playing with, once paint blends. The first route to try is hatching and flow fields, from the methods behind our test paintings. | Julia |
| 81 | A passage may take groups from the last preview by number, so painters do not write them twice. A run records its steps, its tokens with cache included, and their list price. | Julia agreed |
| 82 | A short stroke lays at least what a dab at its firmest pressure would, until it is longer than the brush's own contact. | Julia agreed |
| 83 | Wet paint blends gently: a brush lifts up to 20 µm at each touch. Twice that softened hard bands no better and streaked more where strokes merely overlap. | Julia agreed |
| 84 | Painters may stroke with a clean, empty brush to blend. It picks up color as it goes, so it gets dirty like any other. | Julia |
| 85 | A brush has the same hairs in every painting: they follow its kind and number, not the painting's seed. | Julia |
| 86 | Once paint blends, brushes get their bundles of hairs before painters get generated strokes, since a passage of many strokes repeats whatever is too regular in one. Adds to decision 80. | Julia agreed |
| 87 | With constraints off nothing dries, and the painter chooses whether strokes blend with the paint they overlap or cover it. They cover unless told otherwise, and strokes without paint always blend. With constraints on, time decides. | Julia |
| 88 | Notes cost no turn, and can be left even after the last one, until the painter finishes. Changes decision 13. | Julia |
| 89 | A soft round brush for blending joins the kit, two of them, after a painter could not get smooth changes from the hog brushes. It stirs a share of the wet paint beneath, where a hog brush lifts some and lays it on top. | Julia agreed |
| 90 | Painters may clean brushes during a wait, in the same turn. Cleaning on its own still costs one. Adds to decision 70. | Julia agreed |
| 91 | Painters are told to blend in small overlapping circles, not a zigzag. In trials a zigzag left scallops with either kind of brush and circles left none. | Julia |
| 92 | The first generated strokes are circles along a line, for blending: the painter gives the line and the studio draws the circles. They still come after the bundles of hairs. Adds to decisions 80 and 86. | Julia agreed |
| 93 | A wide soft brush, 40 mm, joins the kit, one of them, after a painter could not blend a sky with the 18 mm one. Adds to decision 89. | Julia agreed |
| 94 | A dab has no lines across it. They come from travel, as the hairs begin to drag. | Julia |
| 95 | A round brush's width follows the square root of pressure, as measured on real brushes, so that strokes can end in thin tails. Painters get this before their next run, so that they learn the new brushes once. | Julia agreed |
| 96 | In the preview a soft brush blurs the wet paint beneath it, along its path, in place of a see-through gray shape. The strength is fitted to performed strokes, and dry paint stays as it is, so the preview does not promise blending the brush cannot do. | Julia suggested the blur |
| 97 | Circles along a line lie a quarter of the brush's width apart, and painters are told to make them about 0.7 of its width across, then twice that at half the pressure. Chosen by eye from nine trials on two bands. Adds to decision 92. | Julia |
| 98 | A brush without paint run along the edge between two wet colors softens it a little more with each pass, as a real one would. The brush is not turned in the hand between strokes unless it is loaded, its hairs stray a little, and neighboring hairs rub lifted paint off on one another. | Julia saw that it was wrong; amounts by eye |
| 99 | A small soft brush, 5 mm, joins the kit, one of them, after a painter could not blend inside a cup with the 18 mm one. Adds to decision 89. | Julia agreed |
| 100 | The preview shows the draft over the canvas as it really is, in flat color without light or relief, and no longer over a drawing of earlier strokes. Painters planned over shapes that had long blended away. Looking under light still costs a turn. Adds to decision 56. | Julia agreed |
| 101 | There is no tool to flatten wet ridges. Wet paint levels by itself until it is stiff enough to hold, and a brush that passes over a ridge deforms it. Both belong to the flow step, which now comes before `fill`. Changes decision 80's order. | Julia |
| 102 | A brush pushes wet paint. What stands higher than the plane the hairs press on gathers under the front of the brush and goes along with it; a dab squeezes it out to its rim. A clean brush works the wet paint from the top, lays what it drags over what is there, and only blends it in when it passes again. Paint is never laid behind where it was lifted. Every brush keeps some of what it lifts, a dry one most, and more the finer its hairs. | Julia; amounts by eye |
| 103 | Changes to the physics are judged by whether real paint would do the same, not by whether earlier paintings still look as they did. | Julia |
| 104 | After each mark, wet paint sinks level as far as it is too soft to hold its shape, and comes to rest at once. Each pigment has its own stiffness; a mixture lies between its pigments. From the tube, paint holds nearly all its brush marks, as real paint does. Mostly soft or very thick paint shows it. | Claude, from the research; most stiffnesses guessed |
| 105 | How deep a brush sinks into wet paint follows from its pressure and the paint's stiffness, with each hair tip as a small flat plate. Painters give pressure from 0 to 1 for every brush, and the engine turns it into force from the hairs' width and length. A clean hog brush cuts furrows and leaves ridges at its sides. | Julia; amounts by eye |
| 106 | Paint is thinned with linseed oil, an ingredient in a mix like any pigment. It is always at hand and is not one of the six tubes. It makes paint more transparent and softer, by a measured law. It came before `fill`. Slower drying of oily paint, and solvents that evaporate, wait for the rest of setting. | Julia, the order; Claude, the rest |
| 107 | The preview shows paint as thick as the brush will lay it, so a glaze looks as light as it will be and a stroke pales as its brush empties. Adds to decision 100. | Julia agreed |
| 108 | A group of strokes may be a `fill`: an area, one or more directions, a spacing and a length, from which the studio writes the strokes. The same group always gives the same strokes, so the preview holds. At most 400 for each fill. Carries out decision 80. | Claude, from Julia's decision 80 |
| 109 | Graphite comes after oil, and watercolor after graphite. Both leave "Maybe later". | Julia; the order from Claude |
| 110 | Graphite gets its sheen early, right after the first pencil marks: the shimmer of graphite on a page is part of how it looks. | Julia |
| 111 | A drawing in graphite gets a second view, with the light placed to catch its sheen. The standard light stays as it is. | Julia agreed |
| 112 | Graphite strokes emboss the paper, and how deep depends on pressure. It is part of every stroke, not a separate technique. | Julia |
| 113 | A `fill` may list several paints, and each stroke takes one by chance. It may also run an edge around its area first. Areas that share a border meet. | Julia agreed to several paints; the edge from a painter's notes |
| 114 | One engine performs every physical medium on one surface: oil, graphite and later watercolor are materials in it, as decisions 34 and 36 have it, so a drawing may lie beneath paint. What is not a material, such as light or particles, is performed by an engine of its own. The file names its performer, and says nothing for physical media. The studio and the command line know performers only through one interface. | Julia |
| 115 | Media, surfaces and lights belong to a performer. Tools and pigments are the vocabulary of the file and are shared. | Julia agreed |
| 116 | A line drawn with a pencil wanders a little and varies in pressure, as a free hand does. A mark may say it follows a ruler, and then does neither. Its edges stay rough either way, since that comes from the worn point and the paper. | Julia |
| 117 | A `fill` may let its strokes stray, and may gather them into clumps. Both are off unless asked for. | Julia agreed, from a painter's notes |
| 118 | A dab squeezes paint out to a rim, by pressure, size of the brush and stiffness of the paint, and leaves small peaks where it lifts. Stiff paint keeps its body, and oily paint thins in the middle. | Claude, as the last known fault of the brush step |
| 119 | A mark may say how far the handle leans and which way, for brushes and pencils alike. The way is measured on the canvas and not from the path, since a hand keeps its lean while it hatches back and forth. Neither may stand alone. | Julia agreed |
| 120 | A flat brush may be held at an angle on the canvas, and then goes thick and thin along a curve. Otherwise its edge stays across the path, as before. | Julia agreed |
| 121 | A pencil says what its lead is made of, and its blackness and shine follow from that. A matte black pencil joins the graphite ones. | Julia; how it is worked out from Claude |
| 122 | A painter says how the brush is held for a whole group of strokes: `tilt` and `lean` together, and `angle` for a flat. Within a stroke the hold stays the same, though the file could change it. | Julia agreed that painters get them; one hold for a group from Claude |
| 123 | A leaning pencil shades with the side of its lead. How much of it touches follows from the cone it is sharpened to and the tilt, and as more of it touches more comes off, with a modestly lighter hand. | Julia; how much touches from Claude |
| 124 | A loaded brush squeezes some of its paint out to the sides as it goes, which leaves raised edges. How much follows from the pressure, the thickness and the stiffness of the paint. | Julia agreed to the step; how it is worked out from Claude |
| 125 | The preview of a soft brush moves real amounts of paint, as the engine does, instead of blurring colors. It replaces the fitted blur of 96. | Julia asked for the mismatch to be looked into; the method from Claude |
| 126 | An eleventh tube: quinacridone purple (PV55), fitted like the others. Alizarin and ultramarine with white turn gray, and two painters missed a clear violet. | Julia agreed and supplied the measurements; the pigment from Claude |
| 127 | A large flat brush, 25 mm wide, one in the kit. The instructions say that a flat is broadest across its edge and thinnest along it. | Julia agreed; the width from Claude |
| 128 | A `fill` can have a curved outline, smooth through its points and sharp where one is given twice, as in a stroke. | Julia agreed; asked for by a painter |
| 129 | How little paint makes a brush dry depends on how stiff the paint is. Runny paint is drawn into the weave, so a thin glaze from a big brush covers instead of staying on the hairs. The preview follows the same rule. | Julia asked for the glaze preview; the cause and the rule from Claude |
| 130 | Conté comes after the graphite pencils, as square crayons whose recipes name pigments from the shared list, on a rough laid paper. A painter's paper or canvas can be chosen with `--surface`. | Julia; the crayons' shape, the paper's ribs and `--surface` from Claude |

## Open

Nothing is open at the level of this record. Questions that arise during the
build are numbered in PLAN.md and move here once answered.

## Maybe later

- A council of several critics
- Switching individual constraints on and off, instead of all together
- Deterministic flagging of related notes across runs (same tags, similar wording)
- A measure of whether the whole system is improving over time
- A sketchbook of craft notes that carries across runs. Each would say where it still looks wrong, and only Julia adds one. In the stillwet experiments a painter took such notes as orders.
- The EASEL benchmark as an outside yardstick
- Timelapses
- A quick wipe of a brush that leaves a trace of the old color, beside full cleaning
- A public gallery
- Media and supports beyond oil, graphite and watercolor
- More drawing papers to choose from than the three there are, each with its own tooth, thickness and color (Julia)
- A scratch canvas with its own clock, for trying real paint
- A rag that lifts wet paint, and a palette whose mixes drift into one another
- Picking up a run whose harness died
- Varnishing: a clear layer applied over a finished, dry painting, for media where it makes sense (oil, perhaps acrylic). It would change gloss and how deep the colors read. It has binder and liquid but no pigment, which decision 34 does not yet allow for.
- Shadows cast by thick paint, and light bouncing between ridges
