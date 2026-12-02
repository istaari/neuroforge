# Neuroforge

A Rust workspace for exploring deep learning from first principles, from automatic differentiation to transformer-based language models and inference.

See the [architecture document](docs/architecture.md) for the workspace structure and package responsibilities.

## Packages

| Package | Intended responsibility |
| --- | --- |
| [autograd](crates/autograd) | Automatic differentiation, computation graphs, and gradient propagation. |
| [minigpt](crates/minigpt) | GPT-style transformer architecture and language model training. |
| [infer](crates/infer) | Model loading, forward execution, and text generation. |

## Workspace structure

```text
neuroforge/
├── Cargo.toml
├── README.md
├── LICENSE
└── crates/
    ├── autograd/
    │   ├── Cargo.toml
    │   ├── README.md
    │   └── src/lib.rs
    ├── minigpt/
    │   ├── Cargo.toml
    │   ├── README.md
    │   └── src/lib.rs
    └── infer/
        ├── Cargo.toml
        ├── README.md
        └── src/lib.rs
```

## Getting started

Install Rust 1.99.1 or newer using [rustup](https://rustup.rs/).

```bash
git clone https://github.com/istaari/neuroforge.git
cd neuroforge
cargo build --workspace
cargo test --workspace
```

Check or test an individual package with `cargo check -p autograd` or `cargo test -p minigpt`.

## Development

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

The root manifest defines a virtual Cargo workspace with shared package metadata and a common build directory. Cargo generates the shared lockfile on the first build. Packages are initially independent; dependencies between them will be introduced when their interfaces and existing implementations have been reviewed.

## Status

This is the initial workspace scaffold. The existing projects have not yet been imported, and the package READMEs describe intended scope rather than implemented features.

## License

Licensed under the [Apache License, Version 2.0](LICENSE).
