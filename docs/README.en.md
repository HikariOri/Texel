# Documentation

[简体中文](README.md) · **English** · [日本語](README.ja.md)

- [User manual](manual/en/README.md) · [Configuration](manual/en/02-project.md) · [Commands](manual/en/06-cli.md) · [Offline math](manual/en/07-output-themes.md)
- [Examples and prerequisites](../examples/README.en.md) · [Project overview](../README.md)

## For contributors

Generate [Rust API documentation](design/TESTING.md#m19-rustdoc) with `cargo doc --workspace --no-deps --locked --offline`. Open `target/doc/texel_compiler/index.html` and start with the example for `Compiler::run`.

Design documents are in Chinese. Where documents disagree, the language, configuration and IR specifications take precedence.

- [Specifications](spec) · [Design](design) · [Roadmap](design/ROADMAP.md) · [Backlog](design/BACKLOG.md)
- [Architecture decisions](adr) · [Milestone reports and license reviews](milestones) · [Logos](assets)
