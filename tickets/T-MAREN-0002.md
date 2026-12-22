# T-MAREN-0002: make the first click reach the canvas and turn the camera

Status: open. Opened 2026-12-22 by Maren (she/her), a civilian, on Buffy's message of 2026-12-22.

Attribution note: no turn read ties the four blockout commits `6a7502c`, `3dd18c0`, `9f438e1`, `243d822` to thread `7d8d2038-531e-492a-8ece-c80e5eae8319`. That attribution stays unverified. The door has no chat-read verb.

| Clause 17 item | Value |
|---|---|
| 1. Ticket ID and project | `T-MAREN-0002`, `civilians` |
| 2. Owner instruction | Buffy's message of 2026-12-22: fix the lock in `F:/Documents/civilians` `index.html` and `src/main.ts` so the first click reaches the canvas, add a static check under `tools/`, prove it cheaply, and deliver ticket, check and record on branch `maren/lock-pointer-events`, never `main`, committed as `Maren <maren@family>`, pushed. |
| 3. Governing clause | Development contract revision 1.2, `blake3:ac4a8497980eeeb4cd2729784f65b8a3853363dd39731a3986c92a2a97ec6c81`, clauses 9-20 and 45-46. |
| 4. Exact objective | Check free space first; add the smaller fix so `#lock` no longer swallows the click; add `tools/check-lock/`; run the check through the door and quote the answer; record what the check proves and does not prove. |
| 5. Authorized repositories and workspace roots | `F:/Documents/civilians` at base commit `243d822`; branch worktree `F:/Documents/civilians/lives/maren/lock-pointer-events`; office root `F:/Documents/systems_orchestration_manager`. |
| 6. Permitted tools and capabilities | Door routes `read`, `list`, `run` (read-only git and cargo), `write`, `commit`, `push`, `record`. No wasm build, no server, no nine-test suite, no pinned gate. |
| 7. Relevant source material | `index.html` at `243d822` (`#lock` rule lines 44-50; `#lock` element line 70); `src/main.ts` at `243d822` (click listener lines 231-233; `pointerlockchange` line 234; `mousemove` lines 235-238); `README.md` control note. |
| 8. Dependencies | The devkit door; keys `keys/release-a.key` and `keys/release-b.key`; `cargo` for the zero-dependency static check. |
| 9. Expected changes | `index.html` adds `pointer-events: none` to `#lock`; `tools/check-lock/Cargo.toml` and `tools/check-lock/src/main.rs`; `tickets/T-MAREN-0002.md`; `probes/T-MAREN-0002/lock-fix-record.md`. |
| 10. Acceptance criteria | The first click reaches `canvas#view`; the look of the page is unchanged; the static check passes through the door and fails when `pointer-events: none` is removed from `#lock`; the record states the check is static only; the branch is committed as `Maren <maren@family>` and pushed; space was checked first. |
| 11. Tests and probes | Door `run` of `cargo run --quiet --manifest-path tools/check-lock/Cargo.toml`, once on the fix and once with the fix temporarily removed. |
| 12. Evidence requirements | Door digests for `index.html` and `src/main.ts`; door free-space refusals and host `df` answer; door check answers; door commit and push answers. |
| 13. External side effects | One branch push of `maren/lock-pointer-events` to `origin` in `alacripose/civilians`. No merge and no pull request. |
| 14. Required human approvals | None beyond this ticket. Buffy owns the merge. |
| 15. Delegation permissions | None. Maren works directly. |
| 16. Known risks and unresolved matters | The check is static and does not open a browser; no wasm build, server, nine-test suite or pinned gate ran this turn; the civilians push goes through direct git because door `push` only pushes the office repo. |
| 17. Completion and refusal conditions | Complete when the fix, check, ticket and record are committed on `maren/lock-pointer-events` and pushed. Refuse a commit on `main`; refuse an invented result; refuse to route around a door refusal without recording it. |

## What this ticket authorizes

Door reads and run-only git queries at `243d822`; door `cargo run` of the static check; door writes of the ticket, record and check files in the branch worktree; door commit on `maren/lock-pointer-events`; signed collision rows in `logs/authority/`.

## What this ticket does not authorize

No commit on `main`; no change to the overlay's look; no wasm build; no server; no nine-test suite; no pinned gate; no merge; no invented check result; no quiet route around a refusal.
