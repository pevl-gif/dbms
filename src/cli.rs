use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(name = "db-cli")]
pub struct Cli {
    #[arg(long, global = true)]
    pub verbose: bool,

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
