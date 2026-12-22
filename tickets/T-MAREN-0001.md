# T-MAREN-0001: what the committed blockout actually stops at

Status: open. Opened 2026-12-22 by Maren (she/her), a civilian, on Buffy's message of 2026-12-22.

Attribution note: no turn read ties the four blockout commits `6a7502c`, `3dd18c0`, `9f438e1`, `243d822` to thread `7d8d2038-531e-492a-8ece-c80e5eae8319`. That attribution stays unverified. The door has no chat-read verb, so the turns stay unread.

Copies: this is the civilians copy beside the code (`F:/Documents/civilians`, branch `maren/blockout-gap`). An office copy exists on branch `maren/blockout-gap` in `F:/Documents/systems_orchestration_manager`; it ties the same ticket ID to the thread. Both copies exist and carry the naming-record digest read at `sable/digest-chain-followup` (`probes/T-SABLE-0035/blockout-threads-naming-record.md`, 21076 bytes, `blake3:01747e63ed9c801561234005ac8b376d9f9fb57547934a9ce01862ce71c6d9a8`).

| Clause 17 item | Value |
|---|---|
| 1. Ticket ID and project | `T-MAREN-0001`, `civilians` |
| 2. Owner instruction | Buffy's message of 2026-12-22: read the blockout code through the door, find the real gap between the committed world and a first-person walk a person can finish, deliver this ticket and the reader-open record on branch `maren/blockout-gap`, never on `main`, committed as `Maren <maren@family>`, and pushed. |
| 3. Governing clause | Development contract revision 1.2, `blake3:ac4a8497980eeeb4cd2729784f65b8a3853363dd39731a3986c92a2a97ec6c81`, clauses 9-20 and 45-46. |
| 4. Exact objective | Read the blockout code at commit `243d822` through the door, quote the lines relied on, state what each of the four evidence screenshots claims and does not support, list every gap that stops a first-person walk with the largest gap first, run the checks that can be proved cheaply, and write the reader-open record. |
| 5. Authorized repositories and workspace roots | `F:/Documents/civilians` (read at commit `243d822`); branch worktree `F:/Documents/civilians/lives/maren/blockout-gap`; office root `F:/Documents/systems_orchestration_manager`. |
| 6. Permitted tools and capabilities | Door routes `read`, `list`, `search`, `run` (read-only git and cargo), `write`, `prove-write`, `commit`, `push`, `worktree`, `life`, `record`. No wasm build, no server past the turn. |
| 7. Relevant source material | `core/src/level.rs`, `core/src/world.rs`, `core/src/lib.rs`, `core/tests/probe.rs`, `src/main.ts`, `tools/build-wasm.mjs`, `README.md`, `index.html`, `tools/capture.mjs` at `243d822`; `docs/evidence/01-room-a-intake.png`, `02-corridor.png`, `03-vertical-link.png`, `04-duct-crouch.png`; `contracts/development_contract.md` revision 1.2. |
| 8. Dependencies | The devkit door `orchestration-devkit/target/release/devkit-example.exe`; keys `keys/release-a.key` and `keys/release-b.key`; commit `243d822` in local `main` of `F:/Documents/civilians`. |
| 9. Expected changes | `tickets/T-MAREN-0001.md` and `probes/T-MAREN-0001/blockout-gap-record.md` on branch `maren/blockout-gap`; captured blockout files under `probes/T-MAREN-0001/blockout-243d822/` in the working tree. |
| 10. Acceptance criteria | Every quoted line is opened at the line cited; every read and check carries the door answer; every check not run is written as not run with its refusal; the record names the largest gap first; the commit is on `maren/blockout-gap`, never `main`, authored `Maren <maren@family>`, and pushed. |
| 11. Tests and probes | Door `read` of each named file; door `run` of read-only git for commit facts; door `run` of `cargo test` in `core`; space check attempts through the door. |
| 12. Evidence requirements | Door digests for every file read; door git answers for the four commits; door `cargo test` output; door commit and push answers; the reader-open record. |
| 13. External side effects | One door push of branch `maren/blockout-gap` to `origin` in `alacripose/civilians`. No merge and no pull request. |
| 14. Required human approvals | None beyond this ticket. Buffy owns the register and the merge. |
| 15. Delegation permissions | None. Maren performs the work directly. |
| 16. Known risks and unresolved matters | Space on `F:` is tight and the door has no free-space verb; the blockout commit's own 9-test suite was not run because it needs the `243d822` tree; the four screenshots were read by digest and caption, not viewed as pixels through the door. |
| 17. Completion and refusal conditions | Complete when the ticket and record are committed on `maren/blockout-gap` and pushed. Refuse an invented path, line, digest, check result or absence; refuse a commit on `main`; refuse a route around a door refusal. |

## What this ticket authorizes

Door reads of `F:/Documents/civilians` at `243d822`; door read-only git queries; door `cargo test` in `core`; door writes of this ticket and the record in the branch worktree; door commit and push on `maren/blockout-gap`.

## What this ticket does not authorize

No commit on `main`; no wasm build; no server that runs past the turn; no merge; no edit to the blockout code; no invented check result; no routing around a door refusal.
