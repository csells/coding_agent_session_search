//! Capture and restore individual native files using the CASS raw mirror.
use std::path::PathBuf;

#[path = "cass_native_backup/bb.rs"]
mod bb;
#[path = "cass_native_backup/session_text.rs"]
mod session_text;

use anyhow::{Result, ensure};
use clap::{Parser, Subcommand};
use coding_agent_search::raw_mirror::{
    RawMirrorCaptureInput, capture_source_file, restore_source_file,
};

#[derive(Parser)]
#[command(about = "Capture and restore exact native session files")]
struct Args {
    /// CASS data directory holding the raw mirror.
    #[arg(long)]
    data_dir: PathBuf,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Add verified readable session members and earlier revisions to a CASS index.
    ImportSessionText {
        #[arg(long)]
        catalog_sha256: String,
        generation: PathBuf,
    },
    /// Index readable BB history from a verified archive without contacting BB.
    ImportBb {
        #[arg(long)]
        source_id: String,
        #[arg(long)]
        source_host: String,
        capture: PathBuf,
    },
    /// Capture a file from a stable source snapshot; print its manifest record.
    Capture {
        #[arg(long)]
        provider: String,
        /// Stable identifier for this machine and source store.
        #[arg(long)]
        source_id: String,
        /// Inventory identifier of the machine that wrote the original.
        #[arg(long)]
        source_host: String,
        /// Absolute path of one file in the source snapshot.
        path: PathBuf,
    },
    /// Recover and verify a capture at a new path in an existing private directory.
    Restore {
        manifest_id: String,
        #[arg(long)]
        output: PathBuf,
    },
}

fn main() -> Result<()> {
    let args = Args::parse();
    match args.command {
        Command::ImportSessionText {
            catalog_sha256,
            generation,
        } => {
            session_text::import(&args.data_dir, &generation, &catalog_sha256)?;
        }
        Command::ImportBb {
            source_id,
            source_host,
            capture,
        } => {
            ensure!(
                !source_id.trim().is_empty() && !source_host.trim().is_empty(),
                "source ID and host are required"
            );
            bb::import(&args.data_dir, &capture, &source_id, &source_host)?;
        }
        Command::Capture {
            provider,
            source_id,
            source_host,
            path,
        } => {
            ensure!(
                path.is_absolute(),
                "capture requires an absolute source path"
            );
            ensure!(
                [&provider, &source_id, &source_host]
                    .iter()
                    .all(|value| !value.trim().is_empty()),
                "provider, source ID, and source host are required"
            );
            let record = capture_source_file(RawMirrorCaptureInput {
                data_dir: &args.data_dir,
                provider: &provider,
                source_id: &source_id,
                origin_kind: "local",
                origin_host: Some(&source_host),
                source_path: &path,
                db_links: &[],
            })?;
            println!("{}", serde_json::to_string(&record)?);
        }
        Command::Restore {
            manifest_id,
            output,
        } => {
            restore_source_file(&args.data_dir, &manifest_id, &output)?;
        }
    }
    Ok(())
}
