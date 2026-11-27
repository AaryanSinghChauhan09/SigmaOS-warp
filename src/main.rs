use clap::{Parser, Subcommand};
use sigmaos_warp::{WarpProfile, WarpProfileManager};
use std::process;

#[derive(Parser)]
#[command(name = "sigmaos-warp", about = "Warp terminal profile config manager")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Print default Warp profile JSON
    DefaultProfile,
}

fn main() {
    let cli = Cli::parse();
    match cli.command {
        Commands::DefaultProfile => {
            let mut mgr = WarpProfileManager::new();
            let profile = WarpProfile::new("sigma-default").unwrap_or_else(|e| {
                eprintln!("Error: {}", e);
                process::exit(1);
            });
            let _ = mgr.add_profile(profile);
            println!(
                "{}",
                serde_json::to_string_pretty(mgr.get_profile("sigma-default").unwrap()).unwrap()
            );
        }
    }
}
