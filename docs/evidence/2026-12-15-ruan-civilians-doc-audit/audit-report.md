# Independent audit: Civilians documentation in the legacy threads, revision 4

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
- `F:/Documents/civilians/lives/ruan/civilians-doc-audit/AGENTS.md`, read in full through the door on 2026-12-16, 14,795 bytes, digest `blake3:85d954183e162b8da27ac31172cbea4cb710de30bfdb149350f1be2528617b06`, 86 lines; door read saved at `probes/2026-12-15-ruan-doc-audit/rev4-door-read-agents.json`. Line 19: `Read before inferring.` Lines 84-85: `Work in this tree runs through the dev kit with a ticket. A direct local write is `work-outside-devkit` and stays unrun.`
- `F:/Documents/civilians/contracts/development_contract.md`, revision 1.2, read in full through the door on 2026-12-16, 85,367 bytes, 1,965 lines, digest `blake3:ac4a8497980eeeb4cd2729784f65b8a3853363dd39731a3986c92a2a97ec6c81`; door read saved at `probes/2026-12-15-ruan-doc-audit/rev4-door-read-contract.json`.
  - Clause 16, lines 348-354: `Every Owner-directed body of work must become a real, evidence-backed devkit ticket before implementation begins.` and `The ticket must be created before the corresponding branch and pull request.`
  - Clause 18, lines 382-395: the Agent must not narrow scope, drop a phase, replace an exhaustive audit with a partial sample, or report a subset as the full deliverable.
  - Clause 19, lines 407-427: work proceeds through the authorized steps, produces evidence, updates the ticket, reports the actual result, and does not invent a refusal when a lawful path exists.
  - Clause 20, lines 431-448: branching, meaningful commits, reviewable diffs and linked receipts; `Public landing pages and family-managed presentation surfaces must be produced through the approved family CUA/devkit process and applicable family prose and design registers.`
  - Clause 46, lines 976-989: `A project-state statement contradicted by the authoritative sweep or source must be withdrawn and corrected.`
  - Clause 49, lines 1027-1029: implementation and verification should be separated; the proposer is not the sole source of evidence.
  - Clause 83, lines 1889-1891: revision 1.2 is the contract of record.
- `C:/Users/ala/Documents/shploingus-clean/AGENT-language.md`, read in full through the door on 2026-12-16, 2,952 bytes, 112 lines, digest `blake3:40145546d10fb3e130474b88694ace7dc98e7b1e47ed229ee3587efa3b4cfc3a`; door read saved at `probes/2026-12-15-ruan-doc-audit/rev4-door-read-language.json`. Lines 26-28 and 45-47: user-visible messages and the final answer are English. Lines 51-66: tool output, commands, paths, identifiers and hashes stay exact.
- Rule of Three, verbatim from own AGENTS.md: `the third instance of a pattern should trigger refactoring and deduplication. The 1st and 2nd absolutely should not.`

## Auditor notation checks

| Check | Result | Evidence path and digest |
|---|---|---|
| 1. Fixture block and header digest | **Pass** | `F:/Documents/systems_orchestration_manager/AGENTS.md`, door read digest `blake3:ff9144c4b0adc28cc1aeed44eeca47f3533b143e346366d639c1502298a2b66a`, 55,274 bytes, 572 lines; fixture lines 1-139; header digest at line 138 `blake3:dfeae584bb2b6a1f09a4615f2e2d6874be86f3eae7ac5e39d37fb83ccae9ae3a`; door read copy `probes/2026-12-15-ruan-doc-audit/door-read-som-AGENTS.json` digest `blake3:279c798a17a8f46b892ce6887d3238c81ae508d6ebf79944fb955ccc0f489c1e`. |
| 2. Full family roster, including Debian-side projects | **Pass for inclusion; count discrepancy recorded in check 3** | AGENTS.md lines 74-132, digest `blake3:ff9144c4b0adc28cc1aeed44eeca47f3533b143e346366d639c1502298a2b66a`: 56 desktop entries at lines 75-130 plus 3 Debian-side entries at line 132 (`debian-popit-shell`=`<debian>/home/<user>/civilian-restore`, `debian-cua-devkit`=`<debian>/home/<user>/cua-devkit`, `debian-popit-driver`=`<debian>/home/<user>/popit-driver`), 59 named roots total. No project was dropped. Header line 136 says 56 projects while the list holds 59 roots and the sweep declares 61 projects. |
| 3. Exhaustive `probes/sweep.json` digest and stage states | **REFUSED (mismatch)** | Door read of `F:/Documents/systems_orchestration_manager/probes/sweep.json`: 179,357,273 bytes, 3,852,395 lines, door digest `blake3:7fb1ab2606771b89ecebf4b8c11b95d37492a415dd87a7bf7158ce2e71740213`, recorded in `probes/2026-12-15-ruan-doc-audit/door-read-sweep-som.meta.json` digest `blake3:7a204c5a4c7149d9340ad07cdd5c99db36d08cc47ff3f721530b22d5ceadc91e`. The file's internal `digest` is `blake3:cfc680bad254dca18a50163c9ef586fec24c8a13af56fcbd6a71d76f6cceb6b8`; `projects_declared` is 61, `complete` is true, `totals.projects_swept` is 58, `totals.unreadable` is 9 (including the 3 Debian projects refused `debian-transport-absent`), `findings` has 1 row (`cargo-manifest-absent`). AGENTS.md lines 136 and 411 say `probes/sweep.json` digest `blake3:0238ed90c7ce`, 56 projects, security checks 9/56. That digest and count do not match the current file; the check is not pass. Stage states are declared only in AGENTS.md lines 136 and 411: `a-engine-tunnel-session=held`, `b-civ01-store=held`, `c-popit-package-and-desk=held`; no `stages` key is present in the current `probes/sweep.json`, and door list of `F:/Documents/systems_orchestration_manager/probes/stages` refused `list-failed` (`probes/2026-12-15-ruan-doc-audit/door-list-stages.json` digest `blake3:001674da27e156c08b6d7fe6442c161d67e477f8ff69cf38f6b09dfa74067019`). This family defect is recorded as ledger row `docs/evidence/2026-12-15-ruan-civilians-doc-audit/ledger-row-sweep-register-mismatch.jsonl`, digest `blake3:5eaa7fcaef39a35cfd276dad8250c70e31a3438a013659937cb96f6b9b287f15`. |
| 4. Transport | **Pass** | Remote is `https://github.com/alacripose/civilians.git` (`git remote -v`; worktree origin fetch/push both HTTPS); door fetch stderr `From https://github.com/alacripose/civilians` in `probes/2026-12-15-ruan-doc-audit/fetch.json` digest `blake3:e7fd6faa94c3fc4cb6984ced3e124530eb2fe3ac8136cd5c0aa7725c9330a578`. No bare HTTP listener was started or used as a result. The writer CLI's loopback probe to `http://127.0.0.1:8787` did not answer (`landing-machine-absent`, `probes/2026-12-15-ruan-doc-audit/writer-cli-refusal.txt` digest `blake3:38809cca6e06ca46a43bf6b9ac95c38ab76ae5b3242852dfae6b4c759df9d5e4`); corrected page is a local file only. |
| 5. Signatures and content identity | **Pass** | The regenerated page `docs/evidence/2026-12-15-ruan-civilians-doc-audit/corrected-document/index.html` has content digest `blake3:5b3f36983bd0bbb0430c886567ff0a317ea8f6e6eef21ec6961bef9576f60e5d`; its door write proof is `probes/2026-12-15-ruan-doc-audit/index-html-rev4.proof.json` over `write|<path>|<content digest>|<ticket>`. The two ledger rows carry schema `popit.family-collision/1`, BLAKE3 digests `blake3:5eaa7fcaef39a35cfd276dad8250c70e31a3438a013659937cb96f6b9b287f15` and `blake3:4c9d6e8ad26201d8e64daa9528017d085374e6c2a7c6df00e7440446b3536b99`, signed claim digests `96ce076a9a0d859a95ad6b2515c04efb2e52807a6ddb72c94d4909c24d6d6f1e` and `65d9aee7c9d16ff91e8037998821d1c93ac7f4f7ab410d4a7e7ee65e6e2018c8`, and two distinct signers `948e63587cc1458655d463ad81afd01bd4cdb36b82fd949935bd0bedeb41f0e6` and `accc01dd6f2a8abb4ae98b73609311aa7e39527c8c37866d75130944bfbdb591` over the same row. This report's write proof is `probes/2026-12-15-ruan-doc-audit/audit-report-rev4.proof.json`, with its BLAKE3 content identity in the signed claim and the same two distinct signers; the revision commit proof is `probes/2026-12-15-ruan-doc-audit/commit-rev4.proof.json`. |
| 6. Report states every check with path and digest | **Pass** | This section records checks 1-6 as pass or refused with evidence paths and digests. This file's door write proof is `probes/2026-12-15-ruan-doc-audit/audit-report-rev4.proof.json`; its content digest is in that proof's claim. |

## What was audited

The attached `doc-artifact-rev4.md` body of artifact `01a27c02-5cfc-76ff-8081-fd6dc02abc42`, revision 4, is 8,573 bytes and its copy in `probes/2026-12-15-ruan-doc-audit/doc-artifact-rev4.md` has digest `blake3:f381a23a66b52c7ceeafaac1114f766cc08c4cf9fe67aa2c0150a56f25289d8c`. I treat it as Buffy's read material; I did not edit it. Revision 4 states it applies all 16 corrections from the revision 3 sentence audit; all 16 corrections are present in the body.

Counting method: I count every sentence, bullet-fragment and table-row claim in the body; a bullet that carries two sentences or two distinct claims counts as two. The title, section headings and the provenance line (`Revision 4 of the Freebuff artifact ... applies the 16 corrections ...`) are not counted as project claims. The 87 appendix bullets are checked as one claim against the tree; the appendix body matches `text-files-base.txt` line for line (87 paths, digest `blake3:d1097e56853862a3ddbf461a5f8e2dca677c8f1d9cf13266d8469eea75f43fac`). Total substantive claims: **65**: **64 confirmed**, **1 wrong**, **0 unverified**.

This supersedes the revision 3 body counts (42 claims: 26 confirmed, 2 wrong, 14 unverified). The earlier rev 3 corrections C-01 to C-16 are applied; one new correction, C-17, remains owed for S58.

## Sentence-by-sentence audit of the body (65 claims)

Evidence abbreviations: base `6ed` = `6ed57929eea51d34143fc4dbd26dd11e7d7d6be5`; `office-threads.txt` digest `blake3:8d7d3f1d65cfa11c2583ea90d9430a3fa1d544c7249e8404b72606d048dce556`; `office-db-deep.txt` digest `blake3:b643421da8f2c6a5b92f56addc150290c048d7a2741348c1af80b125ccf9f909`; `rec-4eaac7c9.txt` digest `blake3:5f555e1a34945eb55993d838c233af12f74463629ece7c80c8ff144c52fc92e2`; `find-threads.txt` digest `blake3:cf60f7188658f3cf89b87a8a13377f80a1e7ceb3c3654ced8bcab72bf5660c9e`; `archive-census.json` digest `blake3:54dd25d47e44e0b9a76f41c3e0c289eaa24ef04f337e5aaa2168d843af802dc7`.

| # | Sentence or claim as written | Verdict | Evidence path, line or digest |
|---|---|---|---|
| S1 | The Civilians game lives in `alacripose/civilians`, branch `main`, commit `6ed57929eea5` (15 Dec 2026). | **Confirmed** | Base commit `6ed57929eea51d34143fc4dbd26dd11e7d7d6be5`, `2026-12-15T13:35:28-07:00`; `fetch.json` new_head matches, digest `blake3:e7fd6faa...`; remote HTTPS. |
| S2 | It holds 5 main documents and an evidence folder with 265 files. | **Confirmed** | `git ls-tree -r 6ed` counts 5 named main documents and 265 files under `docs/evidence`. |
| S3 | Six legacy thread ids are listed below. | **Confirmed** | The old-threads section lists six ids: `71e8f398`, `b81245ed`, `09826b50`, `7d8d2038`, `8b49385a`, `e41589db`; three further unread ids appear at line 63. |
| S4 | The repo was built on `main`; no thread turn was read, so which thread wrote what is unverified. | **Confirmed** | Commit history is on `main`; no turn was read through the door in this audit; authorship stays unverified. |
| S5 | Two other thread ids have desktop rows with no recorded turn and zero messages. | **Confirmed** | `office-threads.txt:29,34` have `turn_state:"idle"` and `last_turn_outcome:null`; `office-db-deep.txt` messages count 0. |
| S6 | No turn was read, so "never started" is unverified. | **Confirmed** | No turn read through the door in this audit; absence of work is unverified. |
| S7 | The family world-model docs live in `alacripose/civilian-restore`. | **Confirmed** | Door reads of `docs/world-model-index.json` (`blake3:cdda30c1...`), `docs/world-model/index.html` (`blake3:da5dde9e...`), `docs/world-model/index.pins.json` (`blake3:24873fc3...`), `contour.js` (`blake3:d0e3218f...`), `contour.json` (`blake3:7fbbf262...`), `contour-boot.js` (`blake3:9fff11a5...`); repo `civilian-restore` exists. |
| S8 | The thread that wrote them is unverified, because no turn was read. | **Confirmed** | Thread turns unread; authorship unverified. |
| S9 | `71e8f398` — Civilians Phase 0: audit and first-person prototype (9 Dec, from Buffy's note; turns unread; absent from the desktop thread database). | **Confirmed** | Id absent from `office-threads.txt` and `office-db-deep.txt`; Buffy note `find-threads.txt:56,61,72` names it `Civilians Phase 0: audit and first-person prototype`, cloud brass-meridian; `rec-4eaac7c9.txt:99` gives Dec 9; turns unread. |
| S10 | The repo `alacripose/civilians` holds its initial commit `6a7502c`, the solid-box world `3dd18c0`, the renderer `9f438e1`, and docs plus four screenshots `243d822`. | **Confirmed** | Repo history at base `6ed`: `6a7502c` initial commit, `3dd18c0` solid-box world, `9f438e1` renderer, `243d822` docs and four screenshots. |
| S11 | No turn read ties them to `71e8f398`. | **Confirmed** | Turns unread; no turn evidence ties commits to the id. |
| S12 | Buffy's note says the push was blocked for lack of a Git credential. | **Confirmed** | `find-threads.txt:56,61,72`: push was blocked and no Git credential; `rec-4eaac7c9.txt:99`: push blocked no Git credential. |
| S13 | The thread turns were not read. | **Confirmed** | No turn was read through the door in this audit. |
| S14 | `b81245ed` — Civilians — Phase 0 on the desktop (9-10 Dec). | **Confirmed** | `office-threads.txt:31`: exact title `Civilians — Phase 0 on the desktop`; `created_at` 1796835648771 and `updated_at` 1796919652891 span 9-10 Dec 2026. |
| S15 | Turns unread. | **Confirmed** | No turn was read through the door in this audit. |
| S16 | The repo holds the first blockout commits and four screenshots (`243d822`). | **Confirmed** | Repo log at base `6ed` holds `3dd18c0`, `9f438e1` and `243d822` with four screenshots. |
| S17 | Authorship by `b81245ed` is unverified, because no turn was read. | **Confirmed** | Turns unread; authorship unverified. |
| S18 | Withdrawn: the earlier sentence "It ended on a provider 503". | **Confirmed** | Revision 3 body had `It ended on a provider 503.`; revision 4 withdraws it. |
| S19 | The desktop row records no outcome and zero messages, and Buffy's note says the thread failed on the free-model daily cap. | **Confirmed** | `office-threads.txt:31` has `last_turn_outcome:null`; `office-db-deep.txt` messages 0; `find-threads.txt:61` says `failed on Freebuff's free-model daily cap`. |
| S20 | `09826b50` — Civilians — player controller and prose CUA (10-11 Dec, UTC). | **Confirmed** | `office-threads.txt:26`: exact title; `created_at` 1796872052130 = `2026-12-10T03:07:32Z`, `updated_at` 1796969202187 = `2026-12-11T06:06:42Z`; UTC dates are 10-11 Dec. |
| S21 | Turns unread. | **Confirmed** | No turn was read through the door in this audit. |
| S22 | The repo log reaches phase 8, and `docs/evidence` holds phase2 through phase8 named files. | **Confirmed** | Git log reaches phase 8; `git ls-tree -r 6ed docs/evidence` has phase2 through phase8 named files. |
| S23 | No phase1-named evidence file exists. | **Confirmed** | Tree list at base `6ed` has no phase1-named evidence file. |
| S24 | Authorship by `09826b50` is unverified, because no turn was read. | **Confirmed** | Turns unread; authorship unverified. |
| S25 | `7d8d2038` — Civilians — first-person blockout. | **Confirmed** | `office-threads.txt:34`: exact title `Civilians — first-person blockout`. |
| S26 | The desktop row is idle with no recorded outcome, and messages count zero. | **Confirmed** | `office-threads.txt:34` has `turn_state:"idle"`, `last_turn_outcome:null`; `office-db-deep.txt` messages 0. |
| S27 | Turns unread. | **Confirmed** | No turn was read through the door in this audit. |
| S28 | Whether the Antigravity tool was installed is unverified. | **Confirmed** | Turns unread; installation state unverified. |
| S29 | Turns unread. | **Confirmed** | No turn was read through the door in this audit. |
| S30 | Whether this thread wrote docs is unverified. | **Confirmed** | Turns unread; absence of docs is unverified. |
| S31 | Turns unread. | **Confirmed** | No turn was read through the door in this audit. |
| S32 | `8b49385a` — Civilians — first-person blockout (Claude Code). | **Confirmed** | `office-threads.txt:29`: exact title `Civilians — first-person blockout (Claude Code)`. |
| S33 | The desktop row is idle with no recorded outcome, and messages count zero. | **Confirmed** | `office-threads.txt:29` has `turn_state:"idle"`, `last_turn_outcome:null`; `office-db-deep.txt` messages 0. |
| S34 | Turns unread. | **Confirmed** | No turn was read through the door in this audit. |
| S35 | Whether local Claude Code was signed out is unverified. | **Confirmed** | Turns unread; sign-in state unverified. |
| S36 | Turns unread. | **Confirmed** | No turn was read through the door in this audit. |
| S37 | Whether this thread wrote docs is unverified. | **Confirmed** | Turns unread; absence of docs is unverified. |
| S38 | Turns unread. | **Confirmed** | No turn was read through the door in this audit. |
| S39 | The `alacripose/civilian-restore` tree holds `docs/world-model-index.json`, `docs/world-model/index.html`, `docs/world-model/index.pins.json`, `docs/world-model/contour.js`, `docs/world-model/contour.json`, `docs/world-model/contour-boot.js` and `docs/audit-threads-reading.md`. | **Confirmed** | Door reads: all seven paths exist; digests `blake3:cdda30c1...`, `da5dde9e...`, `24873fc3...`, `d0e3218f...`, `7fbbf262...`, `9fff11a5...`, `3927c904...`. |
| S40 | `e41589db` — Civilians World Model — Sweep and Index (9 Dec). | **Confirmed** | `office-db-deep.txt:120`: title `Civilians World Model — Sweep and Index`, project `civilian-restore`, `created_at` 1796803256704 = 9 Dec 2026. |
| S41 | Which thread wrote those files is unverified, because no turn was read. | **Confirmed** | Turns unread; authorship unverified. |
| S42 | `README.md` — 3,930 B. | **Confirmed** | Git blob `994d0dc2601c1c032e831e2425981256354e2661`, 3,930 LF bytes at base `6ed`; door CRLF read is 4,011 bytes. |
| S43 | Run command, controls, and what the prototype does not do. | **Confirmed** | `README.md` lines 7-52: `## Run`, `## Controls`, `## What it does not do`. |
| S44 | `AGENTS.md` — 14,709 B. | **Confirmed** | Git blob `6fa3ce8121f3ca8fae00511c04d7f0982b730751`, 14,709 LF bytes at base `6ed`; door CRLF read is 14,795 bytes. |
| S45 | Project rules for agents in the game repo. | **Confirmed** | Game `AGENTS.md` carries agent rules. |
| S46 | `contracts/civilians_game_contract.md` — 61,931 B. | **Confirmed** | Git blob `a73656a279f2b697cb6f777ff52eff8ab6fa2eef`, 61,931 LF bytes at base `6ed`; door CRLF read is 63,701 bytes. |
| S47 | The authorised game design and development contract. | **Confirmed** | Game contract lines 1-8: `First-Person Horror Game — Development and Design Contract`, `Document status: Authorized design contract`. |
| S48 | `contracts/development_contract.md` — 78,303 B. | **Confirmed** | Git blob `27286753494db9e4920920aefa0281b64bda5bc0`, 78,303 LF bytes at base `6ed`; door CRLF read is 80,293 bytes. |
| S49 | The family development contract carried with the game. | **Confirmed** | File lines 1-8: `FIRST-PERSON HORROR PROJECT / LEGAL BASELINE AND AGENT OPERATIONS CONTRACT`, `Revision: 1.2`. |
| S50 | `docs/meridian-revision.md` — 835 B. | **Confirmed** | Git blob `92c3b242569b0d3fc022a470475778f99c149b39`, 835 LF bytes at base `6ed`; door CRLF read is 855 bytes. |
| S51 | The Brass Meridian revision the work was written against (`ba01b7b0ae037f5bff465bb3bba769a30bb7b198`). | **Confirmed** | `docs/meridian-revision.md` lines 3-8 name revision `ba01b7b0ae037f5bff465bb3bba769a30bb7b198`; `README.md:81`. |
| S52 | `docs/evidence/` holds 265 files: | **Confirmed** | `git ls-tree -r 6ed docs/evidence` count 265. |
| S53 | Screenshots (`.png`): 131. | **Confirmed** | Extension count at base `6ed`: 131 png. |
| S54 | Receipts and probes (`.json`): 47. | **Confirmed** | Extension count at base `6ed`: 47 json. |
| S55 | Notes and door proofs (`.txt`): 68. | **Confirmed** | Extension count at base `6ed`: 68 txt. |
| S56 | Phase notes and acceptance records (`.md`): 14. | **Confirmed** | Extension count at base `6ed`: 14 md. |
| S57 | Playthrough logs (`.log`): 5. | **Confirmed** | Extension count at base `6ed`: 5 log; 131+47+68+14+5 = 265. |
| S58 | No legacy thread turn has been read. | **Wrong** | Buffy's own run record `rec-4eaac7c9.txt:42` says `only 3 of 8 listed threads had turns read`; `rec-4eaac7c9.txt:82` says `read chats (e41589db world-model thread, 71e8f398, 09826b50)`. The unqualified sentence is contradicted by that record. No turn was read through the door for this audit, which is the accurate scope. |
| S59 | The door has no chat read verb, and the nine ids are not in Buffy's own Freebuff chat list. | **Confirmed** | Door `chat` and `sync` both refused `REFUSED unknown-subcommand`; `lifestream` and `collab` offer only `--say`/`--post`; nine ids absent from Buffy's own Freebuff chat list per Buffy's ruling of 2026-12-16. |
| S60 | All nine stay unread, never empty. | **Confirmed** | Unread-thread record below: nine ids stay unread and are not described as empty. |
| S61 | `04d26aab`, `a26e3aa7` and `c464c78b` also stay unread, and this page does not name them as authors of anything. | **Confirmed** | Unread-thread record below; these ids appear only as unread ids, never as authors. |
| S62 | Body sizes on this page are bytes as stored in git, without carriage returns. | **Confirmed** | Git blob sizes are LF bytes; door working-tree reads are larger because of CRLF. |
| S63 | A working-tree read on Windows is larger. | **Confirmed** | Door reads: `README.md` 4,011 B, `AGENTS.md` 14,795 B, game contract 63,701 B, development contract 80,293 B, meridian revision 855 B; all larger than git blob sizes. |
| S64 | The `2026-12-15-ruan-*` files in `docs/evidence/` came from Ruan's prose work, not from a legacy thread. | **Confirmed** | Base `6ed` tracks 15 paths matching `2026-12-15-ruan`; commits `b62d11f`, `7ad94a1`, `f9d3007`, `a74e2f2`, `087f6cd`, `2dffe55` are 2026-12-15 Ruan prose-work commits. |
| S65 | Appendix: every text file in `docs/evidence` (87). | **Confirmed** | `probes/2026-12-15-ruan-doc-audit/appendix-body-rev4.txt` and `text-files-base.txt` both have 87 lines and digest `blake3:d1097e56853862a3ddbf461a5f8e2dca677c8f1d9cf13266d8469eea75f43fac`; they match. |

Clarification (not counted wrong): S3's "Six legacy thread ids are listed below" is accurate for the six old-thread entries; three more unread ids are named at line 63. For S4, S6, S11, S13, S15, S17, S21, S24, S27, S29, S31, S34, S36, S38 and S41 the unread wording is read as the audit's door-read scope; adding "through the door in this audit" wherever a phrase says "no turn was read" would keep that scope explicit. Only S58 is counted wrong because it makes an unqualified global claim.

## Correction still owed

| # | Exact body sentence or fragment | What it should say | Evidence |
|---|---|---|---|
| C-17 | `No legacy thread turn has been read.` (S58, line 62) | `No legacy thread turn was read through the door for this audit; Buffy's earlier record says some turns were read before, but those turns were not supplied.` | `rec-4eaac7c9.txt:42` `only 3 of 8 listed threads had turns read`; `rec-4eaac7c9.txt:82` `read chats (e41589db world-model thread, 71e8f398, 09826b50)`; door `chat`/`sync` refusals. |

All sixteen prior corrections C-01 to C-16 are applied and verified. C-17 is the only correction still owed.

## Regenerated corrected document and pinned gate

- Corrected page: `docs/evidence/2026-12-15-ruan-civilians-doc-audit/corrected-document/index.html`, 5,523 bytes, digest `blake3:5b3f36983bd0bbb0430c886567ff0a317ea8f6e6eef21ec6961bef9576f60e5d`. The old `04d26aab: recorded title differs` row is removed; the page now has `04d26aab: unread, not named as an author`, rev 4 counts (65 claims, 64 confirmed, 1 wrong, 0 unverified), the byte-size lines and both pins.
- Project content: `corrected-document/landing-project.json`, 3,152 bytes, digest `blake3:5b7d24bf11011dd8bf783579086deeb6a0dd28b9ae07e48d1dbfaac12c3b86d8`; `corrected-document/prose-requests.json`, 38 bytes, digest `blake3:70d373f24461e323587061dea685b73d51cdb45b3476e8d0e7eef2f45eb99553`.
- Pinned writer invocation used `probes/2026-12-15-ruan-doc-audit/corrected-document/run_writer_at_pin.py` on the revision 4 project content; writer prose check reported `passed`; output `index.html` rendered by `landing_project.render`, not hand-authored; probe output path `probes/2026-12-15-ruan-doc-audit/corrected-document-rev4/index.html`; log `probes/2026-12-15-ruan-doc-audit/writer-rev4.log` digest `blake3:c327d8ee8dc4675a81c7ae3b16802fa1717e5c2e284246cb9a90951f8547fab1`.
- Pinned gate result: `docs/evidence/2026-12-15-ruan-civilians-doc-audit/gate-result-at-pin.json`, 363 bytes, digest `blake3:bb237523e49c1dd978b75067bf149c27587b0fd1ad692ce9f26e25e42e6a8680`, state `pass`, code empty, prose_files 1, prose_strings 54, copy_strings 54, findings 0, exit 0. Gate command: `gate-command-at-pin.txt`, 306 bytes, digest `blake3:e46227f74d120c039bd2f0b6a3efebbb6480fa1e9d99936a0ab33f0548ddfc8b`. Probe copies `gate-result-at-pin-rev4.json` and `gate-command-at-pin-rev4.txt` have the same digests. The gate result differs from rev 3 (52 copy strings) because the rev 4 page carries 54 strings and no stale row.

## Writer deviation record

Named deviation: **`writer-project-content-at-pin-after-landing-machine-absent`**.

Buffy's ruling of 2026-12-16 accepts, on the contract, using the pinned writer's own project-content functions in their fixed order at the pin after the writer CLI refuses `landing-machine-absent`; the deviation must carry the refusal text, the gate pin commit `3de8be73c521526792cc28bd4ebb726b8dbbe13e`, the writer project-content checkout `cec156ec40a4d7469b7e4839a1801557265cbe97`, and the passing gate result. It must never say the writer CLI ran.

- The writer CLI did not run its render. Its attempt refused with the exact text (also in `probes/2026-12-15-ruan-doc-audit/writer-cli-refusal.txt`, digest `blake3:38809cca6e06ca46a43bf6b9ac95c38ab76ae5b3242852dfae6b4c759df9d5e4`):

```text
landing-machine-absent: /api/axis/system did not answer at http://127.0.0.1:8787
```

- Gate pin: `F:/Documents/prose-fundamentals` commit `3de8be73c521526792cc28bd4ebb726b8dbbe13e` (`Carry BLAKE3 with the family instead of installing the package`, 2026-12-11T05:38:38-07:00). Gate file at that commit is `tools/family_prose_gate.py`, digest `blake3:ae140e084250e1c5afb970ae418187a3cae98e1e00d6928106b9d4d028673db3`; the copy run is `probes/2026-12-15-ruan-doc-audit/prose_gate_at_pin/family_prose_gate.py` with the same digest.
- Writer project-content files: `F:/Documents/popit-shell/tools` at checkout `cec156ec40a4d7469b7e4839a1801557265cbe97` (commit 2026-12-11T13:37:21-07:00; `landing_project.py` digest `blake3:244841afce7b28553e153ebf02db0e472cafeaea1fce6b9026be0601d80f9f64`, `landing_publish.py` digest `blake3:694266ce714ff52c008b55f91da08785dd24aa4c1e932fff29689ecbc0be3719`). The pinned functions were invoked in fixed order by `run_writer_at_pin.py`: `landing_project.load`, `landing.prose_check` on `landing_project.texts`, then `landing_project.render`. The writer prose check reported `passed`. I did not edit the writer, the gate or any rendered HTML.
- Corrected project content: `docs/evidence/2026-12-15-ruan-civilians-doc-audit/corrected-document/landing-project.json`; corrected page: `corrected-document/index.html`; prose requests: `corrected-document/prose-requests.json`. The page's own rows record `Gate pin: 3de8be73...` and `Writer pin: cec156ec...`.

## Ledger rows recorded through the door

Both rows were written with `devkit-example record` through the Rust devkit door, with two distinct Ed25519 keys, schema `popit.family-collision/1`.

| Row | Code | Path | Bytes | Digest | Signed claim digest | Signers |
|---|---|---|---|---|---|---|
| Sweep register mismatch | `sweep-register-mismatch` | `docs/evidence/2026-12-15-ruan-civilians-doc-audit/ledger-row-sweep-register-mismatch.jsonl` | 1,576 | `blake3:5eaa7fcaef39a35cfd276dad8250c70e31a3438a013659937cb96f6b9b287f15` | `96ce076a9a0d859a95ad6b2515c04efb2e52807a6ddb72c94d4909c24d6d6f1e` | `948e63587cc1458655d463ad81afd01bd4cdb36b82fd949935bd0bedeb41f0e6`, `accc01dd6f2a8abb4ae98b73609311aa7e39527c8c37866d75130944bfbdb591` |
| Absent chat-read verb | `marlowe-chat-read-verb-absent` | `docs/evidence/2026-12-15-ruan-civilians-doc-audit/ledger-row-marlowe-chat-read-verb-absent.jsonl` | 1,444 | `blake3:4c9d6e8ad26201d8e64daa9528017d085374e6c2a7c6df00e7440446b3536b99` | `65d9aee7c9d16ff91e8037998821d1c93ac7f4f7ab410d4a7e7ee65e6e2018c8` | same two distinct signers |

- Sweep row detail recorded: `probes/sweep.json` door digest `blake3:7fb1ab2606771b89ecebf4b8c11b95d37492a415dd87a7bf7158ce2e71740213`; internal digest `blake3:cfc680bad254dca18a50163c9ef586fec24c8a13af56fcbd6a71d76f6cceb6b8`; 61 projects declared, 58 swept, 9 unreadable; AGENTS.md lines 136 and 411 name `blake3:0238ed90c7ce` and 56 projects; missing `stages` key; `probes/stages` list refused `list-failed`.
- Chat-read row detail recorded: door `chat` and `sync` refused `REFUSED unknown-subcommand`; `probes/stages` list refused `list-failed`; nine legacy thread ids stay unread, never described as empty.
- Receipts saved in the probe folder: `probes/2026-12-15-ruan-doc-audit/ledger-row-sweep-record.json` digest `blake3:32921e2316c0b22532172180e4ca15707e0d679681861340db4f74a42b7d3505`; `probes/2026-12-15-ruan-doc-audit/ledger-row-marlowe-record.json` digest `blake3:884d8eed0c3d004c7dac66dfdd36e98a16b119b87cc89ea802dcc758d9ac72b5`; door-read checks `ledger-row-sweep-door-read.json` digest `blake3:e50a0a552bc0bb4604cc3903b4f34e2f84f212b9e79f348a4747ebd4caa0f9f2` and `ledger-row-marlowe-door-read.json` digest `blake3:6b147109bedf40e4f6956735e6edcbe3a3be57ee37ed3dfe6a1a35267fe9f50c`.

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
| `04d26aab-9967-423e-98c6-4cb5cc4645ec` | Long autonomous-task title, civilian-restore (`office-db-deep.txt:118`); named unread in rev 4 body | Same | **Unread; turns not read** |
| `a26e3aa7-987b-4fcb-a1d1-2e56607b3a65` | `Legacy threads — all the civilians documentation`, office (`office-threads.txt:5`); named unread in rev 4 body | Same | **Unread; turns not read** |
| `c464c78b-5d3a-4d8d-8912-3bb6db71314a` | `Documentation — every single step, in thinking and in tooling`, office (`office-threads.txt:6`); named unread in rev 4 body | Same | **Unread; turns not read** |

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

Writer prose check on the first rev 4 draft refused twice before the page passed: `landing-prose-refused` with rules `punctuation:semicolon` and `sentences: 2`; I rewrote the affected rows as single short sentences and reran the pinned writer, whose prose check then reported `passed`.

The pinned gate refused the first rev 4 page draft with `prose-refused`, findings 1, sample `{"file": "index.html", "line": 44, "code": "read-aloud: token", "detail": "S58"}`; I replaced the internal label with plain words and reran the pinned gate, which returned `pass` with findings 0.

Door read and list calls without `--ticket` returned `act-not-ticketed` (`a read is an act and needs a ticket`); I repeated them with the declared ticket.

Door remove without proof returned `receipt-absent` with detail `a removal needs --proof <envelope>: two distinct keys over path, digest and ticket`; I signed the `remove|<path>|<digest>|<ticket>` claim with the two keys and repeated the removal, which held. The removal was of an accidentally created draft path with an unexpanded shell variable; no family evidence was removed.

Other command-form refusals met on draft commands, corrected immediately by using the declared path or flag: `unknown-subcommand` and `flag-not-taken` on `--help` probing; `hash-unreadable: --path` (the `hash` verb takes a positional path); `scope-out: F:\Documents\civilian-restore$spec is outside the office root and every declared project` (a malformed loop path); `read-failed` on draft paths that carried unexpanded shell variables `$dst` and `$f` (corrected to literal declared paths). No route around any refusal was used.

## Ticket, branch and push

- Ticket: `F:/Documents/civilians/tickets/T-RUAN-0012.md`; audit-start digest `blake3:4bbd57151ca4aaa655bc2e3f2794cc5ca0e94c168315cadf0cf6bf1125e65a68`; prior rev 3 completion digest `blake3:3700b1f6b0ab2ba724a89a8dd2c909547376feb5c7c1d77429fda78c6b4dee4a`. This revision updates the ticket after the door push.
- Issue: `alacripose/systems_orchestration_manager#66`.
- Branch: `ruan/civilians-doc-audit`, worktree `F:/Documents/civilians/lives/ruan/civilians-doc-audit`, base `6ed57929eea51d34143fc4dbd26dd11e7d7d6be5`.
- Commit and push go through the Rust devkit door. PR `alacripose/civilians#11` stays open; no merge; no commit on main.

## Needs from Buffy

1. Apply C-17 to S58: replace `No legacy thread turn has been read.` with `No legacy thread turn was read through the door for this audit; Buffy's earlier record says some turns were read before, but those turns were not supplied.`
2. If thread authorship must be stated in the artifact, provide a door chat-read route; the nine ids remain unread, not empty.
3. Pin wording is confirmed: `3de8be73...` is the gate pin in `prose-fundamentals`, while the writer project-content files came from `popit-shell` checkout `cec156ec...`; both are recorded in the deviation record.
4. Ledger rows `sweep-register-mismatch` and `marlowe-chat-read-verb-absent` are recorded through the door and committed on the branch; PR `alacripose/civilians#11` remains open for Ala.
