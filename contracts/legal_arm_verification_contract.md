# Legal arm and user-based verification contract, revision 1

Status: revision 1 candidate for family adoption under clause 83 of `development_contract.md` revision 1.2.

Contract path: `contracts/legal_arm_verification_contract.md`.

Drafter: Ruan, on the devkit ticket and GitHub issue named in clause 18.

Owner: Ala. The family records Ala's words verbatim in the Owner words clause.

Legal note: Ala is not a lawyer. This contract states working terms within what the family has.

It makes no invented legal claim and gives no legal advice. The contract labels its legal theory untested.

## 1. Mission and scope

This contract creates a legal arm for user-based verification contracts. The signer is the end user who publishes VPK files. The publisher signs a verified addoninfo record for each mod.

The scope covers anyone who publishes through the verification system. It covers any game and any mod. Deadlock is the first demo.

The first demo is the landing page writer for Ala's public Deadlock mods. The page lists models used, maker, licence and verification mark for each mod.

The signup and store frontend UI use the shokado family framework. The framework uses C++ and Rust and a good modern skill-audit frontend.

The family wants the legal framework to stop generative tools. Those tools must not replace real models from real people with actual licenses. The family allows code tools such as Deadlock Model Forge.

## 2. Terms

- Family means the civilians systems and their agents and officers.
- Store means the decentralized family store for verified accounts and mods.
- Verified artist is a person who holds a verified account on the store.
- Publisher is the end user who publishes a VPK and signs its record.
- Verified mark is the signed mark the store issues for a verified mod.
- Verified addoninfo file is the signed metadata file named `verified_addoninfo` in the VPK root.
- Store record is the row for a mod in both SQLite and MongoDB.
- False claim is a mismatch between the verified addoninfo file and the store record.
- Subscribed user is a user who subscribed to a mod on the store.
- Cure period is the seven days after the store sends a false claim notice.
- Family court system is the automated civilians court record system.
- Landing page writer is the family writer that builds the mod listing page.
- Legal arm entity is the placeholder entity named in clause 13.
- Notice is the verbose message the store sends to subscribed users and the publisher.
- Dual signature means two distinct Ed25519 signatures over the same record.

## 3. Legal basis

The family states a working legal basis under Colorado law for a false claim.

The first basis is breach of contract under Colorado law. The publisher accepts these terms and signs the record. A false claim breaches that promise.

The second basis is the Colorado Consumer Protection Act. The statute names a false representation about source, sponsorship, approval or certification of goods.

The contract labels this theory untested. Counsel should review a claim before anyone files it. A file and store mismatch alone does not establish a violation.

The exact statute text reads:

```text
C.R.S. 6-1-105(1)(b):
Either knowingly or recklessly makes a false representation as to the source,
sponsorship, approval, or certification of goods, services, or property;

C.R.S. 6-1-113(1):
The provisions of this article shall be available in a civil action for any claim
against any person who has engaged in or caused another to engage in any
deceptive trade practice listed in this article. An action under this section
shall be available to any person who:
(a) Is an actual or potential consumer of the defendant's goods, services, or
property and is injured as a result of such deceptive trade practice...
```

| Citation | Use |
|---|---|
| `C.R.S. 6-1-105(1)(b)` | False representation about source, sponsorship, approval or certification |
| `C.R.S. 6-1-113` | Private civil action and damages |

The private action subsection allows a civil action. The persons who may sue are an injured consumer, a successor in interest or an injured business person. A private claimant must prove significant public impact, injury and causation.

The family does not assert automatic liability or criminality. The family does not call the mark a legal certification.

The family cites these sources with a check date of 2026-12-20. The web research record keeps the 2026 source list.

The contract does not promise that a court accepts any claim. A private claim requires injury and a deceptive practice. Colorado cases also describe a public impact element for private claims.

A court may refuse injunctive relief in a private action. The family states this basis as a working claim. The family does not invent a legal right beyond the statutes and the signed contract.

## 4. Signer and publisher

The signer is the end user who publishes the VPK. The store does not sign as the publisher.

The publisher holds a verified account on the store. The account binds the publisher to a key pair. The publisher account key signs the verified addoninfo record.

The publisher confirms the age of 18 or more at signup. The publisher accepts these terms and the store terms.

A publisher who submits a false claim answers for that claim under these terms.

## 5. Verified artist account and signup

A verified artist holds a verified account on the decentralized store. The account carries identity proof, a portfolio, licence terms and the signed verified mark.

The signup form asks for legal name, verified email, password and an 18 or older attestation. The form asks for acceptance of these terms and the store terms. The form asks for specific consent to identity processing and mark publication.

The store records a signed consent record for the signup. The consent record names the account, terms version, time, consent scope and signature. The store logs each consent revision.

The store protects passwords with a modern password hash. The store keeps identity proof away from public addoninfo files. The store minimises identity documents and secures them.

The verified artist states ownership or licence rights for each portfolio asset. The account records authority to sign for the artist. The privacy notice states retention, withdrawal and revocation.

The verified artist account signs each mod record with the account key. The store countersigns the record with the store key.

The publisher key, store key and verified artist key are separate roles. No key serves two roles in one record.

The store may revoke a verified account for a false claim or a serious breach. Revocation follows the notice and cure clause.

## 6. Allowed and banned tools

The family allows code tools such as Deadlock Model Forge. Code tools do not generate models or textures in place of a licensed model or a verified artist.

The ban covers an asset generated solely by prompting a model provider. The provider given model is not a person made asset. The family treats that asset as banned.

An AI writer may check or edit only the actual asset a person builds. The person must make the underlying model or asset. An AI writer may not create the asset from a prompt alone.

The maker account names the person responsible for each asset. The tools used field names each tool with version. The tool roles field states generator, checker or editor for each tool.

The AI use field states the AI role. The AI provider field names the provider, or `none` when no provider acts. The human attestation field states `human-built` or `human-built-with-ai-check-edit`.

The allowed AI use values are `none` and `check-edit-human-asset`. The value `none` means no AI use on the asset. The value `check-edit-human-asset` means AI checked or edited a human built asset.

The publisher states the truth in maker, licence, tools, tool roles, AI provider and attestation fields. A false statement in those fields is a false claim.

## 7. Verified addoninfo file

Each mod VPK carries its own verified addoninfo file in the VPK root. The chosen file name is `verified_addoninfo`.

The file uses the Source addoninfo key-value shape. The root block is `VerifiedAddonInfo`. The family uses KeyValues 1 text for this record.

Newer Source 2 addon metadata can use KV3. The family keeps `verified_addoninfo` in KeyValues 1 shape for one parser. The web research record notes the KV3 header and syntax.

A VPK without the file is not verified. The store and landing page read the file and the store record.

The file holds these fields:

- `record_version` names the record format version `1`.
- `schema` names the record schema `family.verified-addoninfo/1`.
- `signature_domain` names the signature domain `family.verified-addoninfo/1`.
- `publisher_account` names the publisher account.
- `publisher_key` holds the raw Ed25519 publisher public key in base64.
- `store_key` holds the raw Ed25519 store public key in base64.
- `game` names the game.
- `addon` names the mod.
- `created_at` states the record creation time.
- `assets` lists each asset with its metadata fields.
- `record_digest` holds the BLAKE3 digest of the canonical record.
- `signatures` holds the publisher signature and the store signature.

The canonical record is the sorted-key compact JSON of the root fields without `record_digest` and `signatures`. BLAKE3 covers the UTF-8 bytes of that canonical record.

The base64 public key serves as the key ID. The signature domain separates this record from other signed family records.

The publisher account key signs the canonical record. The store key signs the same canonical record. The two keys must differ.

Key rotation uses a signed rotation statement. The store keeps historical public keys and timestamps for verification.

The store marks old keys revoked or in grace period. The store re-signs affected records with the new key.

The verifier refuses a missing signature with `signature-absent`. It refuses one key used twice with `signature-not-dual`.

The verifier refuses a bad signature with `signature-invalid`. It refuses a wrong digest with `digest-mismatch`.

A real sample verified by the family command sits at `contracts/samples/verified_addoninfo.sample`. The sanity check record holds the command output and the three refusal samples.

## 8. Store record and source of truth

The store record lives in SQLite and MongoDB. SQLite is the authoritative write store. MongoDB is the replicated read store for agents and pages.

The store writes SQLite first and MongoDB second for each verification and status change. The store writes an append-only audit row in SQLite for each change. A MongoDB failure leaves the mod unverified until the store completes the write.

A verified mark needs a matching signed addoninfo file and a matching store record. The store compares the file digest, both signatures, the subscriber list and the store rows.

If SQLite and MongoDB disagree, the store suspends the verified mark. The store names the state `store-divergence`. The store preserves both rows and rebuilds MongoDB from SQLite and the signed audit log.

The store never uses last-writer-wins during a divergence. The signed addoninfo file stays evidence during a divergence. The store does not delete the file or the audit row.

## 9. False claim, notice and cure

A false claim is a mismatch between the verified addoninfo file and the store record. A false claim also covers a signed record that conflicts with reality or evidence.

The store recognises these failure states:

```text
addoninfo-absent
addoninfo-malformed
addoninfo-version-refused
addoninfo-domain-refused
addoninfo-field-absent
addoninfo-asset-field-absent
addoninfo-asset-path-refused
addoninfo-asset-digest-refused
addoninfo-ai-use-refused
addoninfo-attestation-refused
signature-absent
signature-not-dual
signature-invalid
unknown-or-revoked-key
digest-mismatch
record-not-found
revision-mismatch
store-signature-mismatch
store-conflict
store-divergence
pending-claim
banned-tool-suspected
disputed
```

Any unrecognised state refuses the verified mark.

The store acts on a confirmed false claim in this order. The store pulls the verified mark. The store leaves the mod up.

The store sends subscribed users a verbose notice. The publisher has the cure period to disclose factual information to the store.

The notice names the mod, the claim, the evidence and the cure period end time. The notice records publisher receipt and the right to respond. The notice tells subscribers that the store pulled the mark and left the mod up.

The notice uses factual words such as unverified or pending. The notice does not declare guilt or disparage the publisher. The store marks the claim `pending-claim` during the cure period.

The store preserves the original signed addoninfo file, the store rows, the audit log and the notice record. The store records each delivery attempt.

The cure period starts at the first recorded notice delivery to the publisher. The store sends the notice by account email and store inbox. If both channels fail, the store logs the failure and retries each day.

The publisher may answer with factual information and corrected records within the cure period. The store reviews the answer and records the result. The store restores the mark when a timely answer cures the mismatch.

The family court system does not act before the cure period ends. After the cure period ends without a resolving answer, the family court system works from the record. The court system builds the claim file from the preserved evidence.

The court system may send a demand and refer the claim to the store or the verified artist.

The store and the verified artist may each bring a claim. The family does not delete the mod or the publisher account as a penalty under this clause.

## 10. Claims, law and venue

Both the store and the verified artist may claim under this contract. A claimant first sends a written demand with the recorded evidence. The claimant allows the cure period before filing.

The claimant may then seek relief under Colorado law. The contract uses Colorado law. The parties submit to the state courts in Denver County, Colorado.

This submission applies to the extent a court has jurisdiction over the publisher. If a Colorado court lacks jurisdiction over a publisher, the claim may proceed in another court with jurisdiction.

This clause does not waive mandatory consumer protections or non-waivable rights. This clause does not apply to a user outside Colorado where law forbids it. If a court finds a clause invalid, the other clauses stay in force.

## 11. First Deadlock demo and acceptance checks

The first demo is the landing page writer for Ala's public Deadlock mods. The page lists each mod with models used, maker, licence and verification mark.

The demo uses the shokado family frontend framework from C++ and Rust. The signup and store frontend UI use the modern skill-audit-based frontend.

The first demo passes these acceptance checks:

1. Each listed mod links to its VPK, its addoninfo digest and its store record.
2. Each listed mod names models used, maker, licence and verification mark.
3. A mod without a valid file shows no verified mark.
4. The landing page writer builds the page with no hand-authored HTML.
5. The store and signup screens use the shokado family frontend.
6. The UI text stays within the family UI budget of 12 words and 56 characters.
7. The verifier command exits zero on the valid sample and one on each refusal sample.
8. The store reads the signed addoninfo file and both store rows for each mark.
9. A false claim triggers the notice, the cure period and the family court record.
10. The signup record supports consent and withdrawal.
11. Key rotation and store divergence refusals hold.
12. A verified artist claim and a store claim both enter the route.
13. The clause 83 method and seven-field brief appear in the record.
14. The prose gate, law check and independent question and answer records pass.

## 12. Family brief framework

Every task under this contract starts with a seven-field family brief. The fields are MISSION, SCOPE, CONSTRAINTS, RESOURCES, EVIDENCE, DELIVERABLE and STOP.

- MISSION states the reason for the task in one sentence.
- SCOPE names what the task covers and what it leaves out.
- CONSTRAINTS names the door, ticket, language and legal limits.
- RESOURCES names the files, keys, accounts and sources the task needs.
- EVIDENCE names the receipts, digests and tests the task expects.
- DELIVERABLE names the files, branch, issue and pull request the task produces.
- STOP names the refusal conditions and the done condition.

The brief for this revision lives in the devkit ticket named in clause 18. The brief for a mod verification names the mod, game, assets, licences and tools.

## 13. Legal arm entity placeholder

Ala holds the store and the verified mark as an individual for now. The contract uses the visible placeholder `[LEGAL ENTITY TO BE FORMED, ADOPTION PENDING]` for the future legal arm. No legal arm entity exists today.

The placeholder is a name for future formation. The family records no claim that the placeholder exists as a legal person.

When the family forms a legal arm entity, a signed authority row records the formation and adoption. The row names the entity, the rights, the signer authority and the date. A legal claim waits for counsel review and a dated written resolution.

Until formation and a dated written resolution exist, this contract binds no one as a legal entity. The family does not act as a law firm.

The family does not promise a legal outcome. A person who needs legal advice consults a licensed lawyer.

## 14. Contract making and adoption method

The family makes a contract revision by this ordered method. The method follows clause 83 of `development_contract.md` revision 1.2.

1. Before any branch or commit, the drafter creates a devkit ticket and opens a GitHub issue. The issue quotes Ala's message and answers verbatim. The drafter branches only, never commits on main, and commits under the drafter's own GitHub-linked identity.
2. The drafter sends 10 hypergrill-backed automated questions to an independent agent that is not the drafter. The route is an existing family route, not a new subagent chat. The drafter records every question and answer.
3. The drafter does web research with real sources and dates. The research covers Colorado statutes text, Source addoninfo KeyValues and KV3 shape, and app store and dual-signing records.
4. The drafter runs real-world sanity checks. One check proves the addoninfo check with a real signed sample verified by a real command. One check compares cited law text against its source.
5. The drafter writes all prose through the family prose writers from prose-fundamentals. The prose gate then passes with zero findings.
6. The drafter signs into the lifestream and runs the work as MCP commands and streams there. The work uses the family streaming systems instead of many separate shell calls.
7. The drafter reaches Debian through the door and reads or writes there before reporting anything about Debian.
8. The drafter never cuts work on a time, round, context or budget claim.

The family gate reads all prose in the revision text. The gate result records the gate identity and digest. The candidate carries a digest before the gate run.

The family adopts the revision when a judge records the adoption and adopted digest. The judge records that adoption in a signed authority row. The record carries the authority.

If the judge is unavailable, another judge or court officer records the adoption. That officer works from the method and gate record. No single human is the gate.

This revision 1 is a candidate until the adoption row exists. Revision 1.2 of `development_contract.md` stays the office contract of record. That office contract stays in force until the family adopts this contract for its scope.

## 15. Evidence and records

The evidence folder for this revision uses the 2026-12-20 name under `docs/evidence/2026-12-20-ruan-legal-contract/`. It holds the hypergrill questions and answers, web research, sanity checks, prose gate result and door receipts.

The store keeps the signed addoninfo file, SQLite row, MongoDB row and audit log for each verified mod. The store keeps the notice and cure record for each false claim.

The family records a false claim as an authority row with its evidence digest. The family records each adoption and each assignment in a signed authority row.

## 16. Owner words

Ala's message of 2026-12-19 16:25, verbatim, from the 2026 record:

```text
I need a contract for a proposed legal arm of the family systems for user based verification contracts. The purpose of this is that we use the legal basis and we have systems in place for publishing publicly, and the first demo should be the landing page writer for my Deadlock mods that I have posted publically, so in the future when other individuals want to use ai with the modding systems in place, the legal framework prevents those users from using generative tools in place of real models made by real people with actual licenses. I need you to ask me some questions about desinging this as well
```

Ala's answers, verbatim:

```text
Round 1, question 1: the end user who publishes their VPK files

Round 1, question 2: Code is fine because tools are seperate like the deadlock model forge. but generative assets made just from prompting a model provider, or a model choosing a cheap and easy method of generating an asset over a licensed model or veriified artist making one is not allowed, the distinction is between who places the object, is it the provider given model? Then no. Is it a writer that verifies and checks it? it depends, is it the actual model being worked on or created, yes.

Round 1, question 3: A verified artist is someone who has a verified account on the decentralized store. So in their mod vpks we will have our own addoninfo file that handles everything that a reader would require

Round 1, question 4: same as the app store concept we have from dialin and debian you might have to re ask your questions. A false claim would be really hard to fake because even if someone lies about where AI is used, the production methods will have the agents honestly say where they made those collissions because agents use civilian systems

Round 1, question 5: US, Colorado

Round 1, question 6: Something real that can be backed and used by anyone or any private agent working from the sqlite mongodb store

Round 1, question 7: What you said sounds good

Round 2, question 5: I am not a lawyer obviously this only works within what we have this is just because people in deadlock modding are tired of ai ran modders who do everything with ai

Round 2, question 6: your best guess idk

Round 2, question 7: yes, both, the civilian systems need a good modern skill audit based frontend UI from the c++/rust shokado family framework this time

Round 2, question 8: yes

Round 3, question 9: Okay

Round 3, question 10: read before asking

Round 3, question 11: The store pulls the mark, leaves the mod up but verbose notifies users of the subscribed mod, tells the publisher that they have 7 days to disclose factual information to the store, after 7 days then automated courts will work from there from the civilians systems

Round 3, question 12: yeah
```

## 17. Sources checked on 2026-12-20

| Source | Location | Use |
|---|---|---|
| C.R.S. 6-1-105 (2025) | `https://law.justia.com/codes/colorado/title-6/fair-trade-and-restraint-of-trade/article-1/part-1/section-6-1-105/` | Statute text and history |
| C.R.S. 6-1-113 (2025) | `https://law.justia.com/codes/colorado/title-6/fair-trade-and-restraint-of-trade/article-1/part-1/section-6-1-113` | Private action text and annotations |
| Colorado OLLS 2026 printout | `https://olls.info/crs/crs2026-title-06.pdf` | Cross check of statute text |
| Valve Addoninfo.txt | `https://developer.valvesoftware.com/wiki/Addoninfo.txt` | KeyValues 1 addon metadata |
| Valve KeyValues3 | `https://developer.valvesoftware.com/wiki/Kv3` | KV3 header and syntax |
| Source 2 Wiki addons | `http://www.source2.wiki/Basics/working-on-content/addons` | Source 2 addoninfo KeyValues and KV3 |
| Android APK signing v3 | `https://source.android.com/docs/security/features/apksigning/v3` | Multiple signers and rotation |
| Debian archive signing keys | `https://ftp-master.debian.org/keys.html` | Dual signing of stable release files |

## 18. Adoption record fields

| Field | Value |
|---|---|
| Revision | 1 |
| Contract | `contracts/legal_arm_verification_contract.md` |
| Drafter | Ruan |
| Ticket | `T-RUAN-0013` |
| Issue | `https://github.com/alacripose/civilians/issues/12` |
| Gate | Family prose gate from prose-fundamentals |
| Method | Hypergrill, web research, sanity checks, prose gate, adoption row |
| Adoption authority | Judge signed authority row after gate passes |
| Human signature gate | None |
| New digest | Recorded after the gate passes and the judge adopts the revision |
