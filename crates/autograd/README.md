# autograd

A foundational automatic differentiation package for exploring how gradients flow through mathematical computations and neural networks.

Part of the [Neuroforge](../../README.md) Rust workspace.

## Intended scope

- Computation graph construction and operation tracking.
- Forward evaluation and reverse-mode automatic differentiation.
- Gradient accumulation, propagation, and numerical gradient checks.

## Architecture boundary

Keep model-specific training and inference concerns outside this package. A reusable differentiation API can be consumed by other packages once established.

## Build and test

From the workspace root:

```bash
cargo build -p autograd
cargo test -p autograd
```

## Status

Workspace scaffold only. The original [autograd project](https://github.com/istaari/autograd) has not yet been migrated. The scope above is proposed; actual features and APIs will be documented after migration.

## License

[Apache License, Version 2.0](../../LICENSE).
