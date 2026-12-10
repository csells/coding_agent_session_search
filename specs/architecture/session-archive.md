# Agent conversation archive

## Capture and retention

The archive keeps conversation history for external search and reading. Source
integrations read BB and native agent stores. The verified baseline is stored
as encrypted restic snapshots on Google Drive. The released Backrest hooks
prepare captures and advance the collection checkpoint after checking the
snapshot receipt and manifests. Daily scheduling was exercised on sample
profiles. Two combined captures passed in disposable staging. Backrest schedules the production plan daily on its last-run clock. The December 8 and 9 journal entries matched their scheduled starts, and the capture receipt and all three source manifest hashes matched on Drive for each run.

The [home-lab exporters](https://github.com/csells/home-lab-registry/tree/70d8dcc45b3c01db716a160d99d85938a4f9b0fa/backup/exporters) implement BB history projection, native file and SQLite capture, and scheduling hooks. The controller has that release installed. The production plan uses a separate restricted source identity for each of the three profiles. An independent hourly timer checks freshness and source completeness. A real failed run triggered an email confirmed in the designated inbox. A manual dispatch of the same production plan then passed Drive readback and published a verification receipt. The independent probe returned healthy for all three sources. CASS
implements raw mirror capture and verified readback in
[src/raw_mirror/store.rs](../../src/raw_mirror/store.rs) and the
[archive CLI](../../src/bin/cass-native-backup.rs). BB exports already contain
readable transcript and asset files. The verified baseline indexes Goose
using the retained database and journal. The staged `goose_databases`
policy exports each Goose session into a folder with a transcript, JSONL,
session metadata and available embedded assets. The captured database and
journal are excluded when this policy is used. The archive index job lays
out the JSONL files for the existing Goose connector in its private mirror
and ties each search hit back to the retained folder and its manifest.
Drive readback verified the Goose folder export. A fresh staging index matched
all 220 session IDs from the archived JSONL files, independently of the
historical index snapshot. The live source catch-up emitted one changed folder.
The collector accepts a scoped, verified baseline manifest for its first run.
Its independent freshness check reads the committed snapshot, validates the
source scopes and rejects stale or deferred inputs. An isolated Backrest
timer advanced the checkpoint. Goose conversation files and their events survived deleting a session from a staged source copy and subsequent repository maintenance.
A combined staged capture passed Drive readback. Its separate CASS replay
rebuilt 3,699 records and passed search-and-open checks for Mac, BB and Gas City. Its repeat passed the
independent freshness check, and the staged journal recorded stale and missing
attachment failures separately. The outbound mail relay accepted both staged email tests. The monitor
suppressed duplicate conditions and cleared incident state on recovery.
The archive indexer's published mode builds a fresh workspace for a changed
snapshot set and switches its generation pointer after validation. Reusing
the same CASS workspace rejected nine changed Mac files whose prior source
proofs did not match. The generation test preserved the previous index on
failure. The full fresh follow-up replay retained all 3,699 earlier identities,
indexed 3,706 in all, and opened verified Mac and BB follow-up results.
A qualified Drive follow-up is selected by exact snapshot ID. Its first
upload contained an unmanifested SQLite scratch sidecar and was excluded
from qualified selection after a clean readback passed.
Opt-in derived retention keeps the current and previous managed indexes and
waits for active readers before retiring older ones. Opened result files and
restic captures remain available. The publisher can require a configured
amount of free space before rebuilding, preserving the existing generation
when the workspace is too full. It skips that check on unchanged input.
A staged systemd timer verified a successful unchanged run.
Staging measured 24 GiB of readback cache and 17 GiB for one index. Size the
production index volume for the shared cache and three overlapping indexes,
plus scratch space and growth. The later CASS volume trial verified this two-generation configuration.

## Dashboard and skill search

The production registry dashboard and project search skill share the persistent Recoll and Xapian index.
The registry receipt importer verifies source member hashes and selects the
latest retained transcript members. Recoll indexes those members with stored
document text disabled. The locator catalog keeps earlier snapshot, member
and digest references for full reads through the authorized restic reader.
A four-machine staging readback verified the baseline. Production copied the
existing index and applied a real daily receipt incrementally. Its sender checks
every 15 minutes for unapplied verified receipts. After the previous worker
shut down, production search and exact reads from Drive still passed. The active
plan tracks unclassified inputs, the next unattended change, crash recovery
and a clean-machine drill from the verified encrypted checkpoint.

## Optional CASS archive search

The [BB reader](../../src/bin/cass_native_backup/bb.rs) indexes verified BB
events and retained outputs in CASS. The home-lab index job reads retained
snapshots and builds a separate CASS workspace. Search results retain source
provenance. The archive CLI searches by source and agent and opens results
in private storage. It checks cached and downloaded files against their
capture-time digests. The saved index can be loaded independently of the source stores.

Staging verified byte-for-byte native readback and external search for BB,
Codex, Pi and Gas City. It exercised both a successful Backrest checkpoint and a
failed source run. The daily schedule, freshness alerts, and remaining
coverage and lifecycle checks are tracked in the
[active plan](../plans/centralized-session-archive.md).


## Provider coverage

Two manual Drive supplements extended the verified baseline on December 7. Readback matched the exact file set and capture-time SHA-256 for all 26,733 files. The private ordinary-file copy supports text search. The 3,706-identity staged CASS replay covers the earlier snapshot set. The released selector accepted both exact snapshot IDs and their archive roots. Full replay and search verification for the supplements remain open.

| Source | Verified capture and coverage limits |
| --- | --- |
| BB | 410 threads in the main database and 8 distinct threads in another local BB database. A 342-thread historical copy overlaps the main set. The three older upgrade copies preserve 435 thread versions. The latest three exports reported zero missing attachment references. |
| Codex and Claude Code | The supplements include non-default profiles, rollouts, retained CLI output and historical copies. The earlier full replay indexed 2,397 Codex records against 3,366 distinct archived rollout IDs. All 2,397 indexed IDs matched the archive. The other 969 IDs have 970 retained versions containing session metadata and settings events. Of those versions, 959 also contain compaction records. None contains a user or assistant message event. |
| Pi and Spork | The two BB Pi bridge directories held 12 distinct native session IDs. Across bridges, qualification profiles and retained runs, 37 files had 36 distinct Pi header IDs. The original bytes preserve one unparseable line. Spork has a native role/message file, a rollback copy and a BB thread. |
| Goose and Gas City | The production Goose baseline has 220 sessions. The supplements include model request logs, worker Q&A, city activity and separately attributed historical Goose copies. All 158 persisted city session IDs returned empty raw and structured message arrays and a transcript-unavailable diagnostic. The worker recorder had zero calls and zero events. |
| Other providers | The inspected Docker Agent store had zero sessions and session items. The verified VS Code chat had zero requests. The owner excluded Warp’s local conversation store from ongoing collection and alerts. |

Conversation counts, search records, runtime streams and source copies use different identities. Retain the observed capture path and source identity even when two copies have identical bytes. A local historical copy alone cannot establish where the agent executed.

CASS and Gas City use different discovery rules. Gas City release 1.5.0 checks
session identifiers for providers including Pi, Amp, and Copilot and can fall
back to working-directory matching. It also supports per-agent ACP transport.
A provider appearing in either project's catalog establishes support for that
provider, while enrollment depends on finding the configured store on the
machine that wrote it.
[Gas City discovery](https://github.com/gastownhall/gascity/blob/v1.5.0/internal/worker/transcript/discovery.go) · [Gas City configuration](https://github.com/gastownhall/gascity/blob/main/docs/reference/config.md)

A bounded Mac scan found no native conversations at the default standalone
paths checked for Pi, Gemini, Copilot CLI, OpenCode, Goose, Droid, Amp, Qwen,
Cursor, Kimi, Cline, or Roo. Coverage is still open for provider overrides
outside the checked roots and for worker-local stores beyond the observed
production host.

An item audit matched 497,564 Codex projection records across 2,828 threads
to retained rollout events by ordinal, turn and item ID. User and assistant
message text matched. Some tool and ancillary fields require additional
conversion or differ in direct comparisons. The home-lab projection exporter
writes a readable transcript and structured JSONL for each Codex conversation
from the verified database and journal. Every exported projection row matched
the captured SQLite values in staging. Drive readback verified all 5,656
exported files. CASS continues to index the native
rollouts. The native capture policy can now export changed Codex projection
folders and reuse the prior digest inventory on unchanged input. The production daily profile includes this policy. The archive retains the
projection and journal with the native rollout files. A dedicated encrypted
restic repository on Google Drive holds the verified Mac, BB and Gas City
baselines and a separate CASS index. A readback verified the captures against
their manifests. The full-text index is queried in a private CASS workspace and
each transcript or attachment opened from the archive is checked against its
capture digest. Production has a daily keep-all plan. Staging verified the repeat
checkpoint and overdue-plan dispatch using Backrest's last-run clock.

## Checkpoint and notification failure handling

A successful backup must read back all changed files in its snapshot and
match their sizes and digests before advancing the durable checkpoint.
Native profiles can declare required source directories so a missing root
fails even if its globs would otherwise match no sessions. The daily Goose
and BB exporters open private copies of database and journal files. The BB
daily export compares attachment bytes before skipping unchanged metadata.
The monitor observes failed capture and verification attempts while the prior
successful snapshot is still fresh. Explicit SMTP rejection leaves the
incident retryable. A probe timeout is reported as a failed freshness check.

The index publisher rebuilds an unchanged generation if its database is
missing. BB revision identity covers every verified thread file so changing
only a retained output or attachment can produce a separate search result.
Native replay can retain an independent source identity for each captured
revision. The archive CLI groups the identities under the enrolled source
filter and retrieves the verified payload for the selected revision.
Scheduled selectors can require repository verification receipts produced
only after checkpoint readback. Legacy backfill can be selected by pinned,
independently verified snapshot IDs. Archive search accepts workspace and date filters. Optional
readback eviction removes each unpacked restic snapshot after its inputs
are imported into the derived search workspace. The archive can still
retrieve a matching payload directly from restic.


## Cumulative folder index in staging

The verified file collection groups captured bytes by machine, provider, date
and source ID. The catalog separates current files from prior non-prefix
revisions. A search index is disposable. Dashboard folder search reads the
retained files directly, including tool output and earlier revisions.

The archive importer checks the pinned catalog and each selected digest.
It imports readable projections, prompts, titles and retained streams. It
also indexes text files for IDs with no projection. It records raw material
under the archive role. The native connectors separately supply parsed
messages from supported files. Search results can be mapped back from a
bounded native mirror to the exact original version on disk.

A complete staging import covered all 5,181 source IDs. Independent lexical
probes opened a historical-only Goose transcript, a removed BB passage and a
Claude Code prompt. Searches also opened real Pi, Claude Code and Codex
streams that the first reader combination missed. Canonical ID coverage
counts metadata records and partial histories. It does not establish the
availability of turns the source had already lost.

### Raw mirror admission and source fidelity

The standalone capture command on the staging release passed digest and size
readback for an actual 35,330,844-byte native conversation, its 5,708,664-byte
Zstandard encoding and an independently supplied BB attachment. A one-byte
mirror budget and an unsatisfiable free-space floor each paused capture before
admission. The source index can still succeed when capture pauses. Both the
database and journal probes on a private copy of an archived SQLite store
returned a busy/recovery diagnostic. The collector therefore uses its coordinated
file-set exporter for live databases and imports verified files for search.
Compressed bytes and attachments remain independently captured objects.

Gas City v1.5.0 resolves provider session IDs and working directories through
its transcript readers. Auggie and Grok ACP depend on configured capture paths.
ZCode reads OpenCode-format per-turn exports and supports a configurable export
directory. CASS inventories connector-discovered files before parsing and applies
its configured exclusions, active-writer checks and provider-specific capture
rules. Neither discovery mechanism supplies absent provider output. Enrolled
file selectors and consistent database exporters cover additional sources,
including BB attachments and independent worker records.
[Gas City transcript discovery](https://github.com/gastownhall/gascity/blob/v1.5.0/internal/worker/transcript/discovery.go) · [CASS capture hooks](../../src/indexer/mod.rs)

The staged CASS binary reported 35 connectors. The Gas City comparison used
its v1.5.0 session readers and the live production city configuration.

| Discovery surface | Providers or source types | Archive treatment |
| --- | --- | --- |
| Both tools have readers | Claude Code, Codex, Gemini, Cursor, Pi, GitHub Copilot, Kiro, Kimi, Antigravity, OpenCode, ZCode, Amp, Grok | Compare native files, retained copies and configured transcript roots. Gas City requires configured capture paths for Amp and Grok. Pi and Copilot have multiple CASS connector variants. |
| Additional Gas City readers | Auggie ACP and MiMo Code | Check configured ACP captures and MiMo’s OpenCode-format export directory. The production account had no matching default exports. |
| Additional CASS connectors | Clawdbot, Vibe, Cline, Aider, ChatGPT, Oh My Pi, Factory, OpenClaw, Continue, Prime Agent, Muse, OpenHands, Qwen, Devin, Grok Bot, Codebuff, Goose, Crush, Hermes, Shelley | Discover profile-specific sources and preserve native or database-backed observations. Goose has an independently verified database exporter. A connector in the binary does not establish local use. |
| Sources handled independently | BB transcripts, BB attachments, Spork, worker recorder, nested subagents, provider streams and copies | Collect under their own source scopes. Preserve original bytes and record provenance. Search text projections and open retained binary attachments from the file browser. |

The staged source profiles checked fourteen Gas City directories on each
enrolled account and compared the city's declared observation paths with
enrolled roots. The operator workstation yielded native Claude Code and Codex
files. The production worker account had no matching files at these defaults.
Its verified Goose database and city records have independent selectors.


### Transcript dates and publication limits

The candidate collection uses the UTC date of provider creation or the
timestamped transcript root. Partial records without start evidence remain
searchable under `unknown-start`. A later backfill can relocate the complete
retained session and its revisions. The permanent volume held two searchable generations and capture scratch
during verification on a 24 GiB worker. Each generation covered 5,181 IDs.
After detach, independent readback matched both catalog hashes and both
versions of the changed file. The volume is offline pending production use.

### Producer coverage in the December 9 candidate

The three-source production receipt covers workstation files, BB and the
production worker host. The fourth source, T3, has a verified historical Drive
backfill. Its staging collector refused the retired T3 binding on December 10. CASS admitted all 21 T3 and native
source IDs from the backfill. Content searches opened all seven full T3
message files and matched their bytes. The later cumulative folder catalog
contained 5,241 source IDs. A later verified catalog added 44 BB-linked native transcripts, reaching 5,285 source IDs. Full two-generation index verification used an
earlier 5,181-ID catalog. The production search timer still needs to advance
from a natural Drive receipt.

The verification report distinguishes retained streams, prompt-only histories,
missing turns and separately owned staging guests. The folder browser opens
the transcript tree and supports scoped search. Search results resolve to
retained files. Complete historical fleet coverage has no known denominator.

For one naturally changing BB thread, two consecutive daily Drive receipts supplied 116,544 and 124,351 bytes. Staged CASS search returned both generations and the opened files matched both source digests. Automatic full-volume publication is still unverified.
