use anyhow::{anyhow, Result};
use clap::{Parser, Subcommand, ValueEnum};
use serde::Serialize;
use solana_sdk::pubkey::Pubkey;
use std::str::FromStr;
use url::Url;

#[derive(Parser)]
#[command(name = "lighthouse")]
#[command(about = "Off-chain DEX route discovery on Solana", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// Solana RPC URL.
    #[arg(long, env = "SOLANA_RPC_URL", default_value = "https://api.mainnet-beta.solana.com")]
    rpc: String,

    /// Output format.
    #[arg(long, value_enum, default_value_t = OutputFormat::Text)]
    format: OutputFormat,
}

#[derive(Copy, Clone, ValueEnum)]
enum OutputFormat {
    Text,
    Json,
}

#[derive(Subcommand)]
enum Commands {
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
    Arb {
        #[arg(long)]
        start: String,
        #[arg(long, default_value_t = 1_000_000)]
        probe: u64,
        #[arg(long, default_value_t = 4)]
        max_len: usize,
    },
}

#[derive(Serialize)]
struct QuoteOut<'a> {
    from: &'a str,
    to: &'a str,
    amount_in: u64,
    max_hops: usize,
    rpc: &'a str,
}

#[derive(Serialize)]
struct ArbOut<'a> {
    start: &'a str,
    probe: u64,
    max_len: usize,
    rpc: &'a str,
}

fn redact_rpc_url(raw: &str) -> String {
    match Url::parse(raw) {
        Ok(u) => {
            let host = u.host_str().unwrap_or("<unknown>");
            let scheme = u.scheme();
            format!("{scheme}://{host}")
        }
        Err(_) => "<invalid-url>".to_string(),
    }
}

fn parse_pubkey(s: &str) -> Result<Pubkey> {
    Pubkey::from_str(s).map_err(|e| anyhow!("invalid pubkey {}: {}", s, e))
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Quote { from, to, amount, max_hops } => {
            let _from = parse_pubkey(&from)?;
            let _to = parse_pubkey(&to)?;
            let safe_rpc = redact_rpc_url(&cli.rpc);
            let payload = QuoteOut {
                from: &from, to: &to, amount_in: amount,
                max_hops, rpc: &safe_rpc,
            };
            match cli.format {
                OutputFormat::Json => println!("{}", serde_json::to_string(&payload)?),
                OutputFormat::Text => println!(
                    "(stub) quote {} -> {} amount {} hops {} via {}",
                    payload.from, payload.to, payload.amount_in, payload.max_hops, payload.rpc
                ),
            }
        }
        Commands::Arb { start, probe, max_len } => {
            let _start = parse_pubkey(&start)?;
            let safe_rpc = redact_rpc_url(&cli.rpc);
            let payload = ArbOut { start: &start, probe, max_len, rpc: &safe_rpc };
            match cli.format {
                OutputFormat::Json => println!("{}", serde_json::to_string(&payload)?),
                OutputFormat::Text => println!(
                    "(stub) arb start={} probe={} max_len={} via {}",
                    payload.start, payload.probe, payload.max_len, payload.rpc
                ),
            }
        }
    }
    Ok(())
}
