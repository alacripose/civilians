# Independent audit: Civilians documentation in the legacy threads, revision 3

Auditor: Ruan, independent civilian. Ticket: T-RUAN-0012 at `F:/Documents/civilians/tickets/T-RUAN-0012.md`. Issue: `alacripose/systems_orchestration_manager#66`. Branch: `ruan/civilians-doc-audit`. Base commit: `6ed57929eea51d34143fc4dbd26dd11e7d7d6be5`. Date: 2026-12-16.

## Owner words, verbatim

Ala, 2026-12-15:

> Does this doc artifact actually pass the prose registers and have the independant agent audit from the complete family projects with your evidence from every thread that  was involved?

## Authority read through the door

- `F:/Documents/civilians/contracts/development_contract.md`, revision 1.2, digest `blake3:ac4a8497980eeeb4cd2729784f65b8a3853363dd39731a3986c92a2a97ec6c81`.
  - Clause 16, lines 348-354: "Every Owner-directed body of work must become a real, evidence-backed devkit ticket before implementation begins." and "The ticket must be created before the corresponding branch and pull request."
  - Clause 17, lines 358-378: each ticket identifies the seventeen listed items and stays specific enough to decide authority.
  - Clause 18, lines 382-395: the Agent must not narrow scope, drop a phase, replace an exhaustive audit with a partial sample, or report a subset as the full deliverable.
  - Clause 19, lines 407-427: work proceeds through the authorized steps, produces evidence, updates the ticket, reports the actual result, and does not invent a refusal when a lawful path exists.
  - Clause 20, lines 431-448: branching, meaningful commits, reviewable diffs and linked receipts are required; "Public landing pages and family-managed presentation surfaces must be produced through the approved family CUA/devkit process and applicable family prose and design registers."
  - Clause 46, lines 976-989: generated documentation preserves owner decisions, legal requirements, technical recommendations, open questions, observed evidence and agent interpretation; "A project-state statement contradicted by the authoritative sweep or source must be withdrawn and corrected."
  - Clause 49, lines 1027-1029: implementation and verification should be separated; the proposer is not the sole source of evidence.
  - Clause 83, lines 1889-1891: revision 1.2 is the contract of record.
- Own `F:/Documents/civilians/AGENTS.md`, read in full through the door, 14,709 bytes, blob `6fa3ce8121f3ca8fae00511c04d7f0982b730751`.
  - Line 19: "Read before inferring."
  - Line 38: Debian projects belong in the roster and no project is dropped by a desktop-only read.
  - Line 40: no descope of landing pages, tickets or branch-based development.
  - Line 45: "Landing pages are devkit generated: landing pages are built by the devkit and cua system with the family look and the full family prose registers, not hand-authored html".
  - Lines 84-85: "Work in this tree runs through the dev kit with a ticket. A direct local write is `work-outside-devkit` and stays unrun."
- `C:/Users/ala/Documents/shploingus-clean/AGENT-language.md`, read in full through the door, digest `blake3:40145546d10fb3e130474b88694ace7dc98e7b1e47ed229ee3587efa3b4cfc3a`.
  - Lines 5-8: internal reasoning is Chinese for this desk and the chain of thought stays exposed.
  - Lines 26-28 and 45-47: user-visible messages and the final answer are English.
  - Lines 51-66: tool output, commands, paths, identifiers and hashes stay exact.
- Rule of Three, verbatim from own AGENTS.md: "the third instance of a pattern should trigger refactoring and deduplication. The 1st and 2nd absolutely should not."

## What could be audited

The artifact body of `Civilians documentation in the legacy threads`, revision 3, is not on disk. The attachment named by the ticket, `probes/2026-12-15-ruan-doc-audit/civilians-doc-artifact.md`, is absent. The artifact tab id `01a27c02-5cfc-76ff-8081-fd6dc02abc42` appears in the local Freebuff records, but the Freebuff IndexedDB cache holds no `create_artifact` body for it.

The claim register below is therefore rebuilt from Buffy's own Freebuff run records, quoted with line numbers: `probes/2026-12-15-ruan-doc-audit/rec-4eaac7c9.txt` lines 42, 82, 98-100, and the brief at `probes/2026-12-15-ruan-doc-audit/rec-0d60c0ad.txt` lines 12-16. The exact prose of the artifact was not read. The counts below count this register, not unread artifact sentences. The corrected page states only facts checked against door reads.

## Confirmed claims (20)

Door fetch of `origin/main` recorded in `probes/2026-12-15-ruan-doc-audit/fetch.json`: `old_head` `4c58e0592f1fec8eee476a3c7014f457d8f3bdcc`, `new_head` `6ed57929eea51d34143fc4dbd26dd11e7d7d6be5`. The base worktree at `F:/Documents/civilians/lives/ruan/civilians-doc-audit` has HEAD `6ed57929eea51d34143fc4dbd26dd11e7d7d6be5`, subject `Merge prose debt: contract to zero findings at the gate`.

| # | Claim checked | Door read result |
|---|---|---|
| C1 | Main commit is `6ed57929eea51d34143fc4dbd26dd11e7d7d6be5` | Matches worktree HEAD and fetch `new_head` |
| C2 | Main tree has 410 blobs | `git ls-files` count is 410 |
| C3 | `README.md` is 3,930 B, blob `994d0dc2601c1c032e831e2425981256354e2661` | Blob hash and `git cat-file -s` size match |
| C4 | `AGENTS.md` is 14,709 B, blob `6fa3ce8121f3ca8fae00511c04d7f0982b730751` | Blob hash and size match |
| C5 | `contracts/civilians_game_contract.md` is 61,931 B, blob `a73656a279f2b697cb6f777ff52eff8ab6fa2eef` | Blob hash and size match |
| C6 | `contracts/development_contract.md` is 78,303 B, blob `27286753494db9e4920920aefa0281b64bda5bc0` | Blob hash and size match |
| C7 | `docs/meridian-revision.md` is 835 B, blob `92c3b242569b0d3fc022a470475778f99c149b39` | Blob hash and size match |
| C8 | `docs/evidence/` has 265 files | `git ls-files docs/evidence` count is 265 |
| C9 | Evidence `png` count is 131 | Extension count is 131 |
| C10 | Evidence `json` count is 47 | Extension count is 47 |
| C11 | Evidence `txt` count is 68 | Extension count is 68 |
| C12 | Evidence `md` count is 14 | Extension count is 14 |
| C13 | Evidence `log` count is 5 | Extension count is 5 |
| C14 | Text documents count is 87 | `14 md + 68 txt + 5 log = 87`; JSON excluded |
| C15 | Thread `7d8d2038` has title `Civilians — first-person blockout` | Desktop thread row at `office-threads.txt:34` |
| C16 | Thread `8b49385a` has title `Civilians — first-person blockout (Claude Code)` | Desktop thread row at `office-threads.txt:29` |
| C17 | Thread `b81245ed` has title `Civilians — Phase 0 on the desktop` | Desktop thread row at `office-threads.txt:31` |
| C18 | Thread `09826b50` has title `Civilians — player controller and prose CUA` | Desktop thread row at `office-threads.txt:26` |
| C19 | Thread `e41589db` has title `Civilians World Model — Sweep and Index` in `civilian-restore` | Desktop row at `office-db-deep.txt:120` |
| C20 | World-model files exist in `F:/Documents/civilian-restore` | `docs/world-model-index.json`, `docs/world-model/index.html`, `docs/world-model/index.pins.json`, `docs/world-model/contour.js`, `docs/world-model/contour.json`, `docs/world-model/contour-boot.js` exist; repo HEAD `107b2cedada8aff8c3657710056afb513d818891` |

Blob sizes above count LF bytes as stored in git. Door reads of the working tree count CRLF bytes and are larger for the same files: `README.md` 4011 B, `AGENTS.md` 14795 B, `contracts/civilians_game_contract.md` 63701 B, `contracts/development_contract.md` 80293 B, `docs/meridian-revision.md` 855 B.

## Wrong claims (1)

| # | Claim | What the record says |
|---|---|---|
| W1 | Thread `04d26aab-9967-423e-98c6-4cb5cc4645ec` is titled `Civilian Restore Popit-Shell Task` | Desktop `civilian-restore` database row in `probes/2026-12-15-ruan-doc-audit/office-db-deep.txt:118` says `"title":"Work on the civilian restore in the projects on my drives. This is an autonomous task. Start with th"`, project `F:\\Documents\\civilian-restore`. The title is truncated by the desktop database at `th`. The claimed title came from Buffy's run summary `rec-4eaac7c9.txt:99`, not from a door read. Corrected: the thread id exists, its recorded title is the long autonomous-task title. |

## Missing or unverified claims (12)

| # | Claim missing or unverified | Evidence and refusal |
|---|---|---|
| M1 | `71e8f398-7e26-4dd1-b562-3f79fc44e359` is a Phase 0 audit and prototype thread in brass-meridian on Dec 9 | Id is absent from all desktop project databases (`office-threads.txt`, `office-db-deep.txt`). No turn text was read. Door `chat` refuses `unknown-subcommand`. Buffy's note `rec-4eaac7c9.txt:99` and `find-threads.txt:61` says cloud brass-meridian, finished; not verified through a door turn read. |
| M2 | `71e8f398` outcome is `completed, push blocked, no Git credential` | Same refusal and absence. `find-threads.txt:61` is Buffy's cached note, not a turn read. Recorded unread, not empty. |
| M3 | `7d8d2038` outcome is `failed, not installed` | Desktop row says `turn_state":"idle"`, `last_turn_outcome":null`; `messages` table count is 0. No turn read. |
| M4 | `8b49385a` outcome is `failed, signed out` | Desktop row says `turn_state":"idle"`, `last_turn_outcome":null`; no turn read. |
| M5 | `b81245ed` outcome is `failed 503` | Desktop row says `turn_state":"idle"`, `last_turn_outcome":null`; no turn read. |
| M6 | `09826b50` outcome is `cancelled` | Desktop row says `turn_state":"idle"`, `last_turn_outcome":null`; no turn read. |
| M7 | `e41589db` wrote `docs/world-model-index.json`, `docs/world-model/index.html`, `index.pins.json` and contour files | The files exist (C20), but thread turns were not read; authorship cannot be tied to the thread from the door read. Desktop `civilian-restore` store has 4 threads and 0 messages. |
| M8 | The artifact lists eight legacy threads | Brief line 12 says `eight legacy threads`; brief line 16 names seven ids: `71e8f398`, `7d8d2038`, `8b49385a`, `b81245ed`, `09826b50`, `e41589db`, `04d26aab`. The artifact body is unread, so the eighth entry and the count are unverified. |
| M9 | Related thread `a26e3aa7-987b-4fcb-a1d1-2e56607b3a65` (`Legacy threads — all the civilians documentation`) has turn evidence | Desktop row exists at `office-threads.txt:5`; Buffy record `rec-4eaac7c9.txt:63` says `stopped/cancelled by me at 16:17`; turns are unread. |
| M10 | Related thread `c464c78b-5d3a-4d8d-8912-3bb6db71314a` (`Documentation — every single step, in thinking and in tooling`) has turn evidence | Desktop row exists at `office-threads.txt:6`; Buffy record `rec-4eaac7c9.txt:81` quotes its reply: `Still not connected: this thread has no devkit door tool surface` (turn `8bc85c7f`); turns are unread. |
| M11 | The artifact had a writer run, a prose gate pass and an independent audit | Buffy's own record `rec-4eaac7c9.txt:42` says `answer: no (11 long-dash lines, no writer, no gate run, no audit; only 3 of 8 listed threads had turns read)`. No writer or gate receipt for revision 3 exists. |
| M12 | Every turn of every involved thread was read | No turn text was read from the door. Door `lifestream` prints only `usage: devkit-example lifestream --say <text> [--to <name>] --as <roster-key> --ticket <id>`; door `collab` prints only `usage: devkit-example collab --post <text> --as <roster-key> --ticket <id>`. `T-TAMSIN-0002.md:100` records: `No chat store is reachable through the door for a cloud chat id such as cloud:7fa97775-...; the turns live in the harness store outside the declared roots.` Line 103 records: `Chat-read gap marlowe-chat-read-verb-absent stays as written, confirmed by Buffy; no new store or client.` |

### Door refusal outputs, exact

Door command `devkit-example chat --ticket <T-RUAN-0012>`:

```text
REFUSED unknown-subcommand: `chat` is not a subcommand; the subcommands are: verify, selftest, stream, mcp, film, launcher, note, judge, audit, hash, browser, device, envelope, fetch, page, record, keygen, prove-write, write, read, list, search, script, program-refresh, run, lock-temp, replace, repo-check, gate, commit, contour, stack, stills, player, sweep, window, scan, debian-read, debian-run, debian-write, remove, remove-tree, desk, remove-list, debian-store, debian-publish, rename, index-add, index-drop, retire, restore, claim-rename, collab, lifestream, drift, life, cua, index-reset, worktree, push, run-log, merge, language, endpoint, ticket, issue, server, scope
```

Door command `devkit-example sync --ticket <T-RUAN-0012>`:

```text
REFUSED unknown-subcommand: `sync` is not a subcommand; the subcommands are: verify, selftest, stream, mcp, film, launcher, note, judge, audit, hash, browser, device, envelope, fetch, page, record, keygen, prove-write, write, read, list, search, script, program-refresh, run, lock-temp, replace, repo-check, gate, commit, contour, stack, stills, player, sweep, window, scan, debian-read, debian-run, debian-write, remove, remove-tree, desk, remove-list, debian-store, debian-publish, rename, index-add, index-drop, retire, restore, claim-rename, collab, lifestream, drift, life, cua, index-reset, worktree, push, run-log, merge, language, endpoint, ticket, issue, server, scope
```

### Session archive and desktop database reads

- Session archive census through the door program `F:/Documents/systems_orchestration_manager/probes/build/session-archive.exe` is in `probes/2026-12-15-ruan-doc-audit/archive-census.json`: `stores:16`, `threads:66`, `messages:364`, `user_messages:183`, first `2026-10-06T11:00:08Z`, last `2026-12-02T22:28:17Z`. Four stores answered `copy-failed`: `ala_civ_bots_prototype`, `ala_package_designer`, `openlock`, `shploingus-clean`. Store `civilian-restore-b95c19d1-6a40-4a58-aa97-b13aa0a5486d` has `threads:4`, `messages:0`.
- Exported archive threads `probes/2026-12-15-ruan-doc-audit/archive-threads.txt` show `messages 3782 threads 35`; none of the nine ids in this report appears in that export.
- Desktop project databases have `messages` table count 0 in the office and civilian-restore stores; every named row there has `turn_state":"idle"` and `last_turn_outcome":null`. The id `71e8f398` is absent from all desktop project databases.
- No Debian-side read was performed directly. The Debian chat-read gap is recorded, not routed around.

## Every legacy thread, read or unread for turns

No thread below had any turn text read through the door. Metadata reads are named; all turn content stays unread, never empty.

| Thread id | Recorded title or id result | Turn status | Outcome or source claim status |
|---|---|---|---|
| `71e8f398-7e26-4dd1-b562-3f79fc44e359` | Absent from desktop databases; `chat`/`sync` unknown-subcommand | Unread | M1, M2: brass-meridian Dec 9 completed push-blocked claim unverified |
| `7d8d2038-531e-492a-8ece-c80e5eae8319` | `Civilians — first-person blockout`, office | Unread | M3: failed not-installed claim unverified |
| `8b49385a-72f7-48ed-85df-4c7ffc1d5e8b` | `Civilians — first-person blockout (Claude Code)`, office | Unread | M4: failed signed-out claim unverified |
| `b81245ed-7f48-4f61-9eb7-00bd958b11b1` | `Civilians — Phase 0 on the desktop`, office | Unread | M5: failed 503 claim unverified |
| `09826b50-4eb0-4dd3-9106-7e28a5996a9e` | `Civilians — player controller and prose CUA`, office | Unread | M6: cancelled claim unverified |
| `e41589db-34eb-4f54-99a4-89c8472d7037` | `Civilians World Model — Sweep and Index`, civilian-restore | Unread | M7: authorship and outcome unverified, files exist |
| `04d26aab-9967-423e-98c6-4cb5cc4645ec` | Recorded title is the long autonomous-task title, civilian-restore | Unread | W1: claimed `Civilian Restore Popit-Shell Task` title is wrong |
| `a26e3aa7-987b-4fcb-a1d1-2e56607b3a65` | `Legacy threads — all the civilians documentation`, office | Unread | M9: related; Buffy stopped/cancelled it; turns unread |
| `c464c78b-5d3a-4d8d-8912-3bb6db71314a` | `Documentation — every single step, in thinking and in tooling`, office | Unread | M10: related; recorded reply says no devkit door tool surface |

## Corrected document, writer and gate

- Writer location: `F:/Documents/popit-shell/tools/landing_publish.py`, schema `popit-shell.landing-project/1`, popit-shell HEAD `cec156ec40a4d7469b7e4839a1801557265cbe97` with the project-content writer files present in that checkout.
- Writer CLI attempt with `--name ruan-civilians-doc-audit --ticket T-RUAN-0012 --project-content ...` refused before the project-content path:

```text
landing-machine-absent: /api/axis/system did not answer at http://127.0.0.1:8787
```

- I did not edit the writer, the gate or any rendered HTML. The writer's project-content functions were invoked in their fixed order by `probes/2026-12-15-ruan-doc-audit/corrected-document/run_writer_at_pin.py`: `landing_project.load`, `landing.prose_check` on `landing_project.texts`, then `landing_project.render`. The writer prose check reported `passed`.
- The writer's `cards` and `numbers` markup puts adjacent tags on one rendered line. The pinned gate reads that as `read-aloud: spacing` with detail `'  '`. I did not edit the HTML. I moved every fact into `run_lines`, which renders one text line per string, and re-rendered through the writer. Every string stayed inside the writer and gate budgets.
- Corrected project content: `corrected-document/landing-project.json`.
- Corrected page: `corrected-document/index.html`, rendered by the writer, not hand-authored.
- Prose requests for the drawn surface: `corrected-document/prose-requests.json` with `{"requests":[{"whole_surface":true}]}`.
- Final pinned gate command is in `gate-command.txt` beside this report. Its exact JSON result is in `gate-result.json`: `state` pass, `findings` 0, `prose_files` 1, `copy_strings` 52, `prose_strings` 52.

## Ticket and branch

- Ticket: `F:/Documents/civilians/tickets/T-RUAN-0012.md`. Audit-start digest `blake3:4bbd57151ca4aaa655bc2e3f2794cc5ca0e94c168315cadf0cf6bf1125e65a68`; completion update digest `blake3:3700b1f6b0ab2ba724a89a8dd2c909547376feb5c7c1d77429fda78c6b4dee4a`. The ticket update records the branch, head, push route, gate result and commits.
- Issue: `alacripose/systems_orchestration_manager#66`.
- Branch: `ruan/civilians-doc-audit`, worktree `F:/Documents/civilians/lives/ruan/civilians-doc-audit`, base `6ed57929eea51d34143fc4dbd26dd11e7d7d6be5`.
- No commit on main. No pull request opened. Push goes through the door push route.

## Needs from Buffy and body essentials

- Need: the artifact body or a door-readable copy of revision 3, to compare exact sentences against this register.
- Need: a door chat-read route or Marlowe-exposed stream read for cloud chat ids, so the nine threads can move from unread turn-by-turn to read turn-by-turn.
- Body essentials: the audit was done from door reads, the git base, the local archive census and Buffy's own run records. Where the record could not answer, this report says unread and names the refusal.
