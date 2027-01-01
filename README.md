# Bottega

A local studio where AI agents make pictures with simulated physical media.

- [research/](research/README.md): neutral research notes on media simulation, supports, existing engines and agent painting loops.
- [PLAN.md](PLAN.md): the build plan for the first scope.
- [DECISIONS.md](DECISIONS.md): what has been decided, by number.
- [docs/painting-file.md](docs/painting-file.md): the format a painting is stored in.

## Running it

Needs [Rust](https://rustup.rs); `rust-toolchain.toml` picks the version.

```sh
cargo run --release -- render examples/one-stroke.svg --out one-stroke.png
cargo run --release -- validate examples/one-stroke.svg
cargo test --workspace
```

Add `--light raking` to see the relief under a low light, and
`--region 150,60,100,75` (left, top, width and height in millimeters) to see a
part of the picture.

## A run

```sh
cargo run --release -- run "A red barn in snow" --turns 40
```

An agent paints the prompt inside the turn limit. It first lists twelve ideas, and
the roll of a die decides which one it paints; `--die 3` picks the number yourself
and `--no-die` leaves the choice to the painter. The run's folder, in `runs/`,
ends up with the painting file, the picture, the painter's notes and the run
record, `run.toml`. The agent is Claude Code, which must be installed and signed
in to a subscription; a run stops before it would cost money. Its instructions
are in [instructions/painter.md](instructions/painter.md), about the studio, and
[instructions/painter-handbook.md](instructions/painter-handbook.md), about painting.

## Test paintings

`examples/flow-*.svg` are generated paintings with many long, overlapping strokes,
for comparing pictures before and after a change to the engine. To make your own:

```sh
cargo run --release -- flow out/waves.svg --style long --seed 42 --swirl 90 \
  --color "burnt-sienna 1" --color "phthalo-blue 1, titanium-white 3"
```

It writes the painting and its picture. Styles are `long`, `short` and `angular`;
`flow --help` lists the rest.

## The studio

`bottega studio <file> --turns <limit>` starts a new painting and serves it to
one painter over MCP, on stdin and stdout. Any MCP client can launch it, from
this folder:

```sh
cargo build --release
target/release/bottega studio out/first.svg --turns 40
```

The painter's tools are paint, preview, look, probe, wait, note and finish.
Every call but a preview is a turn. Notes go beside the painting, in `first.notes.jsonl` here.

Tools, media, pigments, surfaces and lights are TOML files in `configs/`. A file's name
is its name, and adding one needs no rebuild.
