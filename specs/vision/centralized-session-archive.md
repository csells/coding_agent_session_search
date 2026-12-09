# A permanent, searchable archive of agent sessions

People should be able to find and read a conversation years after the machine or agent that produced it has discarded its local copy. CASS should make conversations from multiple agents and machines searchable together, with enough provenance to retrieve the original captured material. The archive is the durable record for external search and reading. Every source integration is read-only. All archive access happens outside BB and the coding agents, even when a conversation’s original app and machine are still available.

## Coverage

The initial archive covers the workstation's native agents, history available from its BB server, and native sessions and local transcript stores on the machine running Gas City. A session belongs to the machine and store that actually wrote it. Gas City may dispatch work elsewhere, so inventory those locations and report any outside the enrolled capture scope. Support the union of the local CASS connectors and Gas City's transcript readers. Use each enrolled machine's configured roots, including overrides and multiple profiles. Pi is a first-class source, including its native roots, Gas City layouts, and BB's Pi bridge. Apply the same process when adding machines or agents.

Backfill as far as each source permits, including archived sessions, historical copies and provider sidecars. BB conversations remain readable and include available edits, approvals, tool calls, tool results and attachments. Preserve BB event responses and asset bytes as captured.

## Preservation and search

Retain every captured conversation indefinitely, even when a source prunes or deletes it. Preserve historical captured bytes when a source rewrites a conversation. Daily capture includes new and changed conversations and catches up after missed runs. Coverage reports show absent, inaccessible, partial and unsupported sources explicitly. Files that disappeared before capture and have no surviving copy remain a gap.

The archive is a directory tree of session files, organized by machine and agent. File-based sources keep their exact bytes and original relative paths at a consistent capture boundary. Database-backed sources are read consistently and exported as standalone conversation files, with available attachments and tool outputs alongside them. The archive remains readable with ordinary file tools. The search index is a separate, rebuildable convenience. Archive verification reads the stored files into private scratch space and compares them to capture-time digests. Search uses a derived index over retained material. An authorized local CLI supports phrase search and filters by agent, machine, project and date, then opens the matching conversation and its associated assets. The index can be rebuilt with all live source stores unavailable.

The home-lab deployment uses Backrest for scheduling and restic for encrypted storage in Google Drive. Search runs on an authorized client with a local index. An authorized client can load the saved index and fetch the transcript, output, or attachment selected by a search result into the archive workspace. CASS remains useful with other storage and scheduling arrangements.

[Implementation plan](../plans/centralized-session-archive.md)


## Durable session identity and daily capture

A user can open one session by machine, agent, date and ID in a tree of
ordinary files and read every turn that was captured, even after the source
disappears. Daily collection appends new observations across missed runs. If a
source rewrites or truncates a transcript, retain its earlier exact bytes in
the same session folder. The dashboard inherits home-lab SSO and decryption
happens on the controller. Browsing does not require the user to know a backup
date or enter a repository password. Search indexes can be rebuilt from the
retained archive. Coverage reports distinguish observed loss from unknowable
activity between daily runs.

Search keeps source identity even for a partial record with no supported
conversation parser. Surviving prompts, provider streams and earlier revisions
remain searchable under their recorded machine and agent. A result opens the
retained bytes. Metadata-only evidence is identified as such. The archive
continues collecting when its disposable search index needs rebuilding.
