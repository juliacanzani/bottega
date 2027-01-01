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

Tools, media, pigments and surfaces are TOML files in `configs/`. A file's name
is the name a painting uses for it, and adding one needs no rebuild.
