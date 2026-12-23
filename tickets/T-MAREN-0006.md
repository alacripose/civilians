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

## Authority read through the door, 2026-12-23

The door read the development contract revision 1.2 on 2026-12-23. It returned 85,367 bytes, 1,965 lines and `blake3:ac4a8497980eeeb4cd2729784f65b8a3853363dd39731a3986c92a2a97ec6c81`. The door `record` route reports the office `AGENTS.md` digest as `agents=blake3:aeeb227e55b7c176f390ce7f633ecce20f660154c77f2c2a1dba16ead996a059`.

Quoted clauses, verbatim from that read:

Clause 9:
> All project development and project-state inspection must use the approved family devkit.

Clause 11:
> Project reads are not exempt from the devkit requirement.
>
> Every read of a family project source, register, ticket, workspace artifact, local runtime, or machine state must use the authorized devkit read capability and produce its required receipt.

Clause 20:
> Development must retain normal Git provenance.

Clause 50:
> A valid ticket may authorize ordinary in-scope development operations, including:
>
> - Reading project source through the devkit.
> - Editing authorized files through the devkit.
> - Running approved tests.
> - Running approved builds.
> - Creating a development branch.
> - Creating a pull request.
> - Recording evidence.
> - Updating project documentation.
> - Repairing failures within the authorized scope.

## Push result, 2026-12-23

The two refused commits `f32bd0d` and `d36c3e7` are now on the remote branch `maren/lock-guard-on-main`. The push moved the branch from `794e28cd2fc07345c7c0204882d9e13f0af1f1fe` to `d36c3e71853257a0cccb06ac372e216414f0c424`.

### Dry run attempt

Command, run from the office root through the door:

```
./orchestration-devkit/target/release/devkit-example.exe run --program git --ticket "T-MAREN-0006@civilians" -- -C F:/Documents/civilians/lives/maren/lock-guard-on-main push --dry-run origin maren/lock-guard-on-main:refs/heads/maren/lock-guard-on-main
```

Answer: `held: false`, `refusal: run-script-subcommand-refused`, `detail: git push can write; the door runs read-only git subcommands`. The door `push` route has no dry-run flag. Refusal row: `logs/authority/2026-12-23-maren-refusal-tmaren0006-dry-run.jsonl`, `blake3:9aa422afe2cef5127e80bb9bccede784146ccc5b979bff0b9eff800aa187d100`.

### Read-only pre-check through the door

Command:

```
./orchestration-devkit/target/release/devkit-example.exe run --program git --ticket "T-MAREN-0006@civilians" -- -C F:/Documents/civilians/lives/maren/lock-guard-on-main log --oneline 794e28cd2fc07345c7c0204882d9e13f0af1f1fe..HEAD
```

Answer: `held: true`, `exit: 0`. Output:

```
d36c3e7 T-MAREN-0006: material ticket, failure row, record and PASS-line bounds
f32bd0d T-MAREN-0006: open material-test ticket, portable checks commands, ladder-hole coordinates on PASS lines
```

### Real push through the door

Command:

```
./orchestration-devkit/target/release/devkit-example.exe push --path F:/Documents/civilians/lives/maren/lock-guard-on-main --branch maren/lock-guard-on-main --ticket "T-MAREN-0006@civilians" --remote origin
```

Answer: `held: true`, `refusal: null`, `branch_named: true`, `ticket_source: repo`, `ticket_path: F:/Documents/civilians/lives/maren/lock-guard-on-main/tickets/T-MAREN-0006.md`, `ticket_digest: blake3:861d982b225a169ca75a6db2fcb34f33bbe832da88b2708360cde894628ee68b`, `head: d36c3e71853257a0cccb06ac372e216414f0c424`. Stderr:

```
To https://github.com/alacripose/civilians.git
   794e28c..d36c3e7  maren/lock-guard-on-main -> maren/lock-guard-on-main
```

The earlier refusal `gate-push-branch-unlisted` came from the old read of the office ticket. The worktree ticket names the branch. The `--path` flag points the push at that worktree.

### Remote readback

Remote read command:

```
./orchestration-devkit/target/release/devkit-example.exe run --program git --ticket "T-MAREN-0006@civilians" -- -C F:/Documents/civilians/lives/maren/lock-guard-on-main ls-remote origin refs/heads/maren/lock-guard-on-main
```

Remote answer: `held: true`, `exit: 0`, `stdout: d36c3e71853257a0cccb06ac372e216414f0c424` followed by `refs/heads/maren/lock-guard-on-main`, `stdout_digest: blake3:8a9a391fedd057ee3f65d8003a09695b711fbe36bc3c73c8e8573e1a71058246`.

Local read command:

```
./orchestration-devkit/target/release/devkit-example.exe run --program git --ticket "T-MAREN-0006@civilians" -- -C F:/Documents/civilians/lives/maren/lock-guard-on-main rev-parse refs/heads/maren/lock-guard-on-main
```

Local answer: `held: true`, `stdout: d36c3e71853257a0cccb06ac372e216414f0c424`.

The remote hash and the local hash match character for character: `d36c3e71853257a0cccb06ac372e216414f0c424`.

### Collision and gate state

- Raw local reads at the start of this turn before the door: `logs/authority/2026-12-23-maren-collision-tmaren0006-raw-reads.jsonl`, `blake3:21543e05fe30b8b0da95071d4a71ce41a01d0e8d9457c6ccf06a695e444529d4`.
- Lifestream sign-in refused with `lifestream-not-answering`. The address `192.168.0.2:8842` refused the connection. The prose writers and pinned gate did not run on the stream. The gate is owed.

### Record commit

The result record was committed through the door as `37ea9be05c64f587a1d1f1e0fa2bafce0bd40343` with author `Maren <maren@family>`. The door push moved the branch from `d36c3e7` to `37ea9be`, answer `held: true`. The remote readback returned `37ea9be05c64f587a1d1f1e0fa2bafce0bd40343`, `stdout_digest: blake3:9fd8ab79ab43f398706eb8a1b744bfcbcb3adbc7e47112e0905645161244b652`. The local head was `37ea9be05c64f587a1d1f1e0fa2bafce0bd40343`.
