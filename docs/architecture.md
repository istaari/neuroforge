# Neuroforge architecture

## 1. Introduction and goals

Neuroforge is a Rust workspace for learning how deep learning works. Its intended scope includes automatic differentiation, GPT-style language model training, and text generation. The workspace currently contains three library stubs. A Rust developer can build each package and run its test harness. [Workspace README](../README.md)

The first quality goals are correctness and maintainability. Developers must be able to check changes with Cargo and locate each responsibility in its package. [Engineering guidelines](../AGENTS.md)

## 2. Architecture constraints

| Constraint | Rule | Source |
| --- | --- | --- |
| Toolchain | Use Rust 1.99.1 or later. Use Rust edition 2024 and Cargo dependency resolver 3. | [Workspace manifest](../Cargo.toml) |
| Package publication | Each package sets `publish = false`. | [autograd manifest](../crates/autograd/Cargo.toml), [minigpt manifest](../crates/minigpt/Cargo.toml), [infer manifest](../crates/infer/Cargo.toml) |
| License | The workspace uses Apache License 2.0. | [License](../LICENSE) |

## 3. Context and scope

A Rust developer uses Cargo to build and test a local copy of the workspace. Cargo reads the manifests and source code. It writes build artifacts and reports the result to the developer. [Development commands](../README.md#development)

```mermaid
C4Context
    accTitle: Neuroforge system context
    accDescr: A Rust developer uses Cargo to build and test the Neuroforge workspace.
    Person(developer, "Rust developer", "Works with the source code.")
    System(neuroforge, "Neuroforge", "Rust workspace for deep learning.")
    Rel(developer, neuroforge, "Builds and tests", "Cargo")
    UpdateRelStyle(developer, neuroforge, $offsetX="-8", $offsetY="-44")
```

## 4. Solution strategy

Use one Cargo workspace to build the three packages. Each package has its own manifest and source directory. The root manifest supplies common package metadata. Cargo uses one lockfile for the workspace. [Workspace manifest](../Cargo.toml), [Lockfile](../Cargo.lock)

In the target design, `minigpt` saves a training checkpoint so it can resume training. A model export supplies the configuration and weights that `infer` loads. Cargo dependency choices remain open.

```mermaid
flowchart LR
    accTitle: Target training and inference flow
    accDescr: minigpt uses training data and autograd primitives. It saves checkpoints to resume training and exports a model for infer, which takes a prompt and generates text.

    subgraph training["Training"]
        direction TB
        data["Training data"] --> train["minigpt<br/>Train and evaluate"]
        train -->|"Uses"| primitives["autograd<br/>Tensor math, gradients, optimizers"]
        train <-->|"Save and restore"| checkpoint["Training checkpoint"]
    end

    training --> export["Model export<br/>Configuration and weights"]

    subgraph inference["Inference"]
        direction TB
        prompt["Prompt"] --> generate["infer<br/>Prefill and decode with KV cache"]
        generate --> output["Generated text"]
    end

    export --> inference
```

## 5. Building block view

### Current workspace

The box shows which library packages belong to the workspace. Each package is independent in Cargo. Each library root contains module documentation only. [Workspace manifest](../Cargo.toml)

```mermaid
flowchart LR
    accTitle: Neuroforge workspace packages
    accDescr: The Cargo workspace contains three independent Rust libraries named autograd, minigpt, and infer.
    subgraph workspace["Neuroforge Cargo workspace"]
        autograd["autograd"]
        minigpt["minigpt"]
        infer["infer"]
    end
```

### Target package responsibilities

| Package | Responsibility | Library root |
| --- | --- | --- |
| `autograd` | Provide tensor operations, automatic differentiation, and optimization primitives. | [Source](../crates/autograd/src/lib.rs) |
| `minigpt` | Define GPT-style models. Prepare data, train and evaluate models, manage checkpoints, and export models. | [Source](../crates/minigpt/src/lib.rs) |
| `infer` | Load trained models and generate text. Manage prompts, sampling, memory, and inference performance. | [Source](../crates/infer/src/lib.rs) |

#### autograd

| Component | Responsibility |
| --- | --- |
| Tensors | Represent multidimensional data. |
| Mathematical operations | Do arithmetic and matrix multiplication. Apply broadcasting and reductions. |
| Computation graph | Record operations and their dependencies. |
| Forward propagation | Evaluate expressions in the computation graph. |
| Backpropagation | Propagate gradients through the graph with reverse-mode automatic differentiation. |
| Gradient computation | Calculate partial derivatives with the chain rule. |
| Gradient accumulation | Add gradient contributions from multiple paths in the graph. |
| Gradient management | Reset gradients. Enable or disable gradient tracking. |
| Activation functions | Provide ReLU, GELU, sigmoid, tanh, and softmax. |
| Loss functions | Provide differentiable loss functions such as cross-entropy and mean squared error (MSE). |
| Optimizers | Implement stochastic gradient descent (SGD), Adam, and AdamW. |
| Parameter management | Manage trainable parameters and apply weight updates. |
| Gradient verification | Compare computed gradients with numerical estimates. |

#### minigpt

| Component | Responsibility |
| --- | --- |
| Model configuration | Set the vocabulary size, embedding dimensions, context length, and number of layers. |
| Tokenization | Encode text as tokens, decode tokens to text, and manage the vocabulary. |
| Dataset processing | Load and preprocess data. Group examples into batches. |
| Token embeddings | Convert tokens to vectors. |
| Positional embeddings | Represent token positions as vectors. |
| Attention | Compute scaled dot-product attention. |
| Multi-head attention | Compute multiple attention heads in parallel. |
| Causal masking | Prevent each position from attending to later tokens. |
| Feed-forward networks | Apply nonlinear transformations to features. |
| Normalization | Apply layer normalization and root mean square (RMS) normalization. |
| Transformer blocks | Combine attention, residual connections, and feed-forward layers. |
| Model architecture | Assemble the full GPT-style model. |
| Weight initialization | Set the initial values of the trainable parameters. |
| Training loop | Run the forward pass and compute the loss. Run backpropagation and update parameters. |
| Learning rate scheduling | Apply warmup, decay, and other learning rate schedules. |
| Regularization | Apply dropout, weight decay, and gradient clipping. |
| Model evaluation | Measure validation loss, accuracy, and perplexity. |
| Checkpoint management | Serialize checkpoints. Restore checkpoints to resume training. |
| Model export | Export the trained weights and model configuration for inference. |
| Training metrics | Record loss and measure training performance. |

#### infer

| Component | Responsibility |
| --- | --- |
| Model loading | Read model configuration and deserialize trained weights from a compatible checkpoint or export. |
| Model formats | Support model formats such as GGUF and Safetensors. |
| Tokenization | Encode prompts as tokens and decode generated tokens to text. |
| Prompt processing | Prepare input text and apply prompt templates. |
| Inference execution | Run forward passes with gradient tracking disabled. |
| Prefill | Process the prompt tokens and fill the key-value (KV) cache. |
| Decoding | Generate each new token from the preceding tokens. |
| KV cache | Store and reuse attention keys and values. |
| Context management | Manage context windows and sequence lengths. |
| Sampling | Use greedy decoding or sample tokens with temperature, top-k, top-p, and min-p controls. |
| Generation control | Apply stop sequences, token limits, and repetition penalties. |
| Quantization | Represent and use weights at lower precision. |
| Memory management | Allocate tensors, reuse buffers, and manage caches. |
| Execution backends | Run inference on CPUs and GPUs. |
| Computational kernels | Use optimized mathematical operations for inference. |
| Parallelism | Use multiple threads and run computations in parallel. |
| Batch inference | Process multiple generation requests together. |
| Streaming | Return tokens as generation proceeds. |
| Performance optimization | Reduce latency and increase throughput. |
| Benchmarking | Measure tokens per second, time to first token, and memory use. |

### Architectural boundaries

| Responsibility | Primary package | Related use |
| --- | --- | --- |
| Tensor math, automatic differentiation, and optimizer algorithms | `autograd` | `minigpt` uses these primitives and controls the training schedule. |
| GPT architecture | `minigpt` | `infer` can reuse model execution code or provide a forward pass for inference. |
| Model training and evaluation | `minigpt` | `autograd` provides differentiable loss functions and parameter updates. |
| Tokenization | `minigpt` for training and `infer` for generation | Both use the tokenizer and vocabulary for the same model. |
| Checkpoint serialization and model export | `minigpt` | `infer` loads a compatible model export. |
| Checkpoint deserialization | `minigpt` for training and `infer` for inference | `minigpt` restores training state. `infer` loads the configuration and weights for execution. |
| Text generation | `infer` | `minigpt` can support generation during model evaluation. |
| KV caching, quantization, and inference optimization | `infer` | — |

## 6. Runtime view

### Local test run

1. The developer runs `cargo test --workspace` from the workspace root.
2. Cargo builds and runs the test harness for each library. It also checks the library documentation for examples to test.
3. Cargo reports zero tests across the three libraries.

### Target training and export

1. `minigpt` loads training data, encodes the text, and makes batches.
2. `minigpt` runs the model and calculates the loss. It uses `autograd` to calculate gradients and update parameters.
3. `minigpt` checks results on validation data and saves checkpoints.
4. `minigpt` exports model configuration and weights for inference.

### Target text generation

1. `infer` loads a compatible model configuration and trained weights.
2. `infer` prepares the prompt, encodes it as tokens, and uses prefill to populate the KV cache.
3. `infer` selects each next token. It reuses cached keys and values during decoding.
4. `infer` decodes tokens to text and can stream the result. Generation ends when a stop condition occurs.

## 7. Deployment view

The current execution environment is a developer machine with the Rust toolchain and a local copy of the repository. Cargo writes libraries and test binaries to the workspace `target/` directory by default. [Build instructions](../README.md#getting-started)

The target design includes CPU and GPU execution in `infer`. Backend APIs and deployment targets remain open.

## 8. Crosscutting concepts

- **Input checks and errors.** Validate untrusted input where it enters the system. Report errors that affect the result. [Engineering guidelines](../AGENTS.md#reliability-and-security)
- **Model files.** `minigpt` saves checkpoints that allow it to resume training. For inference, `minigpt` exports configuration and weights that `infer` can load.
- **Tokenizer compatibility.** For a given model, training and inference must agree on the vocabulary, token IDs, and special tokens.
- **Verification.** Use `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, and `cargo test --workspace` to check the workspace. [Development commands](../README.md#development)

## 9. Architecture decisions

| Decision | Effect | Source |
| --- | --- | --- |
| Use a virtual Cargo workspace. | The root groups the packages and supplies shared metadata. Each package has its own build target. | [Workspace manifest](../Cargo.toml) |
| Keep the package dependency lists empty at this stage. | Developers can build and test each stub on its own. A dependency between packages requires a review of their interfaces. | [Workspace README](../README.md) |

### Possible future packages

Start with the three existing packages. Create a package only when it serves a shared need or gives a clear boundary.

| Possible package | Responsibility |
| --- | --- |
| `tensor` | Tensor representation and mathematical operations. |
| `tokenizer` | Byte pair encoding (BPE), WordPiece, and SentencePiece tokenization. |
| `nn` | Reusable neural network layers and activation functions. |
| `optim` | Optimizers and learning rate schedules. |
| `kernels` | Optimized computational kernels. |
| `backend` | CPU, CUDA, Metal, and Vulkan execution backends. |
| `quant` | Quantization and dequantization algorithms. |
| `formats` | Model serialization and deserialization. |
| `distributed` | Distributed training and inference. |
| `serve` | HTTP APIs and model serving. |
| `cli` | A command-line interface for Neuroforge. |

## 10. Quality requirements

| Quality goal | Scenario | Check |
| --- | --- | --- |
| Build correctness | A developer builds and tests the workspace after a change. | `cargo test --workspace` completes successfully. |
| Maintainability | A developer changes one package. | `cargo check -p autograd`, `cargo check -p minigpt`, or `cargo check -p infer` checks only the selected package. |

### Target quality checks

| Quality goal | Check |
| --- | --- |
| Gradient correctness | Compare `autograd` gradients with numerical estimates. Include graphs with multiple paths to the same parameter. |
| Training continuity | Save a checkpoint and restore it in `minigpt`. Check that training can continue from the saved state. |
| Model compatibility | Export a model from `minigpt`. Check that `infer` loads it and returns the expected token IDs with greedy decoding. |
| Inference performance | Measure tokens per second, time to first token, and memory use on the selected backend. |

## 11. Risks and technical debt

| Open issue | Effect |
| --- | --- |
| Shared interfaces | Integration may require changes to imported code. Review package interfaces before choosing Cargo dependencies. |
| Model export format | The export format from `minigpt` must match a format that `infer` can read. The set of compatible formats remains open. |
| Tokenizer reuse | The packages must agree on how to use the model's tokenizer data. The choice of shared code remains open. |
| Forward-pass reuse | The `infer` backend needs a forward pass that matches the trained model. The choice to reuse or implement the execution code remains open. |

## 12. Glossary

| Term | Meaning |
| --- | --- |
| Cargo workspace | A group of Rust packages with a common lockfile and build directory. |
| Crate | A Rust compilation unit. Each package in this workspace defines one library crate. |
| Computation graph | A graph that shows how operations use inputs and produce results. |
| Reverse-mode automatic differentiation | A method that calculates gradients from a result back through the operations that produced it. |
| Checkpoint | Stored model state from a point in training. |
| Model export | Model configuration and weights that an inference engine can load. |
| Inference | Use of a trained model to calculate an output, such as the next token. |
| Token | A unit of text or a control marker with a numeric ID. |
| Prefill | The first inference pass, which processes prompt tokens. |
| KV cache | Storage for attention keys and values from tokens that the model has already processed. |
| Quantization | Conversion of model values to a lower-precision representation. |
