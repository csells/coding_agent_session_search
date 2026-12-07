# Agent conversation archive

## Capture and retention

The archive keeps conversation history for external search and reading. Source
integrations read BB and native agent stores. The verified baseline is stored
as encrypted restic snapshots on Google Drive. The candidate's Backrest hooks
prepare captures and advance the collection checkpoint after checking the
snapshot receipt and manifests. Daily scheduling was exercised on sample
profiles. Two combined captures passed in disposable staging. The production daily workflow remains open.

The home-lab feature worktree implements BB history projection, native file and
SQLite capture, and scheduling hooks in its `backup/exporters/` directory. CASS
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
plus scratch space and growth. Production scheduling and monitor activation
remain open.

## External search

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

The initial profiles cover the observed Mac and production Gas City stores.
Counts below describe the verified staged index. The capture manifests describe
the broader file inventory, including native sidecars and support files.

| Source | Observed coverage |
| --- | --- |
| BB | Current server history and three historical copies. Events, readable transcripts, retained outputs and attachments. |
| Mac Codex | Current and archived rollout trees, history and index files, and SQLite support files. CASS indexed 2,381 conversations. A separate staged check indexed a compressed copy of a real rollout. |
| Mac Claude Code | Project session trees and history files. CASS indexed 229 conversations. |
| Mac Pi | The BB Pi bridge contained four sessions. The default standalone session tree was absent. |
| Mac VS Code | Four SQLite stores contained one chat index entry. The matching native empty-window session file had zero requests and was preserved byte for byte on Drive. No searchable conversation was present in that file. |
| Production Gas City | Goose yielded 220 searchable conversations from the verified file exports. City events and usage are captured as native files. The worker recorder had zero calls or events at the original check, and the current scan found no separate Pi session tree or transcript file under the checked city and supervisor metadata paths. |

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
folders and reuse the prior digest inventory on unchanged input. Production
scheduling of that policy remains open. The archive retains the
projection and journal with the native rollout files. A dedicated encrypted
restic repository on Google Drive holds the verified Mac, BB and Gas City
baselines and a separate CASS index. A readback verified the captures against
their manifests. The full-text index is queried in a private CASS workspace and
each transcript or attachment opened from the archive is checked against its
capture digest. The production daily schedule remains pending. Staging verified the repeat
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
