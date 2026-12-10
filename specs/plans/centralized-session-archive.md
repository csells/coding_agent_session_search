# Centralized agent session capture, backup and search

Status: active, reconciled 2026-12-10. The production dashboard and project
skill use the migrated Recoll index. A real daily receipt advanced it to
14,353 distinct text locations. Pinned Drive reads passed with the old worker
offline. Historical search coverage, unattended updates on changed receipts,
recovery and deep-read performance remain open. T3 is a historical source.

[Vision and scope](../vision/centralized-session-archive.md)

The archive serves external search and reading. Capture jobs read the source stores. Verification, indexing, and opening search results write only to private archive or scratch directories outside BB and the coding agents.

## Historical backfill verified on December 7

- [x] Read back both additional captures from permanent storage. Compare the full file set, sizes and SHA-256 digests for 24,885 and 1,848 files. Verify an ordinary-file copy for external text search. Keep the earlier attempt with an extra SQLite scratch file excluded from qualified inputs.
- [x] Backfill newly identified Pi bridge and retained run files, Spork native history, non-default Claude Code and Codex profiles, separate BB databases and historical Goose copies. Record BB thread IDs separately from versions and retain the provenance of copied runs.
- [x] Check the production city transcript API for open and closed session IDs. Preserve the observed API responses, worker question and answer records, model request logs and city activity. Record missing provider messages separately from verified Goose conversations.

The private coverage report, per-source manifests and registry record identify the accepted snapshots. See [provider coverage](../architecture/session-archive.md#provider-coverage) for the interpretation of these counts.

## 1. Establish source coverage

- [x] Inventory the enrolled workstation, BB server and production Gas City account.
  The provider coverage table identifies source paths, worker recorder results,
  BB-only histories and historic copies. The API audit checked every persisted
  city session ID.
- [ ] Discover provider profile overrides within the enrolled accounts. Recheck recorder and native session directories
  during daily discovery.
- [x] Compare the pinned CASS connectors and their capture hooks with Gas City's transcript readers. Record which native paths, historical copies, SQLite stores, sidecars, outputs and attachments can be discovered, captured exactly and indexed. A file with no parser should still be captured and reported as unindexed.
- [x] Qualify CASS's existing raw mirror, logical archive, capture receipts and reconstruction path against real sources. Check whether it preserves each complete file and sidecar, how compressed rollouts and active files are handled, and what happens at its storage and free-space limits. A successful index is insufficient evidence of complete capture. [Raw mirror](https://github.com/Dicklesworthstone/coding_agent_session_search/tree/main/src/raw_mirror) · [Gas City transcript discovery](https://github.com/gastownhall/gascity/blob/main/internal/worker/transcript/discovery.go)

## 2. Capture a durable, verifiable archive

- [x] Reuse CASS raw capture where it meets the exactness contract. Extend source discovery, verified capture or archive readback only where qualification shows a gap. Capture BB through the supported history interfaces with archived and hidden coverage, paginated sequence checks, and event and asset capture. Emit a readable transcript with links to retained outputs and attachments. Compare older BB copies for distinct history and assets.
- [x] Backfill the accessible retained captures and verify the ordinary-file
  result. Fifteen accepted snapshots, per-observation provenance and six
  independently reproduced database projections account for the verified
  source history. Absent history and denied stores remain documented gaps.
- [x] Verify capture of only new or changed payloads, lifetime retention after
  deletion, stable identity across days, and deferred reads during concurrent
  writes. Natural production dispatches have their own verification gate.
- [x] Backfill standalone conversation files for the Gas City Goose history. Read the database and its journal consistently. Export one directory per conversation containing a readable transcript, a structured event file and any available attachments and tool outputs. Record the source identity and hash the exported files. Compare session IDs and message counts with the source snapshot and verify that the archive folders open with ordinary file tools.
- [x] Include the Goose folder exports in the combined staging capture and build search from the archived folders. Match the session identities against the source and keep the verified baseline available. Full production verification and additional database-backed stores remain open below.
- [x] Connect the daily pull to Backrest and restic. Keep archive payloads reachable after ordinary restic pruning. Commit durable collection progress only after the encrypted snapshot and its manifest are confirmed. Alert on stale, interrupted or incomplete captures per source. Keep lab inventory, credentials, schedules and operational evidence in private deployment configuration and the registry.

## 3. Verify the archive and search it externally

- [x] Search retained sessions with CASS after the original source path disappears. Phrase search and source filters retain machine and source provenance. The archive helper opens transcripts, outputs and attachments using the matching archived path.
- [x] Expose phrase search, source filters and opening the corresponding transcript, output or attachment through one CLI.
- [x] Save and read back the baseline index in an independent CASS workspace. Build it from retained material with all live roots absent and open the exact archived files selected by a result. Qualification of the revised folder-only inputs remains part of the daily workflow work above.
- [x] Exercise scheduled sample collection and verify the backfill through Backrest and Drive in disposable staging. Verify that a later turn appears in an archived session, that a source failure leaves the durable checkpoint intact, and that an unchanged repeat run emits zero BB and native payloads. Compare the archive manifest before opening a SQLite scratch copy. Verify a BB-only conversation with working attachment links, a native-only conversation, a Pi session and a Gas City session.
- [x] Verify the full scheduled workflow with permanent source access, including retention when a source deletes a session and the read-only write boundary under sustained concurrent writes. Staging verified two combined runs, overdue-plan dispatch, readback after local restic maintenance, retention after deleting a session from a staged copy of the Goose store, and measured repeat repository growth. The live repeat contained changes. Exact repeats of the three source manifests emitted zero payload files. A sustained-write test deferred unstable generations and then verified the final committed generation. The first natural dispatch passed three-source Drive receipt verification. The production repository passed structural verification and sampled pack reads. A prune simulation found zero removable blobs. The second natural dispatch passed. Both starts matched their previously scheduled journal entries, and the independent freshness monitor passed after each run.
- [x] Record evidence and known gaps per source, instructions for verifying the stored files and searching them externally, and the independent means of retrieving the encryption key. Present the staged candidate with archive verification and search evidence.

## Source ownership

Reusable CASS discovery, raw capture, archive verification and search changes belong in CASS. Keep lab-specific collection and Backrest integration with the home-lab backup platform, using private deployment configuration for machine bindings and access. Exercise the candidate against actual services in disposable staging before any production change.

## Candidate verification

The candidate captures native bytes and verifies them when reading files from
the raw mirror into scratch space. CASS indexes verified BB exports in a separate
archive workspace. The home-lab controller integration
adds native file and SQLite set capture, live and historical readable BB exports,
a Backrest success checkpoint, and an independent search index job.

Disposable staging verified the native Mac and production Gas City profiles
by reading files back from the encrypted Drive repository. A separate snapshot contained all 406 live
BB threads and 435 thread versions from three older BB copies. Some older
copies held event records and retained outputs absent from the live database.
The full BB baseline used a consistent read-only SQLite projection after the
CLI timeline endpoint timed out on a large thread.

Two scheduled sample capture runs verified that a durable checkpoint skips
unchanged BB and native payloads. A prior encrypted snapshot was rejected when
its generation differed from the active receipt. Real Codex, Claude Code and
Pi sample files from the raw mirror matched their source bytes. Tampered
native and BB payloads failed verification. Search on a rebuilt CASS index found
Mac and Gas City conversations with source provenance and retrieved exact
Goose SQLite and WAL bytes directly from an encrypted snapshot.

The first full CASS scan reported 13 Codex rollouts above its default 100 MiB
read budget. All 13 were present and verified in the native archive. Targeted
indexing added 12 with the supported 1 GiB budget. For the largest
rollout, the private search copy omits top-level compaction snapshots ignored
by the connector. CASS indexed that conversation and the original archived
rollout kept its verified SHA-256 digest.

Staging loaded the saved CASS index in a fresh workspace with the live source
stores unavailable. It verified the encrypted snapshot and prepared the CASS
checkpoint for the new index path. The index held 3,675 records and returned
BB, native Codex, Pi and Gas City results. The Codex hit predates the oldest BB
records. Fetching the archived Codex and Pi files verified both digests.

The staging selector profiles establish observed coverage for the Mac account,
its BB server and the production Gas City account. The live worker recorder
held zero rows and a separate Pi worker session store was absent. Other agent
stores need discovery checks when a new provider or execution host is added.
The staging scheduler and temporary relays are stopped. The central Backrest controller now runs a dedicated keep-all conversation archive plan.
After the temporary staging repository was removed during lab cleanup, the
captured Mac, BB and Gas City baselines were copied to a dedicated encrypted
Drive repository and checked against their manifests after readback. The earlier permanent index
snapshot contains 3,675 conversations and directs search results to the new
retained captures. The archive CLI found a BB conversation in the index and
opened its transcript and an attachment from Drive, verifying both against the
capture manifest.

## Folder-based workflow milestones

- [x] Qualify the Goose exporter on the verified Gas City Goose baseline. Preserve every source message row and session identity, materialize available images and tool results, and confirm an unchanged capture writes no payload files.
- [x] Rebuild the Gas City Goose index from its retained JSONL folders in a fresh workspace. Open a matching transcript and an image attachment from a restic readback with its extraction cache unavailable.
- [x] Exercise a Backrest timer on the disposable VM. Require a verified checkpoint advance. Qualify source-unavailable behavior, the freshness check, and readback after pruning the staging repository.
- [x] Check the configured VS Code stores and VS Code Copilot file discovery. The four captured SQLite stores contain a single chat index entry, with a matching empty-window native file. The file has zero requests and was copied and verified on Drive.
- [x] Backfill the current 220 Gas City Goose sessions into the permanent archive as folders. Verify the 1,529 files on Drive. Exercise catch-up from the older capture, compare the indexed session IDs and current payload link, and test a concurrent writer on the staged data copy.
- [x] Verify that a new collector can start from a scoped, manifest-verified baseline and that it rejects a digest mismatch.
- [ ] Discover and verify other configured database-backed stores as they are enrolled. Export database-backed conversations where history is independently readable and report sources with only metadata or unavailable transcripts.
- [x] Run the combined Mac, BB and Gas City capture twice through Backrest's disposable timer. Verify checkpoints, catch-up dispatch, restic maintenance, and separate stale and incomplete-source failures in the staging monitor journal. Measure repeat payload and repository growth.
- [x] Rebuild CASS from the first combined snapshot and the historical captures. Verify the 3,699-record index and open one archived result from each of the three current sources.
- [x] Send the combined staged capture through the registered Drive transport and read back all three manifests and payloads. Preserve the existing permanent snapshots.
- [x] Exercise a restricted source key on disposable staging and verify the returned archive files. Confirm that it cannot run arbitrary commands or request reverse forwarding.
- [x] Read back the follow-up files from Drive and index the exact qualified snapshot in a separate workspace. Search and open a changed Mac and BB result from that snapshot.
- [x] Exercise separate stale and incomplete emails using the archive alert sender. The authorized destination is recorded in private configuration. The outbound relay accepted both labeled tests and repeat checks suppressed duplicates.
- [x] Rebuild the combined archive in a fresh CASS workspace after adding the follow-up. Verify all 3,699 prior identities remain present and search opens the newer Mac native and BB current results.
- [x] Publish a fresh search generation for a changed snapshot set. Verify that a failed replay preserves the previous pointer, that unchanged snapshots skip rebuilding, and that the next published generation can open files from the follow-up capture.
- [x] Implement and qualify opt-in retention of completed, managed derived index generations. Verify two-generation retention, waiting for active readers, keeping opened results and unmanaged directories, and leaving all raw snapshots available.
- [x] Measure the full replay footprint and implement a free-space check
  before building a published generation. Verify that low space preserves
  the published index and that a viable limit allows publishing with two
  managed generations.
- [ ] Size permanent storage for the selected Recoll index, its working files
  and expected growth. Verify free-space handling during a real update.
  The earlier 24 GiB readback cache and 17 GiB index were CASS measurements.
  The overlapping CASS generations were qualified separately on the retained
  volume. Recoll now owns dashboard and skill search.

- [x] Exercise a scheduled run targeting the permanent repository directly, with persistent read-only source access. A manual production dispatch passed readback for all three sources and the independent production monitor reported healthy.
- [x] Investigate the 5,227-byte Codex checkpoint gap. Verify the retained prefix against the longer live rollout and read back the longer capture from Drive.
- [x] Audit projected Codex items against the retained rollout events.
  Verify ordinal, turn and item identities for all 497,564 projected items
  across 2,828 threads. Compare user and assistant message text. All
  projected messages matched on text. Some tool and ancillary fields
  require additional conversion or differ in direct comparisons.
- [x] Export the Codex projection into conversation folders. Verify all 497,564
  item rows, 16,918 turn rows, and 2,828 checkpoint rows against the captured
  database and journal. Verify that a repeat capture of the exported folders
  emits only the manifest. Read back the 5,656 files from the permanent
  repository and verify their digests. Preserve the original capture for
  provenance.
- [x] Add an incremental Codex projection mode to native capture. Verify
  initial folder generation, an unchanged manifest-only repeat and a new
  revision against real captured Codex rows in staging.
- [x] Exercise the Codex projection policy in the full multi-source production profile. A manual dispatch of the daily plan reported 2,879 projection folders and passed snapshot readback. Clock-triggered dispatch is tracked separately.
- [x] Run the staged index publisher under a systemd timer. Verify that an
  unchanged set of snapshots exits successfully without rebuilding.

## Remaining qualification

1. **Daily capture.** The December 8 and 9 scheduled production runs passed Drive receipt, manifest and freshness checks for the same three scopes. The earlier manual run has a separate receipt. Catch-up, interrupted-source retry, unchanged transfers and retention after deletion were exercised in staging.
2. **Alerts.** The hourly production monitor reported the first capture failure and the designated inbox received its message. The stale and incomplete test messages were also found in the recipient mailbox. The monitor cleared the incident after verifying the production checkpoint for all three sources. Duplicate suppression passed in staging.
3. **Recurring discovery.** Reconcile configured profiles, provider registrations, plugins, workspace overrides, historical copies and Gas City worker stores with the CASS connectors and Gas City readers. Enroll new roots as they appear. Report readable, empty, inaccessible, partial and unindexed sources independently; preserve exact native files even when parsing fails.
4. **External search.** Both full generations passed historical search and independent offline readback. Verify a daily production capture advances the index on the qualified volume. Open the changed transcript and an earlier retained version through the dashboard and check the remaining capacity.
5. **Capture assurance and tooling.** Staging exercised sustained writes, native sidecars, raw-mirror limits and the optional BB inventory on a private database copy. Runtime prerequisites are recorded in the registry archive operations guide.
6. **Worker transcript coverage.** Trace the production worker execution path and verify a real new turn produces a durable provider transcript that capture can read. Keep the historical missing-message count visible. Revisit past sessions if another surviving transcript source is identified.
7. **Scope exception.** The owner excluded Warp’s local conversation store from discovery, collection and coverage alerts. Preserve existing BB history and earlier captured material.
8. **Staging cleanup.** After production verification, preserve the evidence and rollback artifacts and retire the dedicated archive staging VM, its disks and its remaining temporary access.

[Current architecture](../architecture/session-archive.md)

## Adversarial review follow-up

- [x] Reject a snapshot with a missing or changed manifest-listed payload.
  Staging rejected a real restic exclusion and a same-length payload change,
  retained the previous checkpoint, and captured the correct bytes on retry.
- [x] Distinguish required source folders becoming unavailable from valid
  deletion of the last session. Reject absent required directories while
  accepting an empty enrolled directory. Verify BB attachment byte changes,
  disappearance, and return independently of database metadata.
- [x] Copy the Goose and BB daily-path SQLite file sets before opening them.
  Staging exported 220 real Goose conversations with committed WAL frames
  and did not create a shared-memory file in the source directory.
- [x] Qualify copying for the optional BB API inventory in a separate candidate. The Mac returned revisions for all 410 real threads. A disposable VM read a committed WAL and verified that the source file set and bytes stayed unchanged. The daily BB exporter already uses the copied-file path.
- [x] Retry explicit SMTP rejection and route outer probe timeouts to the
  failure notification path. Persist failed backup attempts independently of
  snapshot age. A disposable Backrest timer caught a source failure and
  recovered on its next run. SMTP rejection and timeout checks used
  injected failures without sending email.
- [x] Rebuild a missing published index on an unchanged timer run. The
  next replay skipped rebuilding the recovered index. Verify workspace and
  date filtering against the actual staged index.
- [x] Key BB search revisions on all verified thread files. In the
  disposable VM, rebuild the importer, index two captures with identical
  events and different retained output, and find both outputs at their
  corresponding source paths.
- [x] Implement opt-in replay identities for native rewrites. In a real
  staging restic repository, find both versions through the enrolled source
  filter and open each version's verified Goose transcript. Search for a
  distinct final message in each of three real Codex rollout revisions and
  open its original retained bytes.
- [x] Add optional per-snapshot readback eviction. Rebuild a 220-conversation
  index, search for a captured message, and open the verified transcript
  directly from restic after eviction.
- [x] Measure the mirror and replay footprint across three revisions of a
  127 MB Codex rollout. The sampled peak was 512 MB and the retained native
  mirror was 382 MB. The unpacked readback cache ended empty.
- [x] Measure the full versioned corpus on the intended index volume with
  overlapping generations before enabling recurring production search.
- [x] Publish repository-backed verification receipts after capture readback.
  Verify that an excluded payload produces no receipt, leaves the prior
  index published, and that the corrected retry appears in the next index.
- [x] Add a dedicated archive-exporter CI job and regression tests for
  verification receipt admission and incremental Codex folders. The checks
  pass locally and in the disposable VM.
- [x] Verify the archive-exporter job on the released controller source. [Registry Tests run](https://github.com/csells/home-lab-registry/actions/runs/47880712351).
- [x] Establish the runtime boundary against the released Backrest hooks and
  the staged command interface. The Rust dashboard and TypeScript UI delegate
  source and controller operations to the existing Python runtime. CASS import
  and search run as Rust binaries. Linux ran Python 3.13 and the Mac exporter
  ran Python 3.14. Runtime prerequisites are documented in the registry
  repository's archive operations guide.
- [x] Run two scheduled captures with scoped Mac, BB and Gas City access to the
  permanent Drive repository. Verify failure, catch-up, retention, and
  delivery to the intended inbox.


## Cumulative file archive and daily observation

The archive must store ordinary files under
`agent-sessions/<machine>/<agent>/<day>/<session-id>.<ext>`. Keep a stable
bucket and capture every observed turn through the lifetime of the session.
Daily collection and missed-run catch-up are the agreed cadence. Turns removed
entirely between observations may be unobservable. Keep the source bytes and
immutable revisions after deletion, compaction and rotation.

The collector candidate keeps prefix extensions flat and promotes rewritten or
multipart sessions to directories. A real BB thread passed shorter-replacement,
retry and restic readback in disposable staging. The dashboard candidate uses
owner Google sign-in and automatic controller-side repository unlock.

- [x] Replay the fifteen accepted historical captures including the manual
  supplements. Pin source manifests, compare content digests, group renamed
  provider streams by native ID and export historic database rows using the
  corresponding retained journals. A per-observation ledger accounts for
  source-only evidence and separately records prompt-only histories.
- [x] Verify cumulative browsing, revision-aware file search and subsequent
  daily delta consumption. Compare source IDs, file hashes and counts.
  The three-source restic readback preserved all 5,181 records. All three
  unchanged source manifests emitted zero repeated payload files.
- [x] Reconcile native-reader and readable-export coverage. Their initial
  union missed 305 IDs. Raw text import supplied all 305. Filtered lexical
  searches opened exact Pi, Claude Code and Codex files from this set.
- [x] Import every catalog ID into canonical CASS storage. The complete
  scheduled staging import read 8,621 current or historical text observations
  for 5,181 IDs. Separate lexical checks found a removed BB passage, a
  historical-only Goose transcript, and a prompt-only history.
- [x] Verify the full scheduled lexical publication, exact searches and an
  unchanged overdue timer dispatch in disposable staging. The coverage receipt
  matched all 5,181 IDs. The complete index with pinned files used 30.94 GiB
  counting unique file inodes. A layout-only successor preserved every digest
  and reused the search postings while returning the new flat paths.
- [x] Qualify persistent storage for overlapping index generations, the file
  collection, and capture scratch space on the intended permanent host.
  The dedicated-worker verification below covers both publications, the
  independent offline digests and removal of temporary access.
- [ ] Finish the remaining qualification above. Keep production schedule evidence,
  staging evidence and historical missing-turn counts distinct.

### Cumulative candidate verification

The ordinary-file replay contains 5,181 archive IDs across 21,290 files. This
includes independent BB histories, native transcripts, prompt-only histories,
provider views and worker metadata. There are 1,493 retained earlier file
versions. An independent file enumeration matched every catalog path. Two
independent projections of the six historical database observations gave the
same manifest digests.

The registry dashboard staging candidate lists the cumulative collection
through its owner SSO. Browser testing opened a historical Goose transcript
and searched for a BB passage surviving only in a previous revision. A seeded
daily capture retained the historical IDs, caught a source outage and verified
the preceding snapshot remained served. Incremental restic verification read
two session files after a rewrite and zero after an identical repeat.

The full-profile production schedule and its existing verification automation
remain enabled. Keep two natural dispatches separate from the first manual
production receipt. A 112 GiB persistent volume has been provisioned within a 128 GiB reservation. Full overlapping publication and scratch-space measurements are tracked above. Its controller had
13.6 GiB free against a 22.21 GiB verified readable baseline before indexing.


The next three-source verification flattened 162 sole transcripts that had
nested source names. All 21,290 files remained represented, with zero changes
to session/member digests. Native and canonical CASS search returned archived
files in the corrected layout. Exact queries opened the retained BB revision
and a prompt-only record. The persistent timer dispatched after an overdue
stamp and retained the same published index and layout.

### Recovered qualification failed (December 8, 7:40 p.m. Pacific)

The recovered invocation ran for 74 minutes and reached 11,727 index-phase
conversations before the cgroup OOM killer stopped CASS. Peak RAM and swap
both reached the configured 2.5 GiB limits. The baseline remains selected;
there is no second-generation receipt or independent offline readback.
The volume has 44.4 GiB free. Both registry records now carry the failure
and were read back. This is a failed qualification, not a published successor.

Further verification requires resolving index memory demand within safe guest
capacity. Repeating the same run unchanged is not a useful recovery. The VM
was not restarted. The volume connection and compressed swap remain available
for recovery; temporary identity, block and swap cleanup is not verified.
Daily backup and the December 9 receipt verification remain untouched.


### Full-size index worker qualification

On December 9, the full run passed on a dedicated 24 GiB worker with no
additional service memory cap. Peak service memory including page cache was
22.73 GiB. With both index generations and capture scratch present, 66.31 GiB
was used and 42.24 GiB was free. Each generation returned the historical
search result and covered all 5,181 archive IDs. An unchanged repeat kept the
same successor. After detach, the storage host verified each active catalog
against its prepublication SHA-256 digest and hashed both versions of the
changed transcript. Both hashes matched their catalogs and the successor
matched the source observation. Temporary credentials and transport were
removed. The allocator released the indexing worker and the dashboard remained
on its review lease. The second natural capture passed its independent Drive
check. Verification of the first provider-recorded worker turns remains open.

## Fleet conversation coverage

Keep the daily capture and Drive transfer with catch-up. Inventory producers by machine, account and provider, including production workers and non-default profiles. Record explicit exclusions and periods with no independent historical denominator. A successful job or search index cannot certify that every conversation reached it.

- Enroll T3 Code using the active v2 thread store, ordered messages, tool items, runs, provider bindings and native Claude/Codex files. Reconcile source IDs and hashes for the historical backfill and a later exchange through Drive.
- Record worker invocation, ordered output, termination and interruption at the executing provider. Verify a real tool exchange and an interrupted run independently from the remote archive. Preserve earlier partial answers and identify any surviving provider copies.
- Keep durable source history until a verified Drive receipt covers its contiguous sequence. Verify that a deleted session and a removed turn survive a missed daily run, a crash and retry. Keep unacknowledged data.
- Compare every enrolled producer's independently observed starts, events, byte hashes and completion markers against the retained files at a common cutoff. Resolve evidenced mirrors and show complete, partial, missing, excluded and unknown coverage separately. Alert on silent producers, missing ordinals and stale receipts. Compare every BB stream and attachment, including large threads.

### Verified coverage and collection boundaries (December 9)

Production collection covers the operator Mac, the BB server and the production worker host. Enroll the T3 production source as the fourth source. Exclude separately owned staging and trial guests from transcript collection. Report those guests separately using inventory observations. A stopped guest has an unknown transcript count. Staging qualification receipts belong to test evidence. Keep existing retained history forever.

- [x] Backfilled all seven T3 threads and 14 native files. Independent Drive readback matched 738 source rows across 19 scoped tables, including all 39 messages and 213 turn items. The staging CASS index admitted all 21 archive IDs. A content search opened each of the seven full T3 message files. Native and T3 IDs can overlap logically.
- [x] Exercised the live T3 exporter twice through the review collector and restic. The first run transferred 98 files and the second transferred zero payload files. A persistent, time-limited review timer is configured for daily catch-up. These two dispatches were manual.
- [x] Verified the shared Pi launcher against a real inference endpoint, with a real tool call and a forcibly interrupted run. The intact stream contained 52 ordered events and the interrupted stream contained two. Both matched their files on Drive. The unsealed run stays partial. This verifies the candidate launcher; historical city records still have gaps.
- [x] Exercised Claude Code and Codex lifecycle hooks in isolated real clients. Two CLI-side test transcripts were removed before daily collection. Both survived in the retained tree, including a pre-rewrite turn. Repeating the collection emitted zero changed files.
- [x] Reconciled 449 BB thread streams and 1,318,085 ordered events against a consistent source transaction. Checked 331 attachment associations. The review dashboard opens the T3 files. The separate verification report records coverage at the source cutoff. That review catalog contained 5,241 source IDs, including mirrors, partials and metadata-only histories.
- [x] The live registry identified four enrolled producer bindings, three separately owned staging guests and fourteen retired producer records. The running trial had 13 Codex filenames. The other two guests were powered off and their transcript counts are unknown. No transcript contents were collected from those three guests. A pre-transfer test rejected each guest. Checking a real T3-only receipt against the four enrolled bindings correctly flagged the three missing sources and omitted every excluded guest.
- [x] Captured all four enrolled production sources together in a manually dispatched review job. Independent restic readback verified its receipt and all four source manifests. The first run found 140 changed Mac files, 125 BB files, three worker-host files and zero T3 changes. No files were deferred and no attachment was reported missing.
- [x] Repeated the four-source capture directly from the review VM with expiring exporter credentials. Readback verified 25 changed native files, 44 BB files, four worker-host files and zero T3 changes. No deferrals or missing attachments were reported. The review timer is enabled daily at 3 p.m. Pacific December 10–16 with catch-up. Its first dispatch is still ahead. Production collects three sources on Drive.
- [x] Verified native recorder continuity on three real CLI journals in staging. A missed upload, journal rewrite and low-space check exercised the alert and retry paths. A separate forced termination during replay of a native compaction hook left a detectable unfinished operation after retry. The recovered transcript matched the source.
- [x] Joined 453 provider links across 429 BB threads to native history. Of 119 links missing from the staged native catalog, 44 now have independently verified native transcripts on Drive. The cumulative browser retained every previous catalog entry and added those 44, reaching 5,285 source IDs. A complete newly added file matched its source digest through the browser.
- [x] Verified eight older versions of the recovered native files against three daily Drive captures. Each was a byte-for-byte prefix of its retained successor. Two genuine daily Drive receipts also supplied successive versions of a growing BB thread. Both versions were searchable and readable byte-for-byte in a staged CASS index.

### Remaining coverage and verification

- [ ] Verify scheduled capture against the active source inventory, a referenced attachment and a new non-default profile. A new T3 exchange requires an enrolled successor after retirement. The observed T3 store has seven threads, 39 messages, 213 turn items and no attachment. Check inventory drift and freshness alerts on the scheduled path.
- [ ] Verify retention through a real provider compaction, interrupted capture and missed upload on the production CLI, BB and executing worker paths. Check each worker role and monitor acknowledged journal positions and source free space. The shared worker launcher passed staging tests. The production worker check found no provider messages or recorder events for 158 known city session IDs.
- [x] Recorded observed event bounds for each of the 75 remaining Claude provider links. They map to 75 retained BB threads with linked events from August 29 through November 6 UTC. Native transcripts were absent from the inspected files and archive checkpoints. The CLI start and end times remain unknown. Track the 243 prompt-only native identities separately. Reopen historical reconciliation if another source is identified.
- [ ] Verify that the production delivery timer applies its next changed receipt unattended and catches up after downtime. The December 10 receipt and replay passed at cutover. Latest-only search and both historical pins passed readback. The registry dashboard and project search skill share this index. CASS remains optional.


### Historical Recoll verification on December 10

The staged registry admitted 2,023 historical BB transcript references from
six Drive snapshots. With its input offline, all 508 distinct versions across
418 threads had Recoll entries. The dashboard found the primary Gwen, allocator,
Acquire and archive threads and returned all four full transcripts with matching
source SHA-256 values. The largest read covered five pages. The larger corpus
and automatic receipt catch-up remain under qualification in registry plan 0011.


Search selection was changed to the latest retained transcript per session.
A staged historical BB comparison matched the expected latest content hash for
all 418 thread IDs. A real two-day search returned the later pin only. Both
pins still read back in full from the encrypted archive. Full-corpus and
scheduled refresh verification remain in the registry plan.

The wider staged readback qualified both daily receipts end to end. Recoll
contained exactly 14,149 selected latest file locations. Dashboard searches in
all four machine folders returned results that opened from Drive with matching
digests. Search included 5,037 of 5,285 reference session IDs. The 243 Claude
prompt-only IDs have verified source rows on Drive and need individual search
entries. Five later BB sessions fall outside the tested receipts. The registry
plan tracks those follow-ups, non-dialogue source classification and permanent
scheduled operation. The staging result measures membership in the selected
set. It does not establish complete source coverage.

### Permanent search without a historical rebuild

Move the populated Recoll/Xapian index and its consistent locator, receipt
checkpoints and configuration from the retiring worker host to a persistent
production VM on another host. Use the existing writer lock and preserve
absolute file URLs. Verify hashes, membership, scoped searches and pinned
Drive reads before switching the dashboard and project skill. Serve at verified
parity after a real daily receipt advances the migrated index. Track historical
gaps openly and fill them incrementally after cutover. Keep the old
reader available until the replacement operates independently. An incompatible
copy stops migration; rebuilding the corpus is outside the migration plan.

Advance the copied index from each verified daily receipt. Catch up from the
last committed receipt after downtime, reuse unchanged postings and retry
unclassified inputs explicitly. Verify a natural update, replay and crash
recovery. Store encrypted off-host checkpoints and prove a replacement VM
can resume by applying only later receipts. Use a single authenticated
stream for full agent reads by pin and measure search and open latency.
The registry repository owns implementation and acceptance in plan 0011.

On December 10 the production dashboard and project skill moved to the copied index. The destination matched all 14,149 baseline search locations. After the next real daily receipt, both workers served 14,353 locations and identical results across the four machine folders. The production dashboard opened a pinned transcript in a rendered browser, and the production reader verified a newly indexed December 10 transcript against its Drive digest. The registry plan tracks the remaining recovery and coverage checks.

The December 10 scheduled four-source staging run fired at 3 p.m. Pacific and stopped before capture because the registry had retired T3 earlier that day. Independent readback of the preceding manual capture verified all four manifests (25 changed Mac files, 44 BB, four Gwen and zero T3), zero deferrals and zero reported missing attachments. The retained T3 baseline covers seven threads, 39 messages and 213 turn items. A new four-source scheduled receipt would require an active T3 successor. Production continues to capture its three enrolled sources.

The encrypted search checkpoint passed independent readback of all 35,798,159,360 bytes. After the old search guest shut down with its disk retained, the production dashboard and project skill still reached the persistent index and a newly captured transcript passed its digest check.
