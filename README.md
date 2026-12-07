# MotherForge

MotherForge is a Rust CLI for checking agent configurations before passing them to a coding tool. A pack describes the agents, their tools, and the rules they have to follow. MotherForge checks that the rules are complete, writes an audit record, and can export a valid pack for a specific tool.

This is an experimental compiler. The exported pack is what a coding agent can read to learn its role, permissions, and required checks.

## Try it

Run this from the repository root with stable Rust and Cargo installed.

```sh
workspace="$(mktemp -d)"
cargo run -- --workspace "$workspace" init demo
cargo run -- --workspace "$workspace" new-pack demo
cargo run -- --workspace "$workspace" compile demo
cargo run -- --workspace "$workspace" validate demo
cargo run -- --workspace "$workspace" emit codex demo
```

See the [pack format](docs/pack-format.md) for what goes in a spec and the [architecture notes](docs/ARCHITECTURE.md) for the path from spec to export. Run `cargo test` to check the compiler.

## License

Source-available, all rights reserved. See [LICENSE](LICENSE), [NOTICE](NOTICE), and [PROVENANCE](PROVENANCE.md) for the terms and attribution.
