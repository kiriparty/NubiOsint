use clap::{Parser, Subcommand};

/// NubiOSINT — passive OSINT correlation engine.
#[derive(Parser)]
#[command(name = "nubiosint", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Initialize a new investigation workspace.
    Init,
    /// Scan a target (e.g. a domain) with the configured collectors.
    Scan {
        target: String,
        #[arg(long)]
        collector: Option<String>,
    },
    /// List entities discovered in the current investigation.
    Entities,
    /// Render/export the investigation graph.
    Graph,
    /// List observations backing the current investigation.
    Evidence,
    /// Export the investigation (JSON / GraphML).
    Export { path: String },
    /// Generate a standalone HTML report.
    Report { path: String },
}

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt::init();
    let cli = Cli::parse();

    match cli.command {
        Command::Init => println!("nubiosint init — not yet implemented"),
        Command::Scan { target, collector } => {
            println!("nubiosint scan {target} (collector={collector:?}) — not yet implemented")
        }
        Command::Entities => println!("nubiosint entities — not yet implemented"),
        Command::Graph => println!("nubiosint graph — not yet implemented"),
        Command::Evidence => println!("nubiosint evidence — not yet implemented"),
        Command::Export { path } => println!("nubiosint export {path} — not yet implemented"),
        Command::Report { path } => println!("nubiosint report {path} — not yet implemented"),
    }

    Ok(())
}
