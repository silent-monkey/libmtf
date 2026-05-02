mod dump;
mod mtf;

use std::fs;
use std::io;
use std::path::PathBuf;

use anyhow::Context as _;
use clap::{Parser, Subcommand};
use mtf::BlockSig;

#[derive(Parser)]
#[command(name = "mtf-tool")]
#[command(about = "MTF waveform file tool")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Dump the contents of an MTF file
    Dump {
        /// Path to the MTF file
        file: PathBuf,

        /// Write output to a file instead of stdout
        #[arg(short = 'o', long = "output")]
        output: Option<PathBuf>,
    },
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Dump { file, output } => cmd_dump(&file, output.as_ref()),
    }
}

fn cmd_dump(path: &PathBuf, output: Option<&PathBuf>) -> anyhow::Result<()> {
    let data = fs::read(path).with_context(|| format!("failed to read {}", path.display()))?;

    match output {
        Some(out_path) => {
            let file = fs::File::create(out_path)
                .with_context(|| format!("failed to create {}", out_path.display()))?;
            let mut writer = io::BufWriter::new(file);
            dump::dump_to(&mut writer, &data)
        }
        None => dump::dump_to(&mut std::io::stdout(), &data),
    }
}
