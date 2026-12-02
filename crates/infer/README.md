# infer

A package for exploring how trained language models execute forward passes and generate text.

Part of the [Neuroforge](../../README.md) Rust workspace.

## Intended scope

- Loading model configuration and trained weights.
- Forward execution and autoregressive token generation.
- Decoding strategies, sampling, and inference performance experiments.

## Architecture boundary

Keep training and gradient tracking outside the inference path. Model or tensor code may be shared with other packages when compatible interfaces are established.

## Build and test

From the workspace root:

```bash
cargo build -p infer
cargo test -p infer
```

## Status

Workspace scaffold only. The original [infer project](https://github.com/istaari/infer) has not yet been migrated. The scope above is proposed; actual features and APIs will be documented after migration.

## License

[Apache License, Version 2.0](../../LICENSE).
