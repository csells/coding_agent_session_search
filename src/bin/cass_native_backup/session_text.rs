//! Index readable projections and surviving prompts from a verified ordinary-file archive.
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{Read, Seek};
use std::path::{Component, Path};

use anyhow::{Context, Result, ensure};
use coding_agent_search::model::types::{Agent, AgentKind, Conversation, Message, MessageRole};
use coding_agent_search::storage::sqlite::FrankenStorage;
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};

#[derive(Deserialize)]
struct Session {
    date: String,
    single: Option<String>,
    members: BTreeMap<String, String>,
    revisions: BTreeMap<String, Vec<String>>,
}

fn safe(path: &str) -> Result<&Path> {
    let p = Path::new(path);
    ensure!(
        !p.as_os_str().is_empty() && p.components().all(|x| matches!(x, Component::Normal(_))),
        "invalid archive path"
    );
    Ok(p)
}

fn projection(agent: &str, member: &str) -> bool {
    matches!(
        member,
        "transcript.md" | "prompt-history.jsonl" | "session-index.jsonl"
    ) || matches!(
        (agent, member),
        ("spork" | "vscode-chat", "session.json") | ("gas-city", "structured.json")
    )
}

/// Read a bounded document part, including any UTF-8 character crossing the boundary.
fn text_part(file: &mut File, remaining: u64) -> Result<String> {
    let mut bytes = vec![0; remaining.min(16 * 1024 * 1024) as usize];
    file.read_exact(&mut bytes)?;
    if let Err(err) = std::str::from_utf8(&bytes) {
        ensure!(
            err.error_len().is_none(),
            "readable projection contains non-UTF-8 bytes"
        );
        for _ in 0..3 {
            let mut next = [0];
            file.read_exact(&mut next)?;
            bytes.push(next[0]);
            if std::str::from_utf8(&bytes).is_ok() {
                break;
            }
        }
    }
    Ok(String::from_utf8(bytes)?)
}

pub(super) fn import(data_dir: &Path, generation: &Path, catalog_sha256: &str) -> Result<()> {
    let root = generation.canonicalize()?.join("agent-sessions");
    let catalog = fs::read(
        root.parent()
            .context("missing generation")?
            .join("session-catalog.json"),
    )?;
    ensure!(
        hex::encode(Sha256::digest(&catalog)) == catalog_sha256,
        "session catalog digest mismatch"
    );
    let sessions: BTreeMap<String, Session> = serde_json::from_slice(&catalog)?;
    fs::create_dir_all(data_dir)?;
    let storage = FrankenStorage::open(&data_dir.join("agent_search.db"))?;
    let mut agents = BTreeMap::new();
    let mut files = 0;
    let mut identities = 0;
    for (key, session) in sessions {
        let fields: Vec<_> = key.split('/').collect();
        let [machine, agent, id] = fields.as_slice() else {
            anyhow::bail!("invalid session key")
        };
        let folder = root
            .join(safe(machine)?)
            .join(safe(agent)?)
            .join(safe(&session.date)?);
        let directory = folder.join(safe(id)?);
        let has_projection = session.members.keys().any(|name| projection(agent, name));
        let mut has_text = false;
        for (member, current_hash) in session.members.iter().filter(|(member, _)| {
            projection(agent, member)
                || member.starts_with("streams/") && member.ends_with(".jsonl")
                || !has_projection
                    && matches!(
                        Path::new(member).extension().and_then(|ext| ext.to_str()),
                        Some("json" | "jsonl" | "md" | "txt")
                    )
        }) {
            let name = safe(member)?;
            let current = if let Some(single) = &session.single {
                folder.join(safe(single)?)
            } else {
                directory.join("current").join(name)
            };
            let mut versions = vec![(current, current_hash)];
            if let Some(history) = session.revisions.get(member) {
                for hash in history {
                    versions.push((
                        directory.join("versions").join(safe(hash)?).join(name),
                        hash,
                    ));
                }
            }
            for (path, hash) in versions {
                ensure!(
                    path.canonicalize()? == path && path.is_file(),
                    "invalid archived session file"
                );
                let mut file = File::open(&path)?;
                let mut digest = Sha256::new();
                let mut buffer = [0; 64 * 1024];
                loop {
                    let n = file.read(&mut buffer)?;
                    if n == 0 {
                        break;
                    }
                    digest.update(&buffer[..n]);
                }
                ensure!(
                    hex::encode(digest.finalize()) == *hash,
                    "archive member digest mismatch"
                );
                file.rewind()?;
                let agent_id = if let Some(value) = agents.get(*agent) {
                    *value
                } else {
                    let value = storage.ensure_agent(&Agent {
                        id: None,
                        slug: (*agent).to_owned(),
                        name: (*agent).to_owned(),
                        version: None,
                        kind: AgentKind::Cli,
                    })?;
                    agents.insert((*agent).to_owned(), value);
                    value
                };
                let size = file.metadata()?.len();
                let mut offset = 0;
                loop {
                    let content = text_part(&mut file, size - offset)?;
                    let count = content.len() as u64;
                    let message = Message {
                        id: None,
                        idx: 0,
                        role: MessageRole::Other("archive".into()),
                        author: None,
                        created_at: None,
                        content,
                        extra_json: json!({"member": member}),
                        snippets: Vec::new(),
                    };
                    let mut external_id = format!("{machine}/{agent}/{id}/{member}/{hash}");
                    if offset > 0 {
                        external_id.push_str(&format!("/{offset}"));
                    }
                    let conversation = Conversation {
                        id: None,
                        agent_slug: (*agent).into(),
                        external_id: Some(external_id),
                        title: Some(format!("{id} · {member}")),
                        workspace: None,
                        source_path: path.clone(),
                        started_at: None,
                        ended_at: None,
                        approx_tokens: None,
                        metadata_json: json!({
                            "archive_session": key, "member": member, "sha256": hash, "offset": offset
                        }),
                        messages: vec![message],
                        source_id: (*machine).to_owned(),
                        origin_host: Some((*machine).to_owned()),
                    };
                    storage.insert_conversation_tree(agent_id, None, &conversation)?;
                    offset += count;
                    if offset >= size {
                        break;
                    }
                }
                files += 1;
                has_text = true;
            }
        }
        if has_text {
            identities += 1;
        }
    }
    println!(
        "{}",
        json!({"session_ids": identities, "readable_files": files})
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::text_part;
    use std::io::{Seek, Write};

    #[test]
    fn keeps_a_utf8_character_split_at_the_document_boundary() {
        let mut file = tempfile::tempfile().unwrap();
        let ascii = vec![b'a'; 16 * 1024 * 1024 - 1];
        file.write_all(&ascii).unwrap();
        file.write_all("🦀tail".as_bytes()).unwrap();
        let size = file.stream_position().unwrap();
        file.rewind().unwrap();
        let first = text_part(&mut file, size).unwrap();
        assert_eq!(first.len(), ascii.len() + "🦀".len());
        assert!(first.ends_with('🦀'));
        assert_eq!(
            text_part(&mut file, size - first.len() as u64).unwrap(),
            "tail"
        );
        assert_eq!(text_part(&mut file, 0).unwrap(), "");
    }
}
