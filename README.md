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

Add `--light raking` to see the relief under a low light.

Tools, media, pigments, surfaces and lights are TOML files in `configs/`. A file's name
is its name, and adding one needs no rebuild.
