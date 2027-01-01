# stillwet.art: the experiment rounds and what painters were given

Compiled 2027-01-01 from the public site https://stillwet.art/, which shows
the results of the claude-paint project. A neutral collection of what the
site says; no plan and no recommendations.

This file adds to `agent-loop.md` section (d), which covers the project's
repository notes, its harness and its critics. Items already recorded there
(the tool list, coordinates, the critic setups, the score tables for loops
0 to 5) are not repeated.

## How to read these notes

- `[read]`: seen in the page's own text, converted from HTML to plain text.
- `[viewed]`: a picture looked at.
- Quotes are the site's words. Where the site quotes a painter or the
  project's owner, the note says so.
- Model names are given as the site gives them.

## What was read

| Page | Read |
|---|---|
| Front page, About | in full |
| Experiments (`/experiments/`, about 6,800 words) | in full |
| What the painters were given (`/given/`), the index | in full |
| Principles (`notes/principles.md`, given to 9 painters of rounds 7 to 9) | in full |
| The easel guide, latest version (`notes/easel_guide.md`, 783 lines, given to 1 painter) | all but the section on pencil, chalk and eraser |
| Studio notes (`notes/studio_notes.md`, 175 lines, given to 17 painters) | in full |
| Physics of 19th-century oil paint on canvas (`notes/research/oil_paint_physics.md`, 176 lines, given to 18 painters) | in full |
| The painter's sketchbook (`notes/sketchbook.md`, 746 lines, given to 2 painters) | the opening and section 1; headings of the rest |
| One painting page (round 40, *Cleaners, Late*) | in part |

Four paintings were saved from the site and three were viewed.

## 1. The site

- Each painting has a page with its title, model, date, sittings, painting
  time, reasoning level, an estimated cost, canvas size in pixels, journal
  entries, the tools the painter could call, the messages that started each
  sitting, and the documents it was given with the line ranges it read.
  `[read]`
- The `/given/` index lists every version of every document handed to a
  painter and how many painters got it. The easel guide appears in about
  twenty versions, from 430 to 1,438 lines. Other entries: the
  project README, studio notes, the sketchbook, a workshop notebook, a
  workflow note, techniques notes, per-artist materials notes, a note on
  the paints in the box, a note on trees, and a watercolor techniques
  note. `[read]`
- Costs are "estimates at the providers' public list prices, not invoices".
  They include retries and the readers that passed notes between painters.
  `[read]`
- Example painting page: *Cleaners, Late*, Claude Opus 5.5 at high
  reasoning, 4 sittings, 53 minutes of painting, about $11 at list prices,
  2400 × 1500 px. It was given the easel guide (728 lines), studio notes
  (174 lines), a note on Hopper's materials and method (357 lines) and a
  shorter physics note (101 lines, of which it read lines 1 to 80). `[read]`

## 2. The experiment rounds

The page covers September 22 to October 12, 2026. `[read]` throughout.

| Round | What changed | What the page reports |
|---|---|---|
| 1 | Three painters new to the simulator; themes winter, coast, mountains | All three produced Friedrich-like pictures. Skies "too straight and too alike"; paint dried darker than meant. A power loss ended the sessions |
| 2 | A shorter brief, an improved simulator | All finished in under an hour. *Winter Evening with a Ruined Choir* became the benchmark that later human and AI judges kept ranking first |
| 3 | A live easel: paint a passage, look, undo | The free painter chose the same twilight, crescent moon and back-turned figure as round 2; steered painters did not. Painters said looking and undoing "felt like painting" and drawing shapes felt like programming |
| 4 | Drawing tools: pencil underdrawing, outlines, masks for front and behind | An answer to round 3's complaint about drawing |
| 5, 6 | Rework loops with scoring critics; a lab of single-subject studies | The owner's yardstick: "less digital and more bad painter" |
| 7 | Three ways of working compared, plus a plain Python control with no paint simulation | Left free, three painters nearly converged on one picture (calm water, evening sky, reflected trees) |
| 8 | A commission: "a winter landscape" | One blind AI critic ranked a new picture above round 2's winter |
| 9 | Two lines about blending added to the brief | Critics called the painted-on cracks of age the weakest part |
| 10 | Round 2's brief word for word on a newer engine | The owner: "This feels like progress" |
| 11 | Other models on the same brief, each then judging all six winters blind | Each model ranked its own picture fifth or sixth; all three ranked round 2's winter first |
| 12, 13 | One bare tree: grown by a branching model, then placed by hand | Grown: "very fractal-ey, which is the opposite of what we are going for". By hand: judged poor as well |
| 14 | A chain of painters passing craft notes | The first attempt read a notebook of experience as instructions and painted a plowed field; the chain was restarted |
| 15 | A stripped-down studio with only needed tools and notes | All three pictures at dusk or dawn with a crescent moon and a back-turned figure; one repainted round 14's shore almost exactly without having seen it |
| 16 | Four chains of three; no undo, no previews, paint mixed by hand from tubes; between painters a reader wrote notes on what paint and tools did, with no subjects | Two painters chose the same title unseen. Left free, three of five painters painted a still life with a jug |
| 17 | Up to four sittings per painter, each a new session on the same canvas; varnish and cracks applied afterward on a replay of the log, not by the painter | Painters in a chain still chose near-identical subjects |
| 18, 19 | Many models in one studio, with only paint, look, journal and the studio's notes | All six Friedrich paintings in round 19 have a bare tree. Several runs ended on credit or usage limits |
| 20 | Per-artist studios, each with a tube box of the pigments that artist is documented using (Hopper first) | One painting |
| 21.1–21.5 | Five prompt changes in sequence: brief in a file; a line saying the painter is not evaluated in a quantifiable way; counters removed; machine minutes and costs removed; tree notes no longer leading with an old oak | The painter still painted a large bare oak |
| 22, 22.1, 23 | A studio holding pictures of a living artist's work, with his permission; a studio for Inness | An Inness run ended when a third sitting added no painting. Its painter: "Every time I tried a local repair on dry paint in this painting, it left a visible seam" |
| 24 | Engine 3: a rag to lift wet paint, paint that stays open and dries on a clock taken from sources, no rebuild after a failed chunk. Painters may sign | One 48-minute sitting; a second sitting of one eight-second look was accepted as finishing |
| 24.1–24.3 | Prompt changes: a fresh look at the whole before finishing; "is your heart happy with this?"; "Invent a place you would enjoy painting" | The painter declared itself satisfied, made more repairs each time it was brought back, and hit the four-sitting limit |
| 25 | Engine 5, a 16-tube box, no limit on sittings; done means a sitting that looks over the whole picture and adds no paint | Six sittings, 78 minutes |
| 26–30 | Monet and Hopper studios; a paragraph asking for a whole-picture look after each campaign; then longer working instructions ("Work one campaign at a time") | Round 30's template is copied word for word by later briefs. A review of round 27: "graphic construction followed by repeated local repair" |
| 31, 32 | Free subject with all 54 tubes; then one added sentence: "Choose a subject you would want to look at, not one a famous painter is known for" | Round 31's painter chose a grainstack after Monet, over nine sittings. Round 32's chose a fruit stall at night. A three-day wait on the painting's clock took hours of real time until the engine was fixed |
| 33–38 | Other models: Mistral Large 4, Claude Haiku 5.5 at maximum reasoning, GPT-6 Astra | Haiku: five sittings, 172 minutes, a sunset sea. Astra: a still life in nine minutes and 11 chunks; one run needed twelve sittings and was marked finished by hand |
| 39.1, 40 | A Cézanne studio with an 11-tube box; Hopper "at night" | During round 40 the disk filled; the last chunk was lost and the canvas restored from the 72 chunks before it |
| extras | A watercolor easel built on a port of Watercolor Lab (36 pigments, one sitting, 157 minutes); a Meta model on the newest oil engine | The watercolor painter's large trial broke its scratch sheet, so it ran later trials in hidden corners of the painting |

### How "done" was detected

- From round 25 a painter was done when it looked over the whole picture
  and its details in a sitting and added no paint. `[read]`
- The runner miscounted in both directions. In round 26 it logged a sitting
  as adding no paint when it held brush gestures and rag wipes. In rounds
  34, 37 and 38 it refused a "done" because a read-only query (such as
  printing drying times) came after the painter's last look. `[read]`

## 3. The kit a painter works with

From the latest easel guide. `[read]` throughout. Numbers are the guide's.

### Tubes and piles

- "Paint reaches the canvas only from piles you knife together on the
  palette from the tubes in the box." A pile is parts by volume of named
  tubes plus a share of oil medium (0 to 0.95).
- The guide gives no color for a pile: "you find out by painting with it
  and looking."
- "A pile mixed by hand is a little uneven: each brushload takes slightly
  different proportions (about 6%)."
- The palette holds 16 piles; the oldest is scraped off to make room.
- A pile can be thinned with turpentine (evaporates as laid), thinned with
  solvent that stays a while, blotted to remove oil (stiffer, holds
  ridges), ground in linseed, walnut or poppy oil, named, added to, or
  knifed together with other piles.
- `palette{set_out={...}}` limits the run to the named tubes; a pile of
  any other tube is an error.
- `palette{dirty=<0..1>}` keeps the board dirty: a loaded brush leaves some
  of its paint in the heap it visits, and smears from the mixing area seep
  into new heaps, "so the heaps drift toward each other through a sitting".
  The default is a clean board.
- A look at the palette shows each heap knifed out thick with a smear
  dragged thin across a black stripe.
- The full box has 54 tubes. Each has four numbers: hiding (0 to 1),
  stiffness (0 to 1), tinting strength relative to an average pigment, and
  drying rate relative to average paint. "These numbers are estimates from
  the pigment literature." Examples: lead white 0.82 / 0.8 / 1.0 / 2.0;
  Prussian blue 0.35 / 0.45 / 3.0 / 2.4; bitumen 0.12 / 0.3 / 0.7 / 0.15.
- Per-artist studios give a subset: 16 for Friedrich, 15 for Monet, 13 for
  Hopper, 11 for Cézanne (experiments page).

### Brushes

- Seven kinds: round, flat, filbert, fan, rigger, badger, stippler. The
  painter makes a brush at any width; the guide states no limit on how
  many.
- "A brush keeps its paint across strokes and chunks, so strokes from one
  load run dry, and a brush that has been through wet paint carries some
  of it."
- `b:load(pile, amount)` dips; `b:reload` wipes most of the old paint off
  first; `b:wipe(0.85)` removes that share onto the rag; `b:fullness()`
  reports what is left.
- A brush can be loaded on one side only, or in streaks, or from a second
  pile, giving two paints in one stroke.
- Also: a painting knife (lay and scrape), spatter, a blender that lifts
  about 15% of a thin wet film per pass, and area passes that plan many
  strokes over a mask.

### The rag

- Lifts open paint only; less as paint sets, and nothing once it is tacky
  or dry. It fills as it lifts and is refolded or replaced. Dipped in
  spirits it lifts more; the dampness halves every three minutes of
  painting time.

### Time

- Only painting operations and `wait(minutes)` advance the painting's
  clock. Each action costs hand time: a dip into a pile 2.5 s, knifing a
  new pile 20 s, a rag refold 3 s, a fresh rag 5 s, a stipple touch about
  a third of a second, a stroke by its length and width.
- A film is open for the first 30% of its time to touch-dry, setting until
  60%, then tacky. Twice the thickness takes 1.6 times as long.
- `wait` accepts up to 10 years.

### Looking

- A whole view is 1000 px on the long side by default, "about 42% of a
  2400-pixel canvas's width: small marks, beads of paint and stray strokes
  can be hard to see in it." A crop shows full detail, at most 500 units a
  side. A survey tiles the whole canvas at full detail.
- Modes: value, squint, mirror, relief (raking light), gallery. A compare
  option puts an earlier look beside the current one.
- A scratch canvas with the same setup and its own clock stands beside the
  painting for trials.

### The journal

- `note` appends an entry stamped with the painting's time, or replaces an
  exact passage. Each later sitting's opening message tells the painter to
  read its journal handoff first (painting page). `[read]`

## 4. Studio notes

A list of observed behaviors "by operation: what you do, what the paint
does and, where it's known, why". Some entries are marked "(reported, not
verified)". Examples: `[read]`

- "A thin film doesn't look like its pile." Thin dark mixtures over a pale
  passage come out lighter, warmer and more saturated than the masstone.
- A coat of paint over paint of its own masstone looks the same at any
  thickness, so a matching mark disappears.
- A long drag with a wide brush runs dry partway.
- A pale stroke dragged through wet dark paint comes out streaked and
  dirtier; a dark stroke in wet pale paint comes out paler than its pile.
- Unclipped strokes notch a shape's edge into steps.
- Repeated blending of a lean layer lifts paint off the weave tops.

## 5. The physics note

Numbers tagged by the note's author as read in the source `[V]`, taken
from a search summary `[S]`, or the author's estimate `[E]`. Reported here
as `[secondary: claude-paint notes]`; none checked against the originals.

- Tube oil paint fits a Herschel–Bulkley law with n about 0.2 to 0.7 `[S]`.
  Yield stress: 10 to 20 Pa for a model ultramarine paint `[V]`; about
  10 to 1000 Pa for typical tube paints `[S]`.
- Orchard leveling time: τ = 3η(λ/2π)⁴ / (σh³) `[V]`. Ridges smaller than
  a_c = τ_y λ³ / (8π³σh) never level `[S]`. The author's conclusion:
  bristle striations survive only above about 100 Pa `[E]`.
- Hog bristle 0.20 to 0.30 mm across; sable about 60 to 120 µm `[S]`.
  Profilometry features that best identify a painter sit at 0.2 to 0.4 mm
  `[V]`.
- A 250 µm titanium white film is touch-dry at 4 to 6 days `[V]`.
- Nineteenth-century canvases: 10 to 38 threads per cm; warp more even
  than weft `[V]`.
- Single paint layers roughly 10 to 200 µm; varnish 5 to 50 µm `[S]`.
- Crack spacing scales with layer thickness: about 30 to 55 times for a
  canvas ground `[V]`, about 4 times for an oil layer on panel `[V]`.
  Junctions are mostly T-shaped near 90° `[V]`.
- Linseed oil's refractive index rises from about 1.48 to about 1.57 with
  age `[S]`.

The note lists more than 40 sources.

## 6. The sketchbook

- It holds "craft (techniques with the numbers that worked, and the
  mistakes that cost painters the most time), never finished pictures to
  copy". Each section names a "ceiling": where the best recipe "still
  reads as schematic or digital". `[read]`
- A new recipe replaces an old one only if a critic scores it better;
  pitfalls stay. `[read]`
- Sections: working order and time, skies, water, distance, trees, rocks,
  snow, grass, figures, drawing, masks, edges, color, pitfalls, habits of
  looking. Only the first was read.
- From section 1: "The time of an edge decides its character": painted
  into open paint it is lost, after a four-hour rest it drags less, the
  next day it is crisp. One fir wood cost 53 hours of hand time for
  211,000 strokes; a whole sky 32 minutes. `[read]`
- The principles document says only the owner promotes a recipe into the
  sketchbook. From round 16 the chains used a reader's notes on paint and
  tools instead, "with no subjects". `[read]`

## 7. Recurring observations on the experiments page

`[read]`; each is the page's own report.

- Convergence of subject: twilight, a crescent moon, a back-turned figure
  and a bare tree recur across painters who never saw each other's work
  (rounds 3, 7, 15, 16, 17, 19, 21.5). Free-subject still lifes converge
  on a jug with fruit (rounds 16, 35).
- Notes given as experience were read as instructions (round 14).
- Painters brought back after saying they were satisfied kept making
  repairs (round 24.3, round 38).
- Runs ended for reasons outside the painting: a power loss, exhausted
  credits, usage limits, a provider rejecting more than ten pictures in a
  request, a full disk, a provider reporting the model as not found.

## Not read or not found

- The easel guide's section on pencil, chalk and eraser; its earlier
  versions; what changed between versions.
- Sketchbook sections 2 to 14.
- The workshop notebook, workflow note, techniques notes, per-artist
  materials notes, the note on the paints in the box, the trees note and
  the watercolor techniques note.
- The "Full notes" linked from each round.
- All painting pages but one; the studio replay page.
- Which engine versions exist between 3 and 5, and what each changed: not
  stated on the pages read.
- How a tube's four numbers become a color: not stated in the guide.
- Whether a brush can be fully cleaned other than by `wipe`: not stated in
  the guide.

## Sources

- https://stillwet.art/ (front page, `/about`, `/experiments/`, `/given/`
  and four documents under it, one painting page), fetched 2027-01-01.
- https://github.com/aliceisjustplaying/claude-paint: the site's documents
  carry this repository's paths (`notes/...`). The repository itself was
  not read for this file; see `engines.md` and `agent-loop.md`.
