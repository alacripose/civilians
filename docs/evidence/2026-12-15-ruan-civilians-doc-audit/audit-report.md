# Independent audit: Civilians documentation in the legacy threads, revision 3

Auditor: Ruan, independent civilian. Ticket: T-RUAN-0012 at `F:/Documents/civilians/tickets/T-RUAN-0012.md`. Issue: `alacripose/systems_orchestration_manager#66`. Branch: `ruan/civilians-doc-audit`. Base commit: `6ed57929eea51d34143fc4dbd26dd11e7d7d6be5`. Date: 2026-12-16.

## Owner words, verbatim

Ala, 2026-12-15:

> Does this doc artifact actually pass the prose registers and have the independant agent audit from the complete family projects with your evidence from every thread that  was involved?

## Fixture notation at audit start

This audit opens with the permanent fixture notation from `F:/Documents/systems_orchestration_manager/AGENTS.md`, read through the door: 55,274 bytes, digest `blake3:ff9144c4b0adc28cc1aeed44eeca47f3533b143e346366d639c1502298a2b66a`, lines 1-139. The fixture block starts `**family-permanent-fixture:begin**` and ends `**family-permanent-fixture:end**`. Its header digest is `blake3:dfeae584bb2b6a1f09a4615f2e2d6874be86f3eae7ac5e39d37fb83ccae9ae3a` at line 138.

Quoted fixture clauses that govern this audit:

- Line 5: `**Work surface:** family work is not authorized outside Code mode or without the dev kit.`
- Line 52: `**Debian side is in the roster:** ... A roster, audit, sweep or fixture that reads only the desktop's drives is `debian-projects-ignored`, a collision. ...`
- Line 72: `**Auditors:** every audit begins with this permanent fixture notation and runs these checks every time: (1) the fixture block and its header digest; (2) the full family roster, including the Debian-side projects; (3) the exhaustive `probes/sweep.json` digest and stage states; (4) transport — every surface is HTTPS/TLS, and an unauthorized bare HTTP listener is `bare-http-surface`, not a result; (5) signatures — the work record carries a BLAKE3 content identity and two distinct Ed25519 signatures over the same record, so one signature is `signature-absent` and one key used twice is `signature-not-dual`; and (6) the audit report states every check as pass or refused with its evidence path and digest.`
- The older copy at `F:/Documents/civilians/AGENTS.md` line 66 says: `**Exhaustive sweep:** `probes/sweep.json` digest `blake3:f7d9536b42c4`, 55 projects, security checks 9/55; stage states: a-engine-tunnel-session=held, b-civ01-store=held, c-popit-package-and-desk=held.` The working `systems_orchestration_manager` fixture line 136 says 56 projects and digest `blake3:0238ed90c7ce`; both fixture lines are compared with the current file in check 3 below.

## Authority read through the door

- `F:/Documents/systems_orchestration_manager/AGENTS.md`, read in full through the door, 55,274 bytes, digest `blake3:ff9144c4b0adc28cc1aeed44eeca47f3533b143e346366d639c1502298a2b66a`, 572 lines. Line 72 carries the auditor checks quoted above.
- `F:/Documents/civilians/AGENTS.md`, read in full through the door, 14,709 bytes, digest `blake3:0bf6684ec7c20e27af0d04249f50e1f85b81b01aa2bbd9c94d50930527ccc361`, 86 lines. Line 19: `Read before inferring.` Lines 84-85: `Work in this tree runs through the dev kit with a ticket. A direct local write is `work-outside-devkit` and stays unrun.`
- `F:/Documents/civilians/contracts/development_contract.md`, revision 1.2, digest `blake3:ac4a8497980eeeb4cd2729784f65b8a3853363dd39731a3986c92a2a97ec6c81`.
  - Clause 16, lines 348-354: `Every Owner-directed body of work must become a real, evidence-backed devkit ticket before implementation begins.` and `The ticket must be created before the corresponding branch and pull request.`
  - Clause 18, lines 382-395: the Agent must not narrow scope, drop a phase, replace an exhaustive audit with a partial sample, or report a subset as the full deliverable.
  - Clause 19, lines 407-427: work proceeds through the authorized steps, produces evidence, updates the ticket, reports the actual result, and does not invent a refusal when a lawful path exists.
  - Clause 20, lines 431-448: branching, meaningful commits, reviewable diffs and linked receipts; `Public landing pages and family-managed presentation surfaces must be produced through the approved family CUA/devkit process and applicable family prose and design registers.`
  - Clause 46, lines 976-989: `A project-state statement contradicted by the authoritative sweep or source must be withdrawn and corrected.`
  - Clause 49, lines 1027-1029: implementation and verification should be separated; the proposer is not the sole source of evidence.
- `C:/Users/ala/Documents/shploingus-clean/AGENT-language.md`, read in full through the door, digest `blake3:40145546d10fb3e130474b88694ace7dc98e7b1e47ed229ee3587efa3b4cfc3a`. Lines 26-28 and 45-47: user-visible messages and the final answer are English. Lines 51-66: tool output, commands, paths, identifiers and hashes stay exact.
- Rule of Three, verbatim from own AGENTS.md: `the third instance of a pattern should trigger refactoring and deduplication. The 1st and 2nd absolutely should not.`

## Auditor notation checks

| Check | Result | Evidence path and digest |
|---|---|---|
| 1. Fixture block and header digest | **Pass** | `F:/Documents/systems_orchestration_manager/AGENTS.md`, door read digest `blake3:ff9144c4b0adc28cc1aeed44eeca47f3533b143e346366d639c1502298a2b66a`, 55,274 bytes, 572 lines; fixture lines 1-139; header digest at line 138 `blake3:dfeae584bb2b6a1f09a4615f2e2d6874be86f3eae7ac5e39d37fb83ccae9ae3a`; door read copy `probes/2026-12-15-ruan-doc-audit/door-read-som-AGENTS.json` digest `blake3:279c798a17a8f46b892ce6887d3238c81ae508d6ebf79944fb955ccc0f489c1e`. |
| 2. Full family roster, including Debian-side projects | **Pass for inclusion; count discrepancy recorded in check 3** | AGENTS.md lines 74-132, digest `blake3:ff9144c4b0adc28cc1aeed44eeca47f3533b143e346366d639c1502298a2b66a`: 56 desktop entries at lines 75-130 plus 3 Debian-side entries at line 132 (`debian-popit-shell`=`<debian>/home/<user>/civilian-restore`, `debian-cua-devkit`=`<debian>/home/<user>/cua-devkit`, `debian-popit-driver`=`<debian>/home/<user>/popit-driver`), 59 named roots total. No project was dropped. Header line 136 says 56 projects while the list holds 59 roots and the sweep declares 61 projects. |
| 3. Exhaustive `probes/sweep.json` digest and stage states | **REFUSED (mismatch)** | Door read of `F:/Documents/systems_orchestration_manager/probes/sweep.json`: 179,357,273 bytes, 3,852,395 lines, door digest `blake3:7fb1ab2606771b89ecebf4b8c11b95d37492a415dd87a7bf7158ce2e71740213`, recorded in `probes/2026-12-15-ruan-doc-audit/door-read-sweep-som.meta.json` digest `blake3:7a204c5a4c7149d9340ad07cdd5c99db36d08cc47ff3f721530b22d5ceadc91e`. The file's internal `digest` is `blake3:cfc680bad254dca18a50163c9ef586fec24c8a13af56fcbd6a71d76f6cceb6b8`; `projects_declared` is 61, `complete` is true, `totals.projects_swept` is 58, `totals.unreadable` is 9 (including the 3 Debian projects refused `debian-transport-absent`), `findings` has 1 row (`cargo-manifest-absent`). AGENTS.md lines 136 and 411 say `probes/sweep.json` digest `blake3:0238ed90c7ce`, 56 projects, security checks 9/56. That digest and count do not match the current file; the check is not pass. Stage states are declared only in AGENTS.md lines 136 and 411: `a-engine-tunnel-session=held`, `b-civ01-store=held`, `c-popit-package-and-desk=held`; no `stages` key is present in the current `probes/sweep.json`, and door list of `F:/Documents/systems_orchestration_manager/probes/stages` refused `list-failed` (`probes/2026-12-15-ruan-doc-audit/door-list-stages.json` digest `blake3:001674da27e156c08b6d7fe6442c161d67e477f8ff69cf38f6b09dfa74067019`). |
| 4. Transport | **Pass** | Remote is `https://github.com/alacripose/civilians.git` (`git remote -v`; worktree origin fetch/push both HTTPS); door fetch stderr `From https://github.com/alacripose/civilians` in `probes/2026-12-15-ruan-doc-audit/fetch.json` digest `blake3:e7fd6faa94c3fc4cb6984ced3e124530eb2fe3ac8136cd5c0aa7725c9330a578`. No bare HTTP listener was started or used as a result. The writer CLI's loopback probe to `http://127.0.0.1:8787` did not answer (`landing-machine-absent`, `probes/2026-12-15-ruan-doc-audit/writer-cli-refusal.txt` digest `blake3:38809cca6e06ca46a43bf6b9ac95c38ab76ae5b3242852dfae6b4c759df9d5e4`); corrected page is a local file only. |
| 5. Signatures and content identity | **Pass** | `probes/2026-12-15-ruan-doc-audit/audit-report-3.proof.json` digest `blake3:2617dec8cc20c857181446a7d1408c0dacbeccf9a679c40695d2fbecc6699036` carries claim content digest `blake3:41088cfb0196407c6df2cf7f05f9f5b04549652e54c9425947e46a60a188a48d`, two distinct signers `948e63587cc1458655d463ad81afd01bd4cdb36b82fd949935bd0bedeb41f0e6` and `accc01dd6f2a8abb4ae98b73609311aa7e39527c8c37866d75130944bfbdb591`, and two signatures over the same claim. `commit3.proof.json` digest `blake3:cf2dc1facb48228bb602cf8337161b05e4b02ea818286c76d28a1c5ede5c31d0` and `ticket-update.proof.json` digest `blake3:21d988e1d6322097ef9d9841c59351b1298ca552abbebe4f9e53e2b067e7c90f` carry the same two distinct signers. The door write proof for this report is `probes/2026-12-15-ruan-doc-audit/audit-report-5.proof.json`, with its BLAKE3 content identity in the signed claim and two distinct signers; commit proof for this revision is `probes/2026-12-15-ruan-doc-audit/commit5.proof.json`. |
| 6. Report states every check with path and digest | **Pass** | This section records checks 1-6 as pass or refused with evidence paths and digests. This file's door write proof is `probes/2026-12-15-ruan-doc-audit/audit-report-5.proof.json`; its content digest is in that proof's claim. |

## What was audited

The attached `doc-artifact-rev3.md` body of artifact `01a27c02-5cfc-76ff-8081-fd6dc02abc42`, revision 3, is 6,924 bytes and its copy in `probes/2026-12-15-ruan-doc-audit/doc-artifact-rev3.md` has digest `blake3:ef4e881b36bcba54efeea8d43341e3e16f62fcf51f4584d7b4f40a7d334dd4b8`. I treat it as Buffy's read material; I did not edit it.

Counting method: I count every sentence, bullet-fragment and table-row claim in the body; a bullet that carries two sentences or two distinct claims counts as two. The title, section headings and the provenance line (`Revision 3 ... copied verbatim by Buffy on 2026-12-16.`) are not counted as project claims. The 87 appendix bullets are checked as one claim against the tree; the 87 paths match line for line. Total substantive claims: **42**: **26 confirmed**, **2 wrong**, **14 unverified**.

The earlier audit in this branch counted a rebuilt register, not the body, and reported 20 confirmed, 1 wrong (`04d26aab` title) and 12 missing. Those counts are superseded for the artifact by the body counts above. The `04d26aab` finding is re-checked and withdrawn below.

## Sentence-by-sentence audit of the body (42 claims)

Evidence abbreviations: base `6ed` = `6ed57929eea51d34143fc4dbd26dd11e7d7d6be5`; `office-threads.txt` digest `blake3:8d7d3f1d65cfa11c2583ea90d9430a3fa1d544c7249e8404b72606d048dce556`; `office-db-deep.txt` digest `blake3:b643421da8f2c6a5b92f56addc150290c048d7a2741348c1af80b125ccf9f909`; `rec-4eaac7c9.txt` digest `blake3:5f555e1a34945eb55993d838c233af12f74463629ece7c80c8ff144c52fc92e2`; `find-threads.txt` digest `blake3:cf60f7188658f3cf89b87a8a13377f80a1e7ceb3c3654ced8bcab72bf5660c9e`; `archive-census.json` digest `blake3:54dd25d47e44e0b9a76f41c3e0c289eaa24ef04f337e5aaa2168d843af802dc7`.

| # | Sentence or claim as written | Verdict | Evidence path, line or digest |
|---|---|---|---|
| S1 | The Civilians game lives in `alacripose/civilians`, branch `main`, commit `6ed57929eea5` (15 Dec 2026). | **Confirmed** | Base commit `6ed57929eea51d34143fc4dbd26dd11e7d7d6be5`, `2026-12-15T13:35:28-07:00`; `fetch.json` new_head matches, digest `blake3:e7fd6faa...`; remote HTTPS. |
| S2 | It holds 5 main documents and an evidence folder with 265 files. | **Confirmed** | `git ls-tree -r 6ed` counts 5 named main documents and 265 files under `docs/evidence`. |
| S3 | Three old threads built it. | **Unverified** | Thread turns unread; door `chat`/`sync` refused `REFUSED unknown-subcommand`; desktop messages table 0; archive `archive-census.json` has no turn text for these ids; repo commits exist but no turn read ties them to the three threads. |
| S4 | Two old threads never started. | **Unverified** | `office-threads.txt:29,34` show `turn_state:"idle"` and `last_turn_outcome:null`; `office-db-deep.txt` count `messages 0`; turns unread, so absence of work is not proven. |
| S5 | One other old thread wrote the family world-model docs, not the game docs. | **Unverified** | Files exist in `civilian-restore` (S22/S6); authorship needs turns, which are unread; desktop `civilian-restore` store has 4 threads and 0 messages. |
| S6 | Those live in `alacripose/civilian-restore`. | **Confirmed** | Door reads of `docs/world-model-index.json` (`blake3:cdda30c1...`), `docs/world-model/index.html` (`blake3:da5dde9e...`), `docs/world-model/index.pins.json` (`blake3:24873fc3...`), `docs/world-model/contour.js` (`blake3:d0e3218f...`), `docs/world-model/contour.json` (`blake3:7fbbf262...`), `docs/world-model/contour-boot.js` (`blake3:9fff11a5...`); repo `civilian-restore` remote exists. |
| S7 | `71e8f398` — Civilians — Phase 0: audit and first-person prototype (9 Dec). | **Unverified** | Id absent from all desktop project databases (`office-threads.txt`, `office-db-deep.txt`); Buffy note `find-threads.txt:56,61,72` calls it `Civilians Phase 0: audit and first-person prototype`, cloud brass-meridian; no door turn read. |
| S8 | It read the design contract `CIVILIANS-001.md`, audited Brass Meridian, created the game repo, and committed the first blockout. | **Unverified** | Repo history has `6a7502c Initial commit`, `3dd18c0`, `9f438e1`, `243d822`; no turn read attributes them to `71e8f398`. |
| S9 | Push failed: no Git credential. | **Unverified** | `find-threads.txt:56,61,72` is Buffy's cached note: `blocked on the push credential`; no turn read. |
| S10 | `b81245ed` — Civilians — Phase 0 on the desktop (9-10 Dec). | **Confirmed** | `office-threads.txt:31`: title `Civilians — Phase 0 on the desktop`; `created_at` 1796835648771 and `updated_at` 1796919652891 span 9-10 Dec 2026. |
| S11 | It built the first-person blockout and added the first screenshots. | **Unverified** | Repo has `3dd18c0`, `9f438e1` and `243d822` (`docs: README ... four screenshots`); thread turns unread, so attribution is unverified. |
| S12 | It ended on a provider 503. | **Unverified** | `office-threads.txt:31` has `last_turn_outcome:null`; `office-db-deep.txt` messages 0; Buffy note `find-threads.txt:61` says `failed on Freebuff's free-model daily cap`, not 503. |
| S13 | `09826b50` — Civilians — player controller and prose CUA (10-11 Dec). | **Confirmed** | `office-threads.txt:26`: exact title; `created_at` 1796872052130 = `2026-12-10T03:07:32Z`, `updated_at` 1796969202187 = `2026-12-11T06:06:42Z`; dates are 10-11 Dec in UTC (9-10 Dec in Denver local time). |
| S14 | It grew the game through phases 1 to 8 and wrote the per-phase evidence and receipts. | **Unverified** | Git log reaches phase 8; `git ls-tree -r 6ed docs/evidence` has phase2-phase8 named files but no phase1-named evidence file; thread turns unread. |
| S15 | `7d8d2038` — Civilians — first-person blockout (Antigravity). | **Wrong** | `office-threads.txt:34` records title exactly `Civilians — first-person blockout`; no `(Antigravity)` suffix. |
| S16 | The Antigravity tool was not installed. | **Unverified** | `office-threads.txt:34` has `turn_state:"idle"`, `last_turn_outcome:null`; turns unread. |
| S17 | It wrote no docs. | **Unverified** | No turn text; desktop messages count 0; absence by this thread is not proven. |
| S18 | `8b49385a` — Civilians — first-person blockout (Claude Code). | **Confirmed** | `office-threads.txt:29`: title exact `Civilians — first-person blockout (Claude Code)`. |
| S19 | Local Claude Code was signed out. | **Unverified** | `office-threads.txt:29` has `turn_state:"idle"`, `last_turn_outcome:null`; turns unread. |
| S20 | It wrote no docs. | **Unverified** | No turn text; desktop messages count 0; absence by this thread is not proven. |
| S21 | `e41589db` — Civilians World Model — Sweep and Index (9 Dec). | **Confirmed** | `office-db-deep.txt:120` (title `Civilians World Model — Sweep and Index`, project `civilian-restore`, `created_at` 1796803256704 = 9 Dec 2026). |
| S22 | It wrote the sweep tool and the world-model index and page in `alacripose/civilian-restore`: `docs/world-model-index.json`, `docs/world-model/index.html`, `index.pins.json`, the contour files, and the audit records in `docs/`. | **Wrong** (path); authorship **Unverified** | `index.pins.json` does not exist at repo root or `docs/`: door reads of `F:/Documents/civilian-restore/index.pins.json` and `F:/Documents/civilian-restore/docs/index.pins.json` both refused `read-failed` (`The system cannot find the file specified. (os error 2)`). Actual file: `docs/world-model/index.pins.json`, door digest `blake3:24873fc39ea64f161a50e57dd8479c0190ab6641ce560063a8aa29e879dd7916`. World-model files and `docs/audit-threads-reading.md` (`blake3:3927c904...`) exist; thread authorship unread. |
| S23 | `README.md` — 3,930 B. | **Confirmed** | Git blob `994d0dc2601c1c032e831e2425981256354e2661`, 3,930 LF bytes at base `6ed`; door read working tree is 4,011 CRLF bytes (`door-read-readme.json` digest `blake3:7b769e8b...`). |
| S24 | Run command, controls, and what the prototype does not do. | **Confirmed** | `README.md` lines 7-52: `## Run`, `## Controls`, `## What it does not do`. |
| S25 | `AGENTS.md` — 14,709 B. | **Confirmed** | Git blob `6fa3ce8121f3ca8fae00511c04d7f0982b730751`, 14,709 LF bytes at base `6ed`. |
| S26 | Project rules for agents in the game repo. | **Confirmed** | Game `AGENTS.md` lines 1-6 and section `# AGENTS.md — the contracts tree` carry agent rules. |
| S27 | `contracts/civilians_game_contract.md` — 61,931 B. | **Confirmed** | Git blob `a73656a279f2b697cb6f777ff52eff8ab6fa2eef`, 61,931 LF bytes at base `6ed`. |
| S28 | The authorised game design and development contract. | **Confirmed** | Game contract lines 1-8: `First-Person Horror Game — Development and Design Contract`, `Document status: Authorized design contract`. |
| S29 | `contracts/development_contract.md` — 78,303 B. | **Confirmed** | Git blob `27286753494db9e4920920aefa0281b64bda5bc0`, 78,303 LF bytes at base `6ed`. |
| S30 | The family development contract carried with the game. | **Confirmed** | File lines 1-8: `FIRST-PERSON HORROR PROJECT / LEGAL BASELINE AND AGENT OPERATIONS CONTRACT`, `Revision: 1.2`, companion to the game design contract. |
| S31 | `docs/meridian-revision.md` — 835 B. | **Confirmed** | Git blob `92c3b242569b0d3fc022a470475778f99c149b39`, 835 LF bytes at base `6ed`. |
| S32 | The Brass Meridian revision that was audited. | **Unverified** | `docs/meridian-revision.md` lines 3-8 say the work `was written against Brass Meridian at this revision` (`ba01b7b0ae037f5bff465bb3bba769a30bb7b198`); it does not say audited, and no turn read proves an audit. |
| S33 | `docs/evidence/` holds 265 files: | **Confirmed** | `git ls-tree -r 6ed docs/evidence` count 265. |
| S34 | Screenshots (`.png`): 131. | **Confirmed** | Extension count at base `6ed`: `131 png`. |
| S35 | Receipts and probes (`.json`): 47. | **Confirmed** | Extension count at base `6ed`: `47 json`. |
| S36 | Notes and door proofs (`.txt`): 68. | **Confirmed** | Extension count at base `6ed`: `68 txt`. |
| S37 | Phase notes and acceptance records (`.md`): 14. | **Confirmed** | Extension count at base `6ed`: `14 md`. |
| S38 | Playthrough logs (`.log`): 5. | **Confirmed** | Extension count at base `6ed`: `5 log`; 131+47+68+14+5 = 265. |
| S39 | I have not yet re-read every turn of the three working threads to catch a document that was described but never committed. | **Confirmed** | Buffy record `rec-4eaac7c9.txt:42`: `only 3 of 8 listed threads had turns read`; matches the unread-thread record below. |
| S40 | The repo tree shows what landed. | **Confirmed** | Git tree at base `6ed` tracks 265 evidence files and the 5 main documents; commit log shows the landed history. |
| S41 | The `2026-12-15-ruan-*` files in `docs/evidence/` came from Ruan's prose work today, not from a legacy thread. | **Confirmed** | Base `6ed` tracks 15 paths matching `2026-12-15-ruan`; commits `b62d11f`, `7ad94a1`, `f9d3007`, `a74e2f2`, `087f6cd`, `2dffe55` are 2026-12-15 Ruan prose-work commits. |
| S42 | Appendix: every text file in `docs/evidence` (87). | **Confirmed** | `probes/2026-12-15-ruan-doc-audit/appendix-body.txt` and `text-files-base.txt` both have 87 lines and digest `blake3:d1097e56853862a3ddbf461a5f8e2dca677c8f1d9cf13266d8469eea75f43fac`; `diff -q` reports no difference. |

Clarification (not counted wrong): body sizes are LF bytes as stored in git; door reads of the working tree count CRLF and are larger (`README.md` 4,011 B, `AGENTS.md` 14,795 B, `contracts/civilians_game_contract.md` 63,701 B, `contracts/development_contract.md` 80,293 B, `docs/meridian-revision.md` 855 B). S13's date range is confirmed in UTC; in Denver local time the 09826b50 timestamps are 9-10 Dec, so add `UTC` if that is the intended reading.

## Re-check of `04d26aab` against the body

The attached revision 3 body does not mention `04d26aab` anywhere. It names six legacy thread ids only: `71e8f398`, `b81245ed`, `09826b50`, `7d8d2038`, `8b49385a`, `e41589db`. It makes no claim about `04d26aab`, gives no title for it and does not contain `Civilian Restore Popit-Shell Task`.

Therefore the earlier wrong-claim finding W1 is **withdrawn** as an artifact finding: W1 came from Buffy's run summary `rec-4eaac7c9.txt:99`, not from the rev 3 body. The desktop record for `04d26aab` still shows the long autonomous-task title at `office-db-deep.txt:118` (truncated at `th`, project `F:\\Documents\\civilian-restore`), but that is a record fact about the thread, not a sentence in this body. The body's own thread count is six, not eight.

## Corrections list for Buffy to apply

| # | Exact body sentence or fragment | What it should say | Evidence |
|---|---|---|---|
| C-01 | `Three old threads built it.` (S3, line 9) | `Three legacy thread ids are listed below; the repository was built on main, but their turn text was not read, so their authorship of the build is unverified.` | Door `chat`/`sync` refused `REFUSED unknown-subcommand`; desktop `messages` count 0; archive census digest `blake3:54dd25d4...`. |
| C-02 | `Two old threads never started.` (S4, line 9) | `Two thread ids have desktop rows with turn_state idle and no recorded outcome; their turns were not read, so "never started" is unverified.` | `office-threads.txt:29,34` (`blocked` evidence digest `blake3:8d7d3f1d...`); `office-db-deep.txt` `messages 0` (`blake3:b643421d...`). |
| C-03 | `One other old thread wrote the family world-model docs, not the game docs.` (S5, line 10) | `The family world-model docs live in alacripose/civilian-restore; the thread attribution is unverified because turns were not read.` | Door reads of world-model files (S22); desktop `civilian-restore` store 4 threads, 0 messages. |
| C-04 | `` `71e8f398` — Civilians — Phase 0: audit and first-person prototype (9 Dec). `` (S7, line 16) | `` `71e8f398` — Civilians Phase 0: audit and first-person prototype (Buffy note: cloud brass-meridian, 9 Dec; turns unread; absent from desktop thread database). `` | `find-threads.txt:56,61,72` digest `blake3:cf60f718...`; absent from `office-threads.txt` and `office-db-deep.txt`. |
| C-05 | `It read the design contract CIVILIANS-001.md, audited Brass Meridian, created the game repo, and committed the first blockout.` (S8, line 16) | `The repo has its initial commit 6a7502c, the solid-box world 3dd18c0, the renderer 9f438e1 and docs plus four screenshots 243d822; no turn read ties them to 71e8f398.` | Repo history at base `6ed`; turns unread. |
| C-06 | `Push failed: no Git credential.` (S9, line 16) | `Buffy's note says push was blocked for lack of a Git credential; the thread turns were not read.` | `find-threads.txt:56,61,72` digest `blake3:cf60f718...`. |
| C-07 | `It built the first-person blockout and added the first screenshots.` (S11, line 17) | `The repo holds the first blockout commits and four screenshots (243d822); authorship by b81245ed is unverified because turns were not read.` | Repo log at base `6ed`; turns unread. |
| C-08 | `It ended on a provider 503.` (S12, line 17) | `Withdraw "provider 503": the desktop row records no outcome and zero messages, and Buffy's note says the thread failed on Freebuff's free-model daily cap, not a 503.` | `office-threads.txt:31` `last_turn_outcome:null`; `find-threads.txt:61`. |
| C-09 | `It grew the game through phases 1 to 8 and wrote the per-phase evidence and receipts.` (S14, line 18) | `The repo log reaches phase 8 and docs/evidence holds phase2 through phase8 named files; no phase1-named evidence file exists; authorship by 09826b50 is unverified because turns were not read.` | `git ls-tree -r 6ed docs/evidence`; repo log. |
| C-10 | `` `7d8d2038` — Civilians — first-person blockout (Antigravity). `` (S15, line 22) | `` `7d8d2038` — Civilians — first-person blockout. `` | `office-threads.txt:34` exact title `Civilians — first-person blockout`; digest `blake3:8d7d3f1d...`. |
| C-11 | `The Antigravity tool was not installed.` (S16, line 22) | `The desktop row is idle with no recorded outcome; turns were not read, so tool installation is unverified.` | `office-threads.txt:34`; turns unread. |
| C-12 | `It wrote no docs.` (S17, line 22) | `No turn text was read; desktop messages count is zero; absence of docs by this thread is unverified.` | `office-threads.txt:34`; `office-db-deep.txt` messages 0. |
| C-13 | `Local Claude Code was signed out.` (S19, line 23) | `The desktop row is idle with no recorded outcome; turns were not read, so sign-in state is unverified.` | `office-threads.txt:29`; turns unread. |
| C-14 | `It wrote no docs.` (S20, line 23) | `No turn text was read; desktop messages count is zero; absence of docs by this thread is unverified.` | `office-threads.txt:29`; `office-db-deep.txt` messages 0. |
| C-15 | `` It wrote the sweep tool and the world-model index and page in `alacripose/civilian-restore`: `docs/world-model-index.json`, `docs/world-model/index.html`, `index.pins.json`, the contour files, and the audit records in `docs/`. `` (S22, line 27) | `` The alacripose/civilian-restore tree holds docs/world-model-index.json, docs/world-model/index.html, docs/world-model/index.pins.json, docs/world-model/contour.js, docs/world-model/contour.json, docs/world-model/contour-boot.js and docs/audit-threads-reading.md; the thread attribution is unverified because turns were not read. `` | Door reads: `index.pins` actual path digest `blake3:24873fc3...`; root and docs path attempts `read-failed`; other world-model digests in S6/S22; `audit-threads-reading.md` digest `blake3:3927c904...`. |
| C-16 | `The Brass Meridian revision that was audited.` (S32, line 35) | `The Brass Meridian revision the work was written against (ba01b7b0ae037f5bff465bb3bba769a30bb7b198).` | `docs/meridian-revision.md` lines 3-8, blob `92c3b242...`; `README.md:81`. |

## Writer deviation record

Named deviation: **`writer-project-content-at-pin-after-landing-machine-absent`**.

Buffy's ruling of 2026-12-16 accepts, on the contract, using the pinned writer's own project-content functions in their fixed order at the pin after the writer CLI refuses `landing-machine-absent`; the deviation must carry the refusal text, the pin commit `3de8be73c521526792cc28bd4ebb726b8dbbe13e` and the passing gate result. It must never say the writer CLI ran.

- The writer CLI did not run its render. Its attempt refused with the exact text (also in `probes/2026-12-15-ruan-doc-audit/writer-cli-refusal.txt`, digest `blake3:38809cca6e06ca46a43bf6b9ac95c38ab76ae5b3242852dfae6b4c759df9d5e4`):

```text
landing-machine-absent: /api/axis/system did not answer at http://127.0.0.1:8787
```

- Pin commit `3de8be73c521526792cc28bd4ebb726b8dbbe13e` exists in `F:/Documents/prose-fundamentals` (`Carry BLAKE3 with the family instead of installing the package`, 2026-12-11T05:38:38-07:00). The gate file at that commit is `tools/family_prose_gate.py`, digest `blake3:ae140e084250e1c5afb970ae418187a3cae98e1e00d6928106b9d4d028673db3`; the copy run is `probes/2026-12-15-ruan-doc-audit/prose_gate_at_pin/family_prose_gate.py` with the same digest.
- The writer project-content functions were invoked in fixed order from `F:/Documents/popit-shell/tools` at writer checkout `cec156ec40a4d7469b7e4839a1801557265cbe97` (commit 2026-12-11T13:37:21-07:00; `landing_project.py` digest `blake3:244841afce7b28553e153ebf02db0e472cafeaea1fce6b9026be0601d80f9f64`, `landing_publish.py` digest `blake3:694266ce714ff52c008b55f91da08785dd24aa4c1e932fff29689ecbc0be3719`) by `probes/2026-12-15-ruan-doc-audit/corrected-document/run_writer_at_pin.py`: `landing_project.load`, `landing.prose_check` on `landing_project.texts`, then `landing_project.render`. The writer prose check reported `passed`. I did not edit the writer, the gate or any rendered HTML.
- Passing gate result at pin `3de8be...`: `probes/2026-12-15-ruan-doc-audit/gate-result-at-pin.json` digest `blake3:7e8e4c383da4f39fc6747581a257bc15e0459f2400806c861601ea6972dc202a` (committed copy `docs/evidence/2026-12-15-ruan-civilians-doc-audit/gate-result-at-pin.json`); state `pass`, code empty, prose_files 1, prose_strings 52, copy_strings 52, findings 0, exit 0; command and exit status in `gate-command-at-pin.txt`. The earlier probe copy at `probes/2026-12-15-ruan-contract/prose_gate_pin/family_prose_gate.py` is newer than the pin (diff adds `evidence_files` and the unasked-for register rule from `6c29cb3`); it also reported pass (`gate-result.json` digest `blake3:c4c962d1f6fad0120273dfa9714b51e9022c233f9570d9f38ca0872805a99d94`). The authoritative pin run is `gate-result-at-pin.json`.
- Corrected project content: `docs/evidence/2026-12-15-ruan-civilians-doc-audit/corrected-document/landing-project.json`; corrected page: `corrected-document/index.html`, rendered by the writer, not hand-authored; prose requests: `corrected-document/prose-requests.json`. The page's own rows record `Gate pin: 3de8be73...` and `Writer pin: cec156ec...`.

## Unread-thread record

Buffy's ruling of 2026-12-16: no chat-read route exists; do not build a substitute route, and do not describe a thread as empty. Record each thread as unread with the refusal name and the place looked.

Places looked: desktop project databases (`probes/2026-12-15-ruan-doc-audit/office-threads.txt` digest `blake3:8d7d3f1d...` and `office-db-deep.txt` digest `blake3:b643421d...`), session archive census (`archive-census.json` digest `blake3:54dd25d4...`: stores 16, threads 66, messages 364; four stores `copy-failed`: `ala_civ_bots_prototype`, `ala_package_designer`, `openlock`, `shploingus-clean`; `civilian-restore-b95c19d1...` has 4 threads and 0 messages), archive export (`archive-threads.txt`: 35 threads, 3782 messages, none of the nine ids), Buffy's own Freebuff chat list (nine ids not present per ruling), Buffy records `rec-4eaac7c9.txt` and `find-threads.txt`, and `T-TAMSIN-0002.md:100,103` (`marlowe-chat-read-verb-absent`). Door `chat` and `sync` both refused `REFUSED unknown-subcommand`; `lifestream` prints only `usage: devkit-example lifestream --say <text> [--to <name>] --as <roster-key> --ticket <id>`; `collab` prints only `usage: devkit-example collab --post <text> --as <roster-key> --ticket <id>`.

| Thread id | Recorded title or id result | Place looked | Turn status |
|---|---|---|---|
| `71e8f398-7e26-4dd1-b562-3f79fc44e359` | Absent from desktop databases; Buffy note titles `Civilians Phase 0: audit and first-person prototype` | Desktop DBs, archive census, Buffy records, `chat`/`sync` refusal | **Unread; turns not read, not described as empty** |
| `7d8d2038-531e-492a-8ece-c80e5eae8319` | `Civilians — first-person blockout`, office (`office-threads.txt:34`) | Same | **Unread; turns not read** |
| `8b49385a-72f7-48ed-85df-4c7ffc1d5e8b` | `Civilians — first-person blockout (Claude Code)`, office (`office-threads.txt:29`) | Same | **Unread; turns not read** |
| `b81245ed-7f48-4f61-9eb7-00bd958b11b1` | `Civilians — Phase 0 on the desktop`, office (`office-threads.txt:31`) | Same | **Unread; turns not read** |
| `09826b50-4eb0-4dd3-9106-7e28a5996a9e` | `Civilians — player controller and prose CUA`, office (`office-threads.txt:26`) | Same | **Unread; turns not read** |
| `e41589db-34eb-4f54-99a4-89c8472d7037` | `Civilians World Model — Sweep and Index`, civilian-restore (`office-db-deep.txt:120`) | Same | **Unread; turns not read** |
| `04d26aab-9967-423e-98c6-4cb5cc4645ec` | Long autonomous-task title, civilian-restore (`office-db-deep.txt:118`); not named in rev 3 body | Same | **Unread; turns not read** |
| `a26e3aa7-987b-4fcb-a1d1-2e56607b3a65` | `Legacy threads — all the civilians documentation`, office (`office-threads.txt:5`); related, not named in rev 3 body | Same | **Unread; turns not read** |
| `c464c78b-5d3a-4d8d-8912-3bb6db71314a` | `Documentation — every single step, in thinking and in tooling`, office (`office-threads.txt:6`); related, not named in rev 3 body | Same | **Unread; turns not read** |

## Refusals met, exact

Door command `devkit-example chat --ticket <T-RUAN-0012>`:

```text
REFUSED unknown-subcommand: `chat` is not a subcommand; the subcommands are: verify, selftest, stream, mcp, film, launcher, note, judge, audit, hash, browser, device, envelope, fetch, page, record, keygen, prove-write, write, read, list, search, script, program-refresh, run, lock-temp, replace, repo-check, gate, commit, contour, stack, stills, player, sweep, window, scan, debian-read, debian-run, debian-write, remove, remove-tree, desk, remove-list, debian-store, debian-publish, rename, index-add, index-drop, retire, restore, claim-rename, collab, lifestream, drift, life, cua, index-reset, worktree, push, run-log, merge, language, endpoint, ticket, issue, server, scope
```

Door command `devkit-example sync --ticket <T-RUAN-0012>`:

```text
REFUSED unknown-subcommand: `sync` is not a subcommand; the subcommands are: verify, selftest, stream, mcp, film, launcher, note, judge, audit, hash, browser, device, envelope, fetch, page, record, keygen, prove-write, write, read, list, search, script, program-refresh, run, lock-temp, replace, repo-check, gate, commit, contour, stack, stills, player, sweep, window, scan, debian-read, debian-run, debian-write, remove, remove-tree, desk, remove-list, debian-store, debian-publish, rename, index-add, index-drop, retire, restore, claim-rename, collab, lifestream, drift, life, cua, index-reset, worktree, push, run-log, merge, language, endpoint, ticket, issue, server, scope
```

Writer CLI: `landing-machine-absent: /api/axis/system did not answer at http://127.0.0.1:8787`.

Door read of `F:/Documents/civilian-restore/index.pins.json` and `F:/Documents/civilian-restore/docs/index.pins.json`: `read-failed`, detail `The system cannot find the file specified. (os error 2)`.

Door list of `F:/Documents/systems_orchestration_manager/probes/stages`: `list-failed`, path `F:\Documents\systems_orchestration_manager\probes\stages`.

Other command-form refusals met while probing, corrected immediately by using the declared path or flag: `hash-unreadable: --path` (the `hash` verb takes a positional path); `scope-out: F:\Documents\civilian-restore$spec is outside the office root and every declared project` (a malformed loop path; corrected to literal declared paths). No route around any refusal was used.

## Ticket, branch and push

- Ticket: `F:/Documents/civilians/tickets/T-RUAN-0012.md`; audit-start digest `blake3:4bbd57151ca4aaa655bc2e3f2794cc5ca0e94c168315cadf0cf6bf1125e65a68`; prior completion digest `blake3:3700b1f6b0ab2ba724a89a8dd2c909547376feb5c7c1d77429fda78c6b4dee4a`. This revision updates the ticket after the door push.
- Issue: `alacripose/systems_orchestration_manager#66`.
- Branch: `ruan/civilians-doc-audit`, worktree `F:/Documents/civilians/lives/ruan/civilians-doc-audit`, base `6ed57929eea51d34143fc4dbd26dd11e7d7d6be5`.
- Commit and push go through the Rust devkit door. PR `alacripose/civilians#11` stays open; no merge; no commit on main.

## Needs from Buffy

1. Apply or withdraw the 16 corrections above; the two wrong sentences are S15 (extra `(Antigravity)`) and S22 (wrong `index.pins.json` path), and the 14 unverified sentences need either withdrawal or turn evidence.
2. If thread authorship must be stated in the artifact, provide a door chat-read route; the nine ids remain unread, not empty.
3. Confirm the named deviation record's pin wording: `3de8be73...` is the gate pin in `prose-fundamentals`, while the writer project-content files used are at `popit-shell` checkout `cec156ec...`; both are recorded above so no reader has to guess.
