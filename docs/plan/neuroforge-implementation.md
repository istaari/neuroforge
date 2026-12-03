# Neuroforge implementation plan

## Goal and scope

A developer can train a small GPT model, save and resume training, and generate text from the exported model. The workspace currently contains three library stubs. [Workspace status](../../README.md#status)

- Use the three existing packages and Rust 1.99.1 or later. Use the package responsibilities in the architecture. [Architecture constraints](../architecture.md#2-architecture-constraints), [Package responsibilities](../architecture.md#target-package-responsibilities)
- Use a small model, 32-bit floating-point values, and a CPU for the first working path. Use local test data and fixed seeds so a developer can repeat the results.
- Start with one compatible model export. Add the other formats, generation options, and backends after the first path passes its checks. [Solution strategy](../architecture.md#4-solution-strategy)
- Review possible package extractions when the three packages have code that can share a clear interface. [Possible future packages](../architecture.md#possible-future-packages)

## How it works

| Step | What happens | Build with |
| --- | --- | --- |
| Read a small dataset | `minigpt` encodes the text and makes batches with next-token targets. | [Task 8](#phase-3--train-a-small-gpt-model) |
| Train the model | `minigpt` calculates the loss. It uses `autograd` to calculate gradients and update the weights. | [Task 10](#phase-3--train-a-small-gpt-model) |
| Save and export | `minigpt` can resume training from a checkpoint. It exports the configuration and weights for inference. | [Tasks 11 and 12](#phase-4--save-and-export-the-model) |
| Generate text | `infer` loads the export, encodes a prompt, and selects tokens with greedy decoding. | [Tasks 13 to 15](#phase-5--verify-the-first-end-to-end-path) |

## Implementation phases

### Phase 1 — Define the first interfaces

**Done when** The first model, package interfaces, and file formats have a written contract.

- [x] **Task 1** Review the original projects for code and tests to reuse. Record the source revision and license for code selected for reuse. Use the workspace scaffold for packages with unavailable source. [autograd](../../crates/autograd/README.md#status), [minigpt](../../crates/minigpt/README.md#status), [infer](../../crates/infer/README.md#status)
  - **Depends on** None.
  - **Verify** The review gives a source status and an implementation approach for each package.
  - **Result** The original repositories for `autograd`, `minigpt`, and `infer` were unavailable. Build each package from its existing workspace scaffold.
- [ ] **Task 2** Define the interfaces for the first CPU model. Record the supported model settings, tensor operations, tokenizer contract, and how `infer` will execute the model. Record the Cargo dependencies that these interfaces need.
  - **Depends on** Task 1.
  - **Verify** Trace one training step and one inference step through the proposed interfaces. Check that the package dependency graph has no cycles.
- [ ] **Task 3** Specify the training checkpoint and model export. Set the format version, model settings, tensor names, shapes and types, and tokenizer data. Specify the training state that a checkpoint needs to resume a run.
  - **Depends on** Task 2.
  - **Verify** The format description defines a valid small model and gives rules for rejecting invalid sizes, missing fields, and unsupported versions.

### Phase 2 — Build the differentiation engine

**Done when** `autograd` can calculate gradients and update parameters for the first model.

- [ ] **Task 4** Implement CPU tensors and the operations that the first model needs. Include arithmetic, matrix multiplication, broadcasting, reductions, and the indexing and shape changes that embeddings and attention need.
  - **Depends on** Task 2.
  - **Verify** Compare results with known values. Check that invalid shapes and indices return errors.
- [ ] **Task 5** Implement the computation graph, forward evaluation, and reverse-mode differentiation. Add controls to accumulate and reset gradients and to disable gradient tracking.
  - **Depends on** Task 4.
  - **Verify** Compare gradients with numerical estimates. Include a shared input with more than one path to the result and an operation that uses broadcasting. Check that disabling gradient tracking preserves forward results.
- [ ] **Task 6** Add GELU, softmax, and cross-entropy for the first model.
  - **Depends on** Task 5.
  - **Verify** Compare outputs and gradients with reference values. Check that large but valid logits give finite softmax and loss values.
- [ ] **Task 7** Add trainable parameters and stochastic gradient descent (SGD).
  - **Depends on** Task 5.
  - **Verify** Compare one update with a result calculated by hand. Check that each step uses the gradients for that step.

### Phase 3 — Train a small GPT model

**Done when** `minigpt` can train and evaluate a small GPT model on a local fixture.

- [ ] **Task 8** Implement the first tokenizer and dataset pipeline. Load and preprocess text, manage the vocabulary, and make batches with next-token targets.
  - **Depends on** Task 2.
  - **Verify** Encode and decode known text. Check the expected token IDs, special tokens, and input and target positions in a batch.
- [ ] **Task 9** Assemble the first GPT model. Add model settings, token and position embeddings, causal multi-head attention, layer normalization, residual connections, and feed-forward layers. Initialize weights with a fixed seed for tests.
  - **Depends on** Tasks 4, 6, and 8.
  - **Verify** Check model settings and output shapes on a small input. Change a later token and check that the earlier logits stay the same.
- [ ] **Task 10** Implement the training and evaluation loop. Reset gradients at the start of each training step. Calculate the loss, run backpropagation, and update parameters. Record training loss and report validation loss, accuracy, and perplexity.
  - **Depends on** Tasks 7 and 9.
  - **Verify** Train on a small fixed fixture with a fixed seed. Check that parameters change, loss decreases, and validation leaves the weights unchanged.

### Phase 4 — Save and export the model

**Done when** `minigpt` can resume a training run and write an export for inference.

- [ ] **Task 11** Save and restore training checkpoints. Restore the weights, optimizer state, progress, and random state that the training loop needs.
  - **Depends on** Tasks 3 and 10.
  - **Verify** Compare the next training step after restore with the next step in an uninterrupted run. Check that a failed save leaves the last valid checkpoint usable.
- [ ] **Task 12** Write a versioned model export with the configuration, trained weights, and tokenizer data.
  - **Depends on** Tasks 3 and 10.
  - **Verify** Check the export against the format description and compare the exported tensor names, shapes, and values with the trained model.

### Phase 5 — Verify the first end-to-end path

**Done when** A developer can train, export, and generate text from one local example.

- [ ] **Task 13** Load a model export in `infer`. Validate its version, settings, tensor sizes, and tokenizer data before allocating model tensors.
  - **Depends on** Tasks 8 and 12.
  - **Verify** Load the small export. Return errors for a truncated file, an unsupported version, an excessive tensor size, and a shape that differs from the configuration.
- [ ] **Task 14** Implement CPU inference and greedy generation. Encode the prompt, run the forward pass with gradient tracking disabled, and decode selected tokens. Apply the context limit, token limit, and end-of-sequence token.
  - **Depends on** Task 13.
  - **Verify** Compare the logits with the trained model within a stated tolerance. Check the exact generated token IDs and the behavior at the context limit.
- [ ] **Task 15** Add a `train_and_generate` example in `infer` and an integration test for the path through the library APIs.
  - **Depends on** Tasks 11 and 14.
  - **Verify** Run `cargo run --offline -p infer --example train_and_generate`. The example trains, saves and resumes, exports, loads, and generates the expected text from local test data.

### Phase 6 — Complete the training options

**Done when** `autograd` provides the remaining primitives and `minigpt` can use the training options from the architecture.

- [ ] **Task 16** Add ReLU, sigmoid, tanh, and mean squared error to `autograd`.
  - **Depends on** Task 6.
  - **Verify** Compare values and gradients with reference results. Check ReLU gradients away from zero.
- [ ] **Task 17** Add Adam and AdamW to `autograd`.
  - **Depends on** Task 7.
  - **Verify** Compare several updates with reference values, including the weight decay in AdamW.
- [ ] **Task 18** Add RMS normalization, learning rate warmup and decay, dropout, weight decay, and gradient clipping to `minigpt`. Record training performance and save the state that the new options need to resume training.
  - **Depends on** Tasks 11 and 17.
  - **Verify** Compare normalization, regularization, and schedule values with reference results. Check that dropout is disabled during evaluation. Check that a resumed run keeps its schedule and optimizer state.

### Phase 7 — Complete the generation options

**Done when** `infer` can cache attention, apply generation settings, stream output, and process multiple requests.

- [ ] **Task 19** Implement prompt prefill and cached decoding. Keep one KV cache for each sequence and apply the context and memory limits.
  - **Depends on** Task 14.
  - **Verify** Compare cached logits with the full-sequence forward pass. Check cache reset, capacity limits, and isolation between sequences.
- [ ] **Task 20** Add prompt templates, temperature, top-k, top-p, min-p, stop sequences, and repetition penalties.
  - **Depends on** Task 14.
  - **Verify** Use fixed logits and seeds to check token selection. Check invalid settings and a stop sequence that spans more than one token.
- [ ] **Task 21** Stream generated text as tokens become available.
  - **Depends on** Tasks 19 and 20.
  - **Verify** Collected output matches the result from a complete generation with the same settings. Check that generation stops at the expected token.
- [ ] **Task 22** Process a batch of independent requests.
  - **Depends on** Tasks 19 and 20.
  - **Verify** Compare each batched result with a separate run. Include prompts of different lengths and a request that stops before the others.

### Phase 8 — Add formats and improve inference performance

**Done when** `infer` loads the selected model formats and has verified CPU, GPU, and quantized execution paths.

- [ ] **Task 23** Add readers for supported GPT models in GGUF and Safetensors. Require the model configuration and tokenizer data that the selected format needs.
  - **Depends on** Task 14.
  - **Verify** Load a small compatible fixture for each format. Compare its logits with the CPU reference. Check that unsupported model types and malformed tensor data return errors.
- [ ] **Task 24** Measure the CPU baseline for a fixed model and workload. Record tokens per second, time to first token, and memory use.
  - **Depends on** Tasks 19 and 22.
  - **Verify** A developer can repeat the measurement with the documented model, prompt lengths, batch sizes, and execution settings.
- [ ] **Task 25** Improve the CPU execution path where the baseline shows a cost. Use buffer reuse, optimized kernels, or multithreading where measurements justify the change.
  - **Depends on** Task 24.
  - **Verify** Run correctness checks again. Report the effect of each change on the same workload.
- [ ] **Task 26** Add a selected quantized weight type and its execution path. Specify the supported format and accuracy tolerance.
  - **Depends on** Tasks 23 and 24.
  - **Verify** Compare results with the higher-precision model. Check the tolerance and report the memory use and generation rate.
- [ ] **Task 27** Add one GPU backend for the selected target. Keep the same model and generation behavior across backends.
  - **Depends on** Task 24.
  - **Verify** On the selected GPU, compare logits with the CPU reference within a stated tolerance. Check generation results and record the benchmark measurements.

## Acceptance checks

| ID | Acceptance criterion | Verified by | Status |
| --- | --- | --- | --- |
| AC-001 | Each package has a defined interface for the first model. Both file formats have validation rules. | Tasks 1 to 3 | Pending |
| AC-002 | Tensor results, gradients, and parameter updates agree with reference values. | Tasks 4 to 7, 16, and 17 | Pending |
| AC-003 | The small GPT model learns on fixed test data and can resume training from a checkpoint. | Tasks 8 to 11 and 18 | Pending |
| AC-004 | An export from `minigpt` loads in `infer` and generates the expected text. | Tasks 12 to 15 | Pending |
| AC-005 | Cached, streamed, and batched generation agree with the reference path for fixed settings. | Tasks 19 to 22 | Pending |
| AC-006 | The selected GGUF and Safetensors fixtures load and invalid files return errors. | Task 23 | Pending |
| AC-007 | Inference results meet the stated tolerances and benchmark results cover CPU, GPU, and quantized execution. | Tasks 24 to 27 | Pending |
| AC-008 | The workspace builds and all required checks pass. | Commands in [Definition of done](#definition-of-done) | Pending |

## Definition of done

All task checks and acceptance checks pass. Update the README and package docs with the implemented behavior. Update the architecture with the interface, format, and backend decisions.

Run the workspace checks on Rust 1.99.1 or later.

```sh
cargo xtask checks
```
