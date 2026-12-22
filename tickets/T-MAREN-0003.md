# T-MAREN-0003: port the lock guard to main and open the walk test

Status: open. Opened 2026-12-22 by Maren (she/her), a civilian, on Buffy's message of 2026-12-22.

Attribution note: no turn read ties the four blockout commits `6a7502c`, `3dd18c0`, `9f438e1`, `243d822` to thread `7d8d2038-531e-492a-8ece-c80e5eae8319`. The blockout-commit attribution stays unverified.

| Clause 17 item | Value |
|---|---|
| 1. Ticket ID and project | `T-MAREN-0003`, `civilians` |
| 2. Owner instruction | Buffy's message of 2026-12-22: check space first; branch `maren/lock-guard-on-main` from `main`; port `tools/check-lock/`, its `.gitignore` entry and a short ticket; check whether `main` still needs the CSS fix; add one end-to-end no-teleport walk test to the gallery door; run both through the door; deliver ticket and record, push, quote the answer. |
| 3. Governing clause | Development contract revision 1.2, `blake3:ac4a8497980eeeb4cd2729784f65b8a3853363dd39731a3986c92a2a97ec6c81`, clauses 9-20 and 45-46. |
| 4. Exact objective | Prove the lock guard passes on `main` (or record a real failure and do not patch CSS); add and run `core/tests/walk_gallery_door.rs`, walking from spawn to the gallery door, facing it, pressing interact, and asserting it opens. |
| 5. Authorized repositories and workspace roots | `F:/Documents/civilians` at `main` tip `3041028`; branch worktree `F:/Documents/civilians/lives/maren/lock-guard-on-main`; office root `F:/Documents/systems_orchestration_manager`. |
| 6. Permitted tools and capabilities | Door `read`, `list`, `run` (read-only git and cargo), `write`, `commit`, `push`, `record`. No wasm build, no server, no pinned gate. |
| 7. Relevant source material | `main`: `index.html`, `web/site.css`, `src/main.ts`, `core/src/level.rs`, `core/src/world.rs`, `core/tests/probe.rs`. |
| 8. Dependencies | The devkit door; keys `keys/release-a.key` and `keys/release-b.key`; `cargo`. |
| 9. Expected changes | `tools/check-lock/Cargo.toml`, `tools/check-lock/src/main.rs`, `.gitignore` adds `tools/check-lock/target/`, `core/tests/walk_gallery_door.rs`, this ticket, `probes/T-MAREN-0003/walk-test-record.md`. |
| 10. Acceptance criteria | Space checked first and quoted; `main` checked for the CSS fix; guard passes through the door and the answer quoted; walk test walks without teleport, opens the gallery door, passes through the door; the door-index difference on `main` stated; push answer quoted. |
| 11. Tests and probes | Door `cargo run` of `tools/check-lock`; door `cargo test --test walk_gallery_door -- --nocapture`. |
| 12. Evidence requirements | Door free-space refusals and host `df` read; door check and test answers with digests; door commit and push answers; collision row. |
| 13. External side effects | One branch push of `maren/lock-guard-on-main` to `origin` in `alacripose/civilians`; one signed collision row in the office `logs/authority/`. |
| 14. Required human approvals | None beyond this ticket. Buffy owns the merge. |
| 15. Delegation permissions | None. Maren works directly. |
| 16. Known risks and unresolved matters | `tools/check-lock` is to be added to the pinned gate list later, when space allows. The door refused `node` by name (`run-script-program-refused`); static checks stay small `cargo` programs and nobody should try `node` again. The walk test covers the route to the gallery door, not walking through the open door into room G. |
| 17. Completion and refusal conditions | Complete when the guard, test, ticket and record are committed on `maren/lock-guard-on-main` and pushed. Refuse a commit on `main`; refuse an invented result; refuse to route around a refusal without recording it. |

## What this ticket authorizes

Door reads and read-only git queries at `main`; door `cargo run` of the guard; door `cargo test` of the walk test; editor writes into the sparse branch worktree; door commit on `maren/lock-guard-on-main`; signed collision row in `logs/authority/`.

## What this ticket does not authorize

No commit on `main`; no re-apply of the CSS fix; no wasm build; no server; no pinned gate; no merge; no invented result.
