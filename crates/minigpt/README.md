# minigpt

An educational implementation of GPT-style autoregressive transformer language models, focused on understanding model architecture and training from first principles.

Part of the [Neuroforge](../../README.md) Rust workspace.

## Intended scope

- Token and positional representations.
- Causal self-attention, feed-forward layers, normalization, and transformer blocks.
- Language modeling objectives, training loops, and checkpoint handling.

## Architecture boundary

Model architecture and training belong here. Reuse differentiation primitives from autograd where appropriate after the existing implementations and APIs have been reviewed.

## Build and test

From the workspace root:

```bash
cargo build -p minigpt
cargo test -p minigpt
```

## Status

Workspace scaffold only. The original [minigpt project](https://github.com/istaari/minigpt) has not yet been migrated. The scope above is proposed; actual features and APIs will be documented after migration.

## License

[Apache License, Version 2.0](../../LICENSE).
