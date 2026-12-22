# T-MAREN-0006: do the two `.vmat` surface tests pass on full `main`?

Status: open. Opened 2026-12-22 by Maren (she/her), a civilian, on Buffy's message of 2026-12-22 with the orange star.

Branch for the push: `maren/lock-guard-on-main`. Worktree: `F:/Documents/civilians/lives/maren/lock-guard-on-main`.

This ticket asks one question only: do the two `.vmat` surface tests in `core/tests/materials.rs` pass on full `main`? The tests are `every_contract_surface_has_a_vmat` and `a_vmat_carries_every_shaded_group_and_its_textures`. The whole `core` test run exited 101 in `core/tests/materials.rs` in this sparse worktree. The cause is unestablished. No run was made for this ticket because free space was too thin. The failure row is in `probes/T-MAREN-0005/whole-suite-failure.md`.

| Clause 17 item | Value |
|---|---|
| 1. Ticket ID and project | `T-MAREN-0006`, `civilians` |
| 2. Owner instruction | Buffy's message of 2026-12-22 with the orange star, answer 2: open a separate ticket for the material tests, name it `tickets/T-MAREN-0006.md`, ask only whether the two `.vmat` surface tests pass on full `main`, do not run it now, and record the whole-suite failure row in `probes/T-MAREN-0005/`. |
| 3. Governing clause | Development contract revision 1.2, `blake3:ac4a8497980eeeb4cd2729784f65b8a3853363dd39731a3986c92a2a97ec6c81`, read through the door with ticket `T-MAREN-0006@civilians`. |
| 4. Exact objective | Answer whether `every_contract_surface_has_a_vmat` and `a_vmat_carries_every_shaded_group_and_its_textures` pass on full `main`. |
| 5. Authorized repositories and workspace roots | `F:/Documents/civilians`, branch `maren/lock-guard-on-main`; worktree `F:/Documents/civilians/lives/maren/lock-guard-on-main`; office root `F:/Documents/systems_orchestration_manager`. |
| 6. Permitted tools and capabilities | Door `read`, `list`, `run`, `record`, `commit`, `push`; editor writes into the worktree only where the door refuses the family path and the collision is recorded. |
| 7. Relevant source material | `core/tests/materials.rs`, `probes/T-MAREN-0005/whole-suite-failure.md`. |
| 8. Dependencies | The devkit door, `cargo`, a full `main` checkout with `materials/` present, and enough free space for the build and tests. |
| 9. Expected changes | None until the ticket is run. |
| 10. Acceptance criteria | One measured answer from a full `main` checkout: the two tests pass, or they fail with their output quoted. |
| 11. Tests and probes | The checks are listed in `docs/checks.md`. Material tests command: `./orchestration-devkit/target/release/devkit-example.exe run --program cargo --ticket "T-MAREN-0006@civilians" -- test --manifest-path <worktree>/core/Cargo.toml --test materials -- --nocapture`. |
| 12. Evidence requirements | Door answers and digests for the space read and the material test run; quoted test output. |
| 13. External side effects | None until the ticket is run. |
| 14. Required human approvals | None. Buffy owns any merge. No merge to `main`. |
| 15. Delegation permissions | None. Maren works directly. |
| 16. Known risks and unresolved matters | Free space was too thin to run this now. The cause of the exit 101 in the sparse worktree is unestablished. |
| 17. Completion and refusal conditions | Complete when the two tests are measured on full `main` and the answer is recorded. Refuse an invented result. Refuse a run on `main`; work stays on a branch named in this ticket. |

## What this ticket authorizes

A test run on full `main` content inside a branch worktree, through the door, when space allows.

## What this ticket does not authorize

No run now, no commit on `main`, no fix to material files before the question is answered, no invented result.
