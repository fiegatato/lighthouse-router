use anyhow::{anyhow, Result};
use clap::{Parser, Subcommand};
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;

#[derive(Parser)]
#[command(name = "lighthouse")]
#[command(about = "Off-chain DEX route discovery on Solana", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// Solana RPC URL.
    #[arg(long, env = "SOLANA_RPC_URL", default_value = "https://api.mainnet-beta.solana.com")]
    rpc: String,
}

#[derive(Subcommand)]
enum Commands {
    /// Quote the best route between two mints for a given input amount.
    Quote {
        #[arg(long)]
        from: String,
        #[arg(long)]
        to: String,
        #[arg(long)]
        amount: u64,
        #[arg(long, default_value_t = 3)]
        max_hops: usize,
    },
    /// Search for arbitrage cycles starting from a given mint.
    Arb {
        #[arg(long)]
        start: String,
        #[arg(long, default_value_t = 1_000_000)]
        probe: u64,
        #[arg(long, default_value_t = 4)]
        max_len: usize,
    },
}

fn parse_pubkey(s: &str) -> Result<Pubkey> {
    Pubkey::from_str(s).map_err(|e| anyhow!("invalid pubkey {}: {}", s, e))
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Quote {
            from,
            to,
            amount,
            max_hops,
        } => {
            let _from = parse_pubkey(&from)?;
            let _to = parse_pubkey(&to)?;
            // TODO: load pools, run router, print route
            println!(
                "(stub) quote {} -> {} amount {} hops {} via {}",
                from, to, amount, max_hops, cli.rpc
            );
        }
        Commands::Arb {
            start,
            probe,
            max_len,
        } => {
            let _start = parse_pubkey(&start)?;
            // TODO: load pools, run find_negative_cycle
            println!(
                "(stub) arb start={} probe={} max_len={} via {}",
                start, probe, max_len, cli.rpc
            );
        }
    }
    Ok(())
}
