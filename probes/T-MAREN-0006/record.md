# T-MAREN-0006 — small repair record

Civilian: Maren (she/her). Date: 2026-12-22. Branch: `maren/lock-guard-on-main`.
Worktree: `F:/Documents/civilians/lives/maren/lock-guard-on-main`.

## Space before and after, through the door

Start command:

```
./orchestration-devkit/target/release/devkit-example.exe run --program lives/ruan/build/diskfree/target/release/diskfree.exe --ticket "T-MAREN-0006@civilians" -- F:/Documents/civilians
```

Start answer: `held: true`, `exit: 0`, `stdout_digest: blake3:4cce4f58109c612b8f3285e2fdc349500ad3a4bff99437ca8b6e7274a5ac5353`.

```
path=F:/Documents/civilians available_to_caller_bytes=78487552 total_bytes=249304182784 total_free_bytes=78487552
```

End answer after the build and width check: `held: true`, `exit: 0`, `stdout_digest: blake3:5dc481d4e1db8ea8e1ba505bf69af971d475bb23bf2113a823a4a936005e8919`.

```
path=F:/Documents/civilians available_to_caller_bytes=79994880 total_bytes=249304182784 total_free_bytes=79994880
```

Start `available_to_caller_bytes` is `78487552`. End `available_to_caller_bytes` is `79994880`.

## Changes

- `tickets/T-MAREN-0006.md` is new and open. It asks only whether the two `.vmat` surface tests pass on full `main`. It names branch `maren/lock-guard-on-main`.
- `docs/checks.md` uses `<worktree>` in every door command. One line under the table names the real worktree path once. The width check row notes the ladder-hole coordinates on the gallery PASS lines.
- `tickets/T-MAREN-0005.md` now says `docs` stays in the worktree cone permanently. It says the pinned prose gate is owed and did not run because space was too thin. It points the whole-suite failure to `tickets/T-MAREN-0006.md`.
- `probes/T-MAREN-0005/whole-suite-failure.md` holds one row for the whole `core` test run. The file is `core/tests/materials.rs`. The tests are `every_contract_surface_has_a_vmat` and `a_vmat_carries_every_shaded_group_and_its_textures`. The exit code is `101`. The cause is unestablished.
- `tools/check-width/src/main.rs` prints the PASS lines with their bounds and the ladder-hole coordinates, in the same `between ... and ...` form as the FAIL line.

## Width check, through the door

Command:

```
./orchestration-devkit/target/release/devkit-example.exe run --program cargo --ticket "T-MAREN-0006@civilians" -- run --quiet --manifest-path F:/Documents/civilians/lives/maren/lock-guard-on-main/tools/check-width/Cargo.toml
```

Answer: `held: true`, `exit: 0`, `stdout_digest: blake3:6257e99595efc86798428d87501e44bb8429b96c1acca3a2064411091c219da2`, `stderr_digest: blake3:ae54b4cd21bf9e3b0d9144c0cd102326c5b6412da624b739638dee7ef35e5cc3`.

Both gallery PASS lines:

```
PASS gallery north strip: free width 1.40 m between solid face z=-13.70 (brush z -14.00..-13.70) and floor edge z=-12.30 (brush z -14.00..-12.30); ladder hole z -12.30..-11.10; body 0.56 m + turning 0.34 m = required 0.90 m, clearance +0.50 m
PASS gallery east strip: free width 0.90 m between floor edge x=19.80 (brush x 19.80..21.00); ladder hole x 18.60..19.80 and solid face x=20.70 (brush x 20.70..21.00); body 0.56 m + turning 0.34 m = required 0.90 m, clearance +0.00 m
```

Deliberate narrow-case FAIL line:

```
FAIL deliberate narrow passage: free width 0.60 m between fixed x=0.00 and x=0.60 (no brush behind them); body 0.56 m + turning 0.34 m = required 0.90 m; clearance -0.30 m (0.30 m short). The passage is narrower than the required width.
```

## Collision rows

- `logs/authority/2026-12-22-maren-collision-tmaren0005-push.jsonl` keeps its direct push row and now has a follow-up row. The follow-up names the door route that would have carried the push. Door record answer: `held: true`, `digest: blake3:93c1c0bf32e2804e1ad4389881f43a26a37e4fd42c4b529895eaf485c621e089`.
- `logs/authority/2026-12-22-maren-collision-tmaren0005-sparse.jsonl` keeps its sparse-checkout row and now has a follow-up row. The follow-up names the door route that would have carried the cone change. Door record answer: `held: true`, `digest: blake3:076942ffa2e40e7c11a410a65d1449180e055716611bffbd9bc3d37fef757ed6`.
- `logs/authority/2026-12-22-maren-collision-tmaren0006-raw-ls.jsonl` records a raw `ls` on office `docs`, `tools` and `probes` in this turn. Door record answer: `held: true`, `digest: blake3:542fb640cb6614ad1f531625525df0dda9025004f4cc0d2fcc454bc67c378b11`.

## Prose

The record follows the prose writers from `F:/Documents/prose-fundamentals/fundamentals.json` (digest `blake3:92f5eaf04a960a5ab029c347148c2065ea358725738b00216e6d16c5a0667972`), read through the door with ticket `T-MAREN-0006@prose-fundamentals`. The pinned prose gate did not run because free space was too thin for a gate run. No gate pass is claimed. The ticket records that the gate is owed.

## Push record, 2026-12-23

The door push held for branch `maren/lock-guard-on-main`. It moved the remote branch from `794e28cd2fc07345c7c0204882d9e13f0af1f1fe` to `d36c3e71853257a0cccb06ac372e216414f0c424`.

Dry run command:

```
./orchestration-devkit/target/release/devkit-example.exe run --program git --ticket "T-MAREN-0006@civilians" -- -C F:/Documents/civilians/lives/maren/lock-guard-on-main push --dry-run origin maren/lock-guard-on-main:refs/heads/maren/lock-guard-on-main
```

Dry run answer: `held: false`, `refusal: run-script-subcommand-refused`, `detail: git push can write; the door runs read-only git subcommands`. The door `push` route has no dry-run flag. Refusal row: `logs/authority/2026-12-23-maren-refusal-tmaren0006-dry-run.jsonl`, `blake3:9aa422afe2cef5127e80bb9bccede784146ccc5b979bff0b9eff800aa187d100`.

Read-only pre-check command:

```
./orchestration-devkit/target/release/devkit-example.exe run --program git --ticket "T-MAREN-0006@civilians" -- -C F:/Documents/civilians/lives/maren/lock-guard-on-main log --oneline 794e28cd2fc07345c7c0204882d9e13f0af1f1fe..HEAD
```

Pre-check answer: `held: true`, `exit: 0`, two commits: `f32bd0d` and `d36c3e7`.

Real push command:

```
./orchestration-devkit/target/release/devkit-example.exe push --path F:/Documents/civilians/lives/maren/lock-guard-on-main --branch maren/lock-guard-on-main --ticket "T-MAREN-0006@civilians" --remote origin
```

Push answer: `held: true`, `refusal: null`, `branch_named: true`, `ticket_source: repo`, `ticket_path: F:/Documents/civilians/lives/maren/lock-guard-on-main/tickets/T-MAREN-0006.md`, `ticket_digest: blake3:861d982b225a169ca75a6db2fcb34f33bbe832da88b2708360cde894628ee68b`, `head: d36c3e71853257a0cccb06ac372e216414f0c424`, stderr:

```
To https://github.com/alacripose/civilians.git
   794e28c..d36c3e7  maren/lock-guard-on-main -> maren/lock-guard-on-main
```

Remote readback command:

```
./orchestration-devkit/target/release/devkit-example.exe run --program git --ticket "T-MAREN-0006@civilians" -- -C F:/Documents/civilians/lives/maren/lock-guard-on-main ls-remote origin refs/heads/maren/lock-guard-on-main
```

Remote answer: `held: true`, `exit: 0`, `stdout: d36c3e71853257a0cccb06ac372e216414f0c424` then `refs/heads/maren/lock-guard-on-main`, `stdout_digest: blake3:8a9a391fedd057ee3f65d8003a09695b711fbe36bc3c73c8e8573e1a71058246`.

Local read command:

```
./orchestration-devkit/target/release/devkit-example.exe run --program git --ticket "T-MAREN-0006@civilians" -- -C F:/Documents/civilians/lives/maren/lock-guard-on-main rev-parse refs/heads/maren/lock-guard-on-main
```

Local answer: `held: true`, `stdout: d36c3e71853257a0cccb06ac372e216414f0c424`.

The remote hash equals the local hash: `d36c3e71853257a0cccb06ac372e216414f0c424`.

Collision row for raw local reads before the door: `logs/authority/2026-12-23-maren-collision-tmaren0006-raw-reads.jsonl`, `blake3:21543e05fe30b8b0da95071d4a71ce41a01d0e8d9457c6ccf06a695e444529d4`.

## Stream and prose gate, 2026-12-23

Lifestream sign-in refused with `lifestream-not-answering`. The address `192.168.0.2:8842` refused the connection. The prose writers and pinned gate did not run on the stream. The gate is owed. No gate pass is claimed.

The ticket quotes the contract revision 1.2 clauses read through the door on 2026-12-23.

## Record commit, 2026-12-23

The result record was committed through the door as `37ea9be05c64f587a1d1f1e0fa2bafce0bd40343` with author `Maren <maren@family>`. The door push moved the branch from `d36c3e7` to `37ea9be`, answer `held: true`. The remote readback returned `37ea9be05c64f587a1d1f1e0fa2bafce0bd40343`, `stdout_digest: blake3:9fd8ab79ab43f398706eb8a1b744bfcbcb3adbc7e47112e0905645161244b652`. The local head was `37ea9be05c64f587a1d1f1e0fa2bafce0bd40343`.
