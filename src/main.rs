mod cli;
mod error;
mod metadata;
mod storage;
mod catalog;
mod parser;
mod execution;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};
use metadata::{DbMetadata, DB_META_FILE};
use std::fs;
use std::path::PathBuf;
use tracing::{debug, info};

fn main() {
    if let Err(err) = run() {
        eprintln!("error: {err:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    init_logging(cli.verbose, cli.debug);

    debug!("starting db-cli");

    match cli.command {
        Commands::Version => {
            println!("db-cli {}", env!("CARGO_PKG_VERSION"));
        }
        Commands::Init { db } => {
            init_db(&db)?;
            println!("Initialized database at {}", db.display());
        }
        Commands::Doctor { db } => {
            let meta = open_db(&db)?;
            println!(
                "DB OK: engine={}, version={}",
                meta.engine,
                meta.format_version
            );
        }
    }

    Ok(())
}

fn init_logging(verbose: bool, debug: bool) {
    let default_level = if debug {
        "debug"
    } else if verbose {
        "info"
    } else {
        "warn"
    };

    let env_filter = std::env::var("RUST_LOG")
        .or_else(|_| std::env::var("LOG_LEVEL"))
        .unwrap_or_else(|_| default_level.to_string());

    tracing_subscriber::fmt()
        .with_env_filter(env_filter)
        .with_target(false)
        .without_time()
        .init();
}

fn init_db(path: &PathBuf) -> Result<()> {
    info!("init db at {}", path.display());

    if path.exists() {
        if !path.is_dir() {
            anyhow::bail!("not a directory");
        }
        if fs::read_dir(path)?.next().is_some() {
            anyhow::bail!("directory not empty");
        }
    } else {
        fs::create_dir_all(path)?;
    }

    fs::create_dir_all(path.join("data"))?;
    fs::create_dir_all(path.join("wal"))?;
    fs::create_dir_all(path.join("tmp"))?;

    let meta = DbMetadata::new();
    let meta_path = path.join(DB_META_FILE);
    let json = serde_json::to_string_pretty(&meta)?;
    fs::write(meta_path, json)?;

    Ok(())
}

fn open_db(path: &PathBuf) -> Result<DbMetadata> {
    let meta_path = path.join(DB_META_FILE);

    if !meta_path.exists() {
        anyhow::bail!("invalid db directory");
    }

    let raw = fs::read_to_string(meta_path)?;
    let meta: DbMetadata = serde_json::from_str(&raw)?;

    if meta.engine != "own-db" {
        anyhow::bail!("wrong engine");
    }

    Ok(meta)
}
