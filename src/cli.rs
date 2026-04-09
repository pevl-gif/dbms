use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(name = "db-cli")]
pub struct Cli {
    #[arg(long, global = true, help = "Verbose mode (info logs)")]
    pub verbose: bool,

    #[arg(long, global = true, help = "Debug mode (debug logs)")]
    pub debug: bool,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    Version,
    Init {
        #[arg(long)]
        db: PathBuf,
    },
    Doctor {
        #[arg(long)]
        db: PathBuf,
    },
}
