# Bottega

A local studio where AI agents paint with simulated oils or compose moving
fields of light. Both use the same SVG score.

An agent is given a prompt, a few brushes, ten pigments and a limited number
of turns. It lays strokes on a canvas, looks at the result and decides what to do
next. The paint has thickness, brushes run dry, ridges catch the light, and
nothing can be undone.

This is a personal research project, built in the open and unfinished. It was
prompted by [claude-paint](https://github.com/aliceisjustplaying/claude-paint)
and asks the same question with a different design: what does an agent paint
when the medium pushes back?

## How it works

- **The painting is a score.** A painting is stored as an SVG file that lists
  every stroke in physical units: where the brush went, how hard it pressed,
  what paint it carried and when. See
  [docs/painting-file.md](docs/painting-file.md).
- **The engine performs the score.** In oil it lays each stroke onto a simulated
  surface, mixes pigments with Kubelka–Munk optics and lights the result as a
  gallery would. In the experimental Plasma medium the paths drive a current
  and the pigments emit moving points of light.
- **The studio sets the rules.** Painters reach the canvas through a small set
  of tools (paint, preview, look, probe, wait, note, finish) served over
  [MCP](https://modelcontextprotocol.io). The studio counts turns, stamps times
  and only ever appends.
- **Materials are data.** Brushes, media, pigments, surfaces and lights are
  TOML files in `configs/`.

## Status

Working today: the painting file, paint with relief that blends and levels while it is
wet and dries on a simulated clock, the gallery
and raking lights, the studio, a runner that lets an agent paint a prompt from
start to finish, and a critic that lists what is wrong with the picture. Pigment
colors are fitted to measured oil paints.

Not built yet: thinning paint, and shine that changes as it dries. [PLAN.md](PLAN.md) has the
milestones and [DECISIONS.md](DECISIONS.md) records what was decided and why.

## Running it

Needs [Rust](https://rustup.rs); `rust-toolchain.toml` picks the version.

```sh
cargo run --release -- render examples/one-stroke.svg --out one-stroke.png
cargo run --release -- validate examples/one-stroke.svg
cargo test --workspace
```

Add `--light raking` to see the relief under a low light.

### One score, two media

[Crosscurrents](examples/crosscurrents.svg) has four curves, two dabs and
one sweep with an empty brush. Compare the same seven marks in oil and Plasma.

```sh
cargo run --release -- render examples/crosscurrents.svg --medium oil --out out/oil.png
cargo run --release -- render examples/crosscurrents.svg --out out/plasma.png
cargo run --release -- render examples/crosscurrents.svg --frames 120 --longest 800 --out out/loop.png
```

The last command makes a four-second animated PNG. Open it in a browser to see
the loop. Use `--phase 0.5` for a still halfway through. Plasma runs on the CPU
and supplies its own light. Both media accept `--region` and `--longest`.

Without an override, `render` uses the file's `b:medium`. Try `--medium plasma`
on an existing oil score such as [one-stroke.svg](examples/one-stroke.svg).
The SVG stays intact. See [how the marks drive the particles](docs/painting-file.md#plasma)
and [the emission colors and motion settings](configs/media/plasma.toml).

### Painting with an agent

To have an agent paint:

```sh
cargo run --release -- run "A red barn in snow" --turns 40
```

Both `run` and `studio` accept `--medium plasma`. Oil is the default.
A Plasma run uses [its own instructions](instructions/plasma.md).

The painter first lists twelve ideas, and the roll of a die decides which one it
paints; `--die 3` picks the number yourself and `--no-die` leaves the choice to
the painter.

Its brushes and tubes of paint come from `kits/standard.toml`: it chooses up to
six tubes, and brushes stay dirty until it cleans them. `--kit` names another file,
and `--no-constraints` gives it every tube and brushes that are always clean.

The run's folder, in `runs/`, ends up with the painting file, the picture, the
painter's notes and a record of the run. The agent is Claude Code, which must
be installed and signed in to a subscription; a run stops before it would cost
money.

To have a critic look at the picture:

```sh
cargo run --release -- critique runs/2027-01-31-101500
```

It sees the picture and the prompt and nothing else, and leaves a list of defects
in the run's folder, each marked as the painter's (craft) or the studio's (tool).
Drawing issues from many such lists is a job for an agent following
[instructions/issues.md](instructions/issues.md).

Any other MCP client can paint by launching the studio itself:

```sh
cargo build --release
target/release/bottega studio out/first.svg --turns 40
```

`bottega --help` lists the rest, including a generator for flow-field test
paintings.

## Research

[research/](research/README.md) holds the notes the design rests on: brush and
fluid simulation, pigment and color data, surfaces, existing painting engines,
and painting craft. They record what each source says and how far it was read,
without recommendations. What painters are told is in
[instructions/](instructions/): `painter.md` on the studio and
`painter-handbook.md` on painting.

## License and credits

Code and notes are under the [MIT license](LICENSE).

The measured paint data in `research/data/michael-harding-oils.json`, and the
pigment files in `configs/pigments/` that are fitted to it, come from
[artistpigments.org](https://artistpigments.org) and stay under
[CC BY-NC 4.0](https://creativecommons.org/licenses/by-nc/4.0/): measurements
by artistpigments.org, paint samples courtesy of Michael Harding.
