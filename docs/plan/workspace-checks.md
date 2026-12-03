# Workspace checks implementation plan

## Goal and scope

Run the four development checks with `cargo xtask checks`. Keep the check order. Stop at the first failure and return a failure status. [Development commands](../../README.md#development), [cargo-xtask pattern](https://github.com/matklad/cargo-xtask)

## How it works

| Step | What happens | Build with |
| --- | --- | --- |
| Start the checks | A developer runs `cargo xtask checks` from the workspace root. | [Task 3](#phase-3--select-the-checks-package) |
| Run the checks | The tool builds, checks formatting, runs Clippy, and runs tests. | [Task 1](#phase-1--add-the-checks-command) |

## Implementation phases

### Phase 1 — Add the checks command

**Done when** One command runs all four checks on the workspace.

- [x] **Task 1** Add a workspace tool that runs the four Cargo commands in order.
  - **Depends on** None.
  - **Verify** Run the checks command. Check that each step runs. Use an unformatted test workspace to check that the tool stops before Clippy.

### Phase 2 — Update the documentation

**Done when** The development instructions give the new command.

- [x] **Task 2** Update the README, architecture, and implementation plan.
  - **Depends on** Task 1.
  - **Verify** Check the command and links in the updated sections.

### Phase 3 — Select the checks package

**Done when** The Cargo alias selects `xtask` when other binaries are available.

- [x] **Task 3** Name the checks package `xtask` and add the workspace alias. Update the development instructions.
  - **Depends on** Task 1.
  - **Verify** Run `cargo xtask checks` with a second binary in a test workspace. Check that it runs all four checks.

## Acceptance checks

| ID | Acceptance criterion | Verified by | Status |
| --- | --- | --- | --- |
| AC-001 | The four workspace checks run in order and the first failure stops the tool. | Task 1 | Pass |
| AC-002 | The development instructions show how to run the checks. | Task 2 | Pass |
| AC-003 | The alias runs `xtask` in a workspace that has two binaries. | Task 3 | Pass |

## Definition of done

All task checks and acceptance checks pass. Update affected documentation.
