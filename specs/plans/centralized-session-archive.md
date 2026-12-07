# Centralized agent session capture, backup and search

Status: active. Combined staged capture, follow-up Drive readback, the
3,706-identity search replay, generation retention, and staged alert relay
acceptance are verified in staging. Search replay now supports verification
receipts and versioned native inputs. The production daily workflow and
comprehensive source coverage remain open.

[Vision and scope](../vision/centralized-session-archive.md)

The archive serves external search and reading. Capture jobs read the source stores. Verification, indexing, and opening search results write only to private archive or scratch directories outside BB and the coding agents.

## 1. Establish source coverage

- [ ] Inventory the workstation, its BB server, and the actual Gas City host through their supported interfaces. Resolve the account, configured environment, and store paths used by each agent, including Pi overrides and Gas City transcript mirrors or ACP captures. Identify worker-local stores and report locations that require separate enrollment.
- [ ] Compare the pinned CASS connectors and their capture hooks with Gas City's transcript readers. Record which native paths, historical copies, SQLite stores, sidecars, outputs and attachments can be discovered, captured exactly and indexed. A file with no parser should still be captured and reported as unindexed.
- [ ] Qualify CASS's existing raw mirror, logical archive, capture receipts and reconstruction path against real sources. Check whether it preserves each complete file and sidecar, how compressed rollouts and active files are handled, and what happens at its storage and free-space limits. A successful index is insufficient evidence of complete capture. [Raw mirror](https://github.com/Dicklesworthstone/coding_agent_session_search/tree/main/src/raw_mirror) · [Gas City transcript discovery](https://github.com/gastownhall/gascity/blob/main/internal/worker/transcript/discovery.go)

## 2. Capture a durable, verifiable archive

- [x] Reuse CASS raw capture where it meets the exactness contract. Extend source discovery, verified capture or archive readback only where qualification shows a gap. Capture BB through the supported history interfaces with archived and hidden coverage, paginated sequence checks, and event and asset capture. Emit a readable transcript with links to retained outputs and attachments. Compare older BB copies for distinct history and assets.
- [ ] Backfill all accessible history, then capture new and changed data daily. Key records by source machine, store and source identity. Preserve provenance, paths, sizes and content digests in a versioned manifest. Keep original bytes for file-based sessions and verify database-backed exports against the captured rows. Deduplicate identical bytes without collapsing distinct provenance or revisions. Preserve the last valid capture when files disappear, and retry missed or partial captures. A live append or rewrite requires a stable snapshot or retry before declaring coverage complete.
- [x] Backfill standalone conversation files for the Gas City Goose history. Read the database and its journal consistently. Export one directory per conversation containing a readable transcript, a structured event file and any available attachments and tool outputs. Record the source identity and hash the exported files. Compare session IDs and message counts with the source snapshot and verify that the archive folders open with ordinary file tools.
- [x] Include the Goose folder exports in the combined staging capture and build search from the archived folders. Match the session identities against the source and keep the verified baseline available. Production scheduling and other database-backed stores remain open below.
- [ ] Connect the daily pull to Backrest and restic. Keep archive payloads reachable after ordinary restic pruning. Commit durable collection progress only after the encrypted snapshot and its manifest are confirmed. Alert on stale, interrupted or incomplete captures per source. Keep lab inventory, credentials, schedules and operational evidence in private deployment configuration and the registry.

## 3. Verify the archive and search it externally

- [x] Search retained sessions with CASS after the original source path disappears. Phrase search and source filters retain machine and source provenance. The archive helper opens transcripts, outputs and attachments using the matching archived path.
- [x] Expose phrase search, source filters and opening the corresponding transcript, output or attachment through one CLI.
- [x] Save and read back the baseline index in an independent CASS workspace. Build it from retained material with all live roots absent and open the exact archived files selected by a result. Qualification of the revised folder-only inputs remains part of the daily workflow work above.
- [x] Exercise scheduled sample collection and verify the backfill through Backrest and Drive in disposable staging. Verify that a later turn appears in an archived session, that a source failure leaves the durable checkpoint intact, and that an unchanged repeat run emits zero BB and native payloads. Compare the archive manifest before opening a SQLite scratch copy. Verify a BB-only conversation with working attachment links, a native-only conversation, a Pi session and a Gas City session.
- [ ] Verify the full scheduled workflow with permanent source access, including retention when a source deletes a session and the read-only write boundary under sustained concurrent writes. Staging verified two combined runs, overdue-plan dispatch, readback after local restic maintenance, retention after deleting a session from a staged copy of the Goose store, and measured repeat repository growth. The live repeat contained changes. Actual unchanged end-to-end transfer and production-repository maintenance remain to be checked.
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
The staging scheduler and temporary relays are stopped. The central Backrest
controller is active with no conversation archive plan in its configuration.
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
- [ ] Place the production index on a suitably sized volume and verify the
  measured free-space threshold with the two-generation configuration. The
  current backup controller has 19 GiB free. The full staging replay used
  24 GiB of readback cache plus 17 GiB per index. Allow for the current,
  previous and building indexes to coexist, plus scratch space and growth.
- [ ] Exercise a scheduled run targeting the permanent repository directly, with persistent read-only source access. Activate the independent freshness monitor with the verified private alert configuration.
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
- [ ] Exercise the Codex projection policy in the full scheduled multi-source
  production profile.
- [x] Run the staged index publisher under a systemd timer. Verify that an
  unchanged set of snapshots exits successfully without rebuilding.

## Remaining qualification

- Compare the production index with the fresh staged replay. It rebuilt 3,706 identities, retained all 3,699 prior identities, and opened changed Mac and BB results from the follow-up. Verify recurring indexing with the production schedule.
- Complete the provider and worker-runner inventory. The
  [coverage record](../architecture/session-archive.md#provider-coverage)
  documents the roots observed to date and the supported providers that still
  need discovery or an index check.
- Test the full source profile under sustained concurrent writes. Staging
  already verified compressed Codex capture and indexing, raw-mirror refusals
  at the configured size and free-space limits, and a growing file that kept its
  prior digest until a stable retry.
- Qualify persistent scoped source identities and run the actual daily profile
  against the permanent repository. Verify scheduled capture and indexing,
  source freshness and delivery from the production monitor.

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
- [ ] Qualify copying for the optional BB API exporter's SQLite inventory.
  The daily BB exporter uses the copied-file path.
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
- [ ] Measure the full versioned corpus on the intended index volume with
  overlapping generations before enabling recurring production search.
- [x] Publish repository-backed verification receipts after capture readback.
  Verify that an excluded payload produces no receipt, leaves the prior
  index published, and that the corrected retry appears in the next index.
- [x] Add a dedicated archive-exporter CI job and regression tests for
  verification receipt admission and incremental Codex folders. The checks
  pass locally and in the disposable VM.
- [ ] Resolve the platform runtime boundary for first-party Python archive
  tooling and verify the new job in GitHub CI.
- [ ] Run two scheduled captures with scoped Mac, BB and Gas City access to the
  permanent Drive repository. Verify failure, catch-up, retention, and
  delivery to the intended inbox.
