//! Admit a verified, readable BB history capture into CASS's canonical archive.
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{BufReader, Read};
use std::path::{Component, Path, PathBuf};

use anyhow::{Context, Result, ensure};
use coding_agent_search::model::types::{Agent, AgentKind, Conversation, Message, MessageRole};
use coding_agent_search::storage::sqlite::FrankenStorage;
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

#[derive(Deserialize)]
struct Manifest {
    schema: u32,
    threads: usize,
    files: Vec<ManifestFile>,
}

#[derive(Deserialize)]
struct ManifestFile {
    path: PathBuf,
    bytes: u64,
    sha256: String,
}

fn digest_file(path: &Path, expected_size: u64) -> Result<String> {
    let mut file = File::open(path)?;
    ensure!(
        file.metadata()?.len() == expected_size,
        "BB capture size mismatch"
    );
    let mut digest = Sha256::new();
    let mut buffer = [0; 64 * 1024];
    loop {
        let count = file.read(&mut buffer)?;
        if count == 0 {
            break;
        }
        digest.update(&buffer[..count]);
    }
    Ok(hex::encode(digest.finalize()))
}

fn verify(root: &Path) -> Result<BTreeMap<PathBuf, String>> {
    let marker = root.join("manifest.json");
    ensure!(
        marker.symlink_metadata()?.is_file(),
        "BB manifest is not a regular file"
    );
    let manifest: Manifest = serde_json::from_reader(BufReader::new(File::open(marker)?))?;
    ensure!(manifest.schema == 1, "unsupported BB manifest format");
    let mut files = BTreeMap::new();
    for entry in manifest.files {
        ensure!(
            entry
                .path
                .components()
                .all(|part| matches!(part, Component::Normal(_)))
                && !entry.path.as_os_str().is_empty(),
            "invalid BB capture manifest path"
        );
        let path = root.join(&entry.path);
        ensure!(
            path.canonicalize()? == path && path.symlink_metadata()?.is_file(),
            "BB capture path is not a regular file under the archive"
        );
        ensure!(
            digest_file(&path, entry.bytes)? == entry.sha256,
            "BB capture checksum mismatch"
        );
        ensure!(
            files.insert(entry.path, entry.sha256).is_none(),
            "duplicate BB capture path"
        );
    }
    ensure!(
        files
            .keys()
            .filter(|path| path.ends_with("thread.json"))
            .count()
            == manifest.threads,
        "BB thread count does not match the capture manifest"
    );
    Ok(files)
}

fn message(event: &Value) -> Option<Message> {
    let data = &event["data"];
    let kind = event["type"].as_str()?;
    let (role, content) = match kind {
        "client/turn/requested" => {
            let text = data["input"]
                .as_array()?
                .iter()
                .filter_map(|item| item["text"].as_str())
                .collect::<Vec<_>>()
                .join("\n");
            (MessageRole::User, text)
        }
        "item/completed" => {
            let item = &data["item"];
            let (role, text) = if item["type"] == "agentMessage" {
                (MessageRole::Agent, item["text"].as_str()?.to_owned())
            } else {
                (MessageRole::Tool, item.to_string())
            };
            (role, text)
        }
        "system/interaction/lifecycle" => (MessageRole::System, data.to_string()),
        _ => return None,
    };
    if content.trim().is_empty() {
        return None;
    }
    Some(Message {
        id: None,
        idx: event["seq"].as_i64()?,
        role,
        author: None,
        created_at: event["createdAt"].as_i64(),
        content,
        extra_json: json!({"bb_event_type": kind, "bb_event_id": event["id"]}),
        snippets: Vec::new(),
    })
}

pub(super) fn import(
    data_dir: &Path,
    capture: &Path,
    source_id: &str,
    source_host: &str,
) -> Result<()> {
    let root = capture.canonicalize()?;
    let files = verify(&root)?;
    let mut count = 0;
    let mut directories = fs::DirBuilder::new();
    directories.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        directories.mode(0o700);
    }
    directories.create(data_dir)?;
    let storage = FrankenStorage::open(&data_dir.join("agent_search.db"))?;
    let agent_id = storage.ensure_agent(&Agent {
        id: None,
        slug: "bb".into(),
        name: "BB".into(),
        version: None,
        kind: AgentKind::Cli,
    })?;
    for metadata_path in files.keys().filter(|path| path.ends_with("thread.json")) {
        let dir = metadata_path
            .parent()
            .context("BB thread missing parent directory")?;
        let event_path = dir.join("events.json");
        let transcript_path = dir.join("transcript.md");
        ensure!(
            files.contains_key(&event_path),
            "BB capture missing verified events"
        );
        let mut digest = Sha256::new();
        for (path, checksum) in files.range(dir.to_path_buf()..) {
            if !path.starts_with(dir) {
                break;
            }
            let relative = path.strip_prefix(dir)?.as_os_str().as_encoded_bytes();
            digest.update((relative.len() as u64).to_be_bytes());
            digest.update(relative);
            digest.update(checksum.as_bytes());
        }
        let revision = hex::encode(digest.finalize());
        ensure!(
            files.contains_key(&transcript_path),
            "BB capture missing verified transcript"
        );
        let metadata: Value =
            serde_json::from_reader(BufReader::new(File::open(root.join(metadata_path))?))?;
        let thread = &metadata["thread"];
        let id = thread["id"]
            .as_str()
            .context("BB metadata missing thread ID")?;
        let title = thread["title"].as_str().map(str::to_owned);
        let events: Vec<Value> =
            serde_json::from_reader(BufReader::new(File::open(root.join(event_path))?))?;
        ensure!(
            events.iter().all(|event| event["threadId"] == id),
            "BB event thread mismatch"
        );
        let mut messages: Vec<Message> = events
            .iter()
            .filter_map(message)
            .enumerate()
            .map(|(idx, mut msg)| {
                msg.idx = idx as i64;
                msg
            })
            .collect();
        let outputs_dir = dir.join("outputs");
        for (output, _) in files
            .range(outputs_dir.clone()..)
            .take_while(|(path, _)| path.starts_with(&outputs_dir))
        {
            messages.push(Message {
                id: None,
                idx: messages.len() as i64,
                role: MessageRole::Tool,
                author: None,
                created_at: None,
                content: String::from_utf8_lossy(&fs::read(root.join(output))?).into_owned(),
                extra_json: json!({"bb_retained_output": output}),
                snippets: Vec::new(),
            });
        }
        let workspace = metadata["environment"]["path"].as_str().map(PathBuf::from);
        let workspace_id = workspace
            .as_deref()
            .map(|path| storage.ensure_workspace(path, None))
            .transpose()?;
        storage.insert_conversation_tree(
            agent_id,
            workspace_id,
            &Conversation {
                id: None,
                agent_slug: "bb".into(),
                external_id: Some(format!("{id}:{revision}")),
                title,
                workspace,
                source_path: root.join(transcript_path),
                started_at: thread["createdAt"].as_i64(),
                ended_at: thread["updatedAt"].as_i64(),
                approx_tokens: None,
                metadata_json: json!({
                    "bb_thread_id": id,
                    "bb_project_id": thread["projectId"],
                    "bb_provider_id": thread["providerId"],
                    "bb_event_sha256": revision,
                }),
                messages,
                source_id: source_id.into(),
                origin_host: Some(source_host.into()),
            },
        )?;
        count += 1;
    }
    println!("Imported {count} verified BB thread captures. Run cass index to refresh search.");
    Ok(())
}
