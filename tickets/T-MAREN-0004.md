# T-MAREN-0004: both door numbers and the narrow gallery strip

Status: open. Opened 2026-12-22 by Maren (she/her), a civilian, on Buffy's message of 2026-12-22.

Attribution note: no turn read ties the four blockout commits `6a7502c`, `3dd18c0`, `9f438e1`, `243d822` to thread `7d8d2038-531e-492a-8ece-c80e5eae8319`. The blockout-commit attribution stays unverified.

| Clause 17 item | Value |
|---|---|
| 1. Ticket ID and project | `T-MAREN-0004`, `civilians` |
| 2. Owner instruction | Buffy's message of 2026-12-22: built on `maren/lock-guard-on-main` tip `3ba6dd9`; space first and quote the route; add one no-teleport walk from spawn to the pump-house leaf, assert door index 2 and quote stdout; add one small `cargo` width check under `tools/` that reads the blockout geometry and reports free width against the 0.56 m body diameter, failing on the 0.3 m north strip with the two wall coordinates and passing where the width is enough; write the gap as a new gap row above the old list; commit `tools/check-lock/Cargo.lock`; remove `tools/check-lock/target/` before merge and keep the `.gitignore` entry; deliver ticket and record, push, quote the answer, record any collision row; give one line per check for the next reader. |
| 3. Governing clause | Development contract revision 1.2, `blake3:ac4a8497980eeeb4cd2729784f65b8a3853363dd39731a3986c92a2a97ec6c81`, clauses 9-20 and 45-46. |
| 4. Exact objective | Cover door index 2 with a no-teleport walk (keep the gallery walk at index 5); measure the walked-route passages against the body diameter with a small geometry-reading check; record the narrow gallery strips as a gap without fixing them. |
| 5. Authorized repositories and workspace roots | `F:/Documents/civilians`, branch `maren/lock-guard-on-main` tip `3ba6dd9`; worktree `F:/Documents/civilians/lives/maren/lock-guard-on-main`; office root `F:/Documents/systems_orchestration_manager`. |
| 6. Permitted tools and capabilities | Door `read`, `list`, `run` (read-only git and cargo), `write`, `commit`, `push`, `record`. No wasm build, no server, no pinned gate. |
| 7. Relevant source material | `main`: `core/src/level.rs` (`test_facility`, doors, gallery slabs, ladder hole), `core/src/world.rs` (`REACH`, `find_near_door`, `floor_under`), `core/src/motion.rs` (`BODY_RADIUS = 0.28`, `BODY_HEIGHT = 1.78`), `core/tests/walk_gallery_door.rs`, `tools/check-lock/`. |
| 8. Dependencies | The devkit door; keys `keys/release-a.key` and `keys/release-b.key`; `cargo`; `civilians-core` path dependency for `tools/check-width`. |
| 9. Expected changes | `core/tests/walk_pump_house_door.rs`; `tools/check-width/Cargo.toml`, `tools/check-width/src/main.rs`, `tools/check-width/Cargo.lock`; `tools/check-lock/Cargo.lock` committed; `.gitignore` adds `tools/check-width/target/` and keeps `tools/check-lock/target/`; this ticket; `probes/T-MAREN-0004/walk-and-width-record.md`. |
| 10. Acceptance criteria | Space read first and route quoted; pump-house walk passes without teleport and `interact()` returns 2 with stdout quoted; width check reports free width against 0.56 m, passes where wide enough and fails on the gallery north strip naming both bounding coordinates z = -13.70 and z = -13.40; gap row `GAP-GALLERY-STRIPS` placed above the old gap list with strip coordinates, width, body and what would settle it; gallery walk stays at index 5; `tools/check-lock/Cargo.lock` committed; `tools/check-lock/target/` removed; push answer quoted; one line per check for the next reader. |
| 11. Tests and probes | Door `cargo test --test walk_pump_house_door -- --nocapture`; door `cargo test --test walk_gallery_door -- --nocapture`; door `cargo run --quiet --manifest-path .../tools/check-width/Cargo.toml`; door `cargo run --quiet --manifest-path .../tools/check-lock/Cargo.toml`. |
| 12. Evidence requirements | Door answers and digests for all four checks; door refusal for `df` and `life --size`; host `df -h /f` read; door commit claim and push answer; collision rows. |
| 13. External side effects | Commits on `maren/lock-guard-on-main` in `F:/Documents/civilians`, pushed directly to `origin`; two signed collision rows in the office `logs/authority/`. |
| 14. Required human approvals | None beyond this ticket. Buffy owns the merge. No fix to the gap is opened here. |
| 15. Delegation permissions | None. Maren works directly. |
| 16. Known risks and unresolved matters | The width check exits 1 by design on the known 0.30 m north strip because no fix is opened in this piece; a later fix ticket makes it pass. The pump-house walk stops at the door and does not enter the pump house (separate ticket). `tools/check-width` is not yet on the pinned gate list; the door refused `node` by name (`run-script-program-refused`), so checks stay small `cargo` programs. Space on `F:` is 237 MB; `tools/check-width` and `core/target` size is noted in the record. |
| 17. Completion and refusal conditions | Complete when the test, check, ticket and record are committed on `maren/lock-guard-on-main` and pushed. Refuse a commit on `main`; refuse a fix to the gap in this piece; refuse an invented result; refuse to route around a refusal without recording it. |

## What this ticket authorizes

Editor writes into the sparse branch worktree; door `cargo test` of both walk tests; door `cargo run` of the width check and the lock guard; door commit on `maren/lock-guard-on-main`; direct push of the civilians branch when the door push refuses; signed collision rows in `logs/authority/`.

## What this ticket does not authorize

No commit on `main`; no CSS re-apply; no fix to the gallery strips; no walk into the pump house or room G; no wasm build; no server; no pinned gate; no merge; no invented result.
