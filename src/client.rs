//! Solana RPC wrapper: parallel account fetching for pool refreshes.

use std::sync::Arc;
use std::time::Duration;

use solana_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::commitment_config::CommitmentConfig;
use solana_sdk::pubkey::Pubkey;
use tokio::task::JoinSet;
use tracing::{error, warn};

use crate::error::{Result, RouterError};

const BASE_DELAYS_MS: [u64; 3] = [50, 200, 800];
const JITTER_FRACTION: f64 = 0.25;

fn is_transient(msg: &str) -> bool {
    let lower = msg.to_lowercase();
    lower.contains("429")
        || lower.contains("rate")
        || lower.contains("connection reset")
        || lower.contains("connection refused")
        || lower.contains("broken pipe")
        || lower.contains("timeout")
        || lower.contains("timed out")
        || lower.contains("502")
        || lower.contains("503")
        || lower.contains("dns")
}

fn jittered_delay(base_ms: u64) -> Duration {
    let jitter_range = (base_ms as f64) * JITTER_FRACTION;
    let raw = (base_ms as f64) + jitter_range * (2.0 * rand_fraction() - 1.0);
    Duration::from_millis(raw.max(1.0) as u64)
}

/// Cheap pseudo-random [0, 1) without pulling in `rand`.
fn rand_fraction() -> f64 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut h = DefaultHasher::new();
    std::time::Instant::now().hash(&mut h);
    std::thread::current().id().hash(&mut h);
    (h.finish() % 10_000) as f64 / 10_000.0
}

pub struct SolanaClient {
    inner: Arc<RpcClient>,
}

impl SolanaClient {
    pub fn new(rpc_url: impl Into<String>) -> Self {
        let inner = RpcClient::new_with_commitment(rpc_url.into(), CommitmentConfig::confirmed());
        Self { inner: Arc::new(inner) }
    }

    pub fn with_timeout(rpc_url: impl Into<String>, timeout: Duration) -> Self {
        let inner = RpcClient::new_with_timeout_and_commitment(
            rpc_url.into(),
            timeout,
            CommitmentConfig::confirmed(),
        );
        Self { inner: Arc::new(inner) }
    }

    pub async fn fetch_account(&self, pubkey: Pubkey) -> Result<Vec<u8>> {
        self.with_backoff(|| self.inner.get_account_data(&pubkey)).await
    }

    /// Retry helper with exponential backoff and jitter for transient RPC
    /// errors (HTTP 429, connection resets, timeouts, DNS failures, 502/503).
    /// Non-transient errors propagate immediately.
    async fn with_backoff<F, Fut>(&self, mut f: F) -> Result<Vec<u8>>
    where
        F: FnMut() -> Fut,
        Fut: std::future::Future<
            Output = std::result::Result<Vec<u8>, solana_client::client_error::ClientError>,
        >,
    {
        let mut last: Option<RouterError> = None;
        for (attempt, base_ms) in BASE_DELAYS_MS.iter().enumerate() {
            match f().await {
                Ok(v) => return Ok(v),
                Err(e) => {
                    let msg = e.to_string();
                    let transient = is_transient(&msg);
                    last = Some(RouterError::Rpc(msg.clone()));

                    if !transient {
                        error!(error = %msg, "non-transient RPC error, not retrying");
                        break;
                    }
                    if attempt == BASE_DELAYS_MS.len() - 1 {
                        error!(
                            error = %msg,
                            attempts = BASE_DELAYS_MS.len(),
                            "RPC retries exhausted"
                        );
                        break;
                    }
                    let delay = jittered_delay(*base_ms);
                    warn!(
                        error = %msg,
                        attempt = attempt + 1,
                        delay_ms = delay.as_millis() as u64,
                        "transient RPC error, retrying"
                    );
                    tokio::time::sleep(delay).await;
                }
            }
        }
        Err(last.unwrap_or(RouterError::Rpc("unknown".into())))
    }

    /// Fetch many accounts in parallel with per-request retry semantics.
    /// Each account is fetched individually (not via `getMultipleAccounts`)
    /// so that transient failures on one key don't block the rest and each
    /// request gets its own backoff/retry cycle.
    pub async fn fetch_many(&self, keys: &[Pubkey]) -> Vec<(Pubkey, Result<Vec<u8>>)> {
        let mut set: JoinSet<(Pubkey, Result<Vec<u8>>)> = JoinSet::new();
        for k in keys {
            let client_inner = self.inner.clone();
            let key = *k;
            set.spawn(async move {
                let mut last: Option<RouterError> = None;
                for (attempt, base_ms) in BASE_DELAYS_MS.iter().enumerate() {
                    match client_inner.get_account_data(&key).await {
                        Ok(v) => return (key, Ok(v)),
                        Err(e) => {
                            let msg = e.to_string();
                            let transient = is_transient(&msg);
                            last = Some(RouterError::Rpc(msg.clone()));

                            if !transient {
                                error!(
                                    pubkey = %key,
                                    error = %msg,
                                    "non-transient RPC error in fetch_many, not retrying"
                                );
                                break;
                            }
                            if attempt == BASE_DELAYS_MS.len() - 1 {
                                error!(
                                    pubkey = %key,
                                    error = %msg,
                                    attempts = BASE_DELAYS_MS.len(),
                                    "RPC retries exhausted in fetch_many"
                                );
                                break;
                            }
                            let delay = jittered_delay(*base_ms);
                            warn!(
                                pubkey = %key,
                                error = %msg,
                                attempt = attempt + 1,
                                delay_ms = delay.as_millis() as u64,
                                "transient RPC error in fetch_many, retrying"
                            );
                            tokio::time::sleep(delay).await;
                        }
                    }
                }
                (key, Err(last.unwrap_or(RouterError::Rpc("unknown".into()))))
            });
        }
        let mut out = Vec::with_capacity(keys.len());
        while let Some(r) = set.join_next().await {
            match r {
                Ok(pair) => out.push(pair),
                Err(e) => {
                    error!(error = %e, "task panic in fetch_many");
                    out.push((Pubkey::default(), Err(RouterError::Rpc(format!("task panic: {e}")))));
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transient_detection() {
        assert!(is_transient("HTTP 429 Too Many Requests"));
        assert!(is_transient("rate limit exceeded"));
        assert!(is_transient("connection reset by peer"));
        assert!(is_transient("connection refused"));
        assert!(is_transient("broken pipe"));
        assert!(is_transient("request timeout"));
        assert!(is_transient("operation timed out"));
        assert!(is_transient("502 Bad Gateway"));
        assert!(is_transient("503 Service Unavailable"));
        assert!(is_transient("DNS resolution failed"));

        assert!(!is_transient("account not found"));
        assert!(!is_transient("invalid params"));
        assert!(!is_transient("method not found"));
    }

    #[test]
    fn jittered_delay_within_bounds() {
        for base_ms in &BASE_DELAYS_MS {
            for _ in 0..50 {
                let d = jittered_delay(*base_ms);
                let lo = (*base_ms as f64 * (1.0 - JITTER_FRACTION)).max(1.0) as u64;
                let hi = (*base_ms as f64 * (1.0 + JITTER_FRACTION)) as u64 + 1;
                assert!(
                    d.as_millis() as u64 >= lo && d.as_millis() as u64 <= hi,
                    "delay {}ms out of [{}, {}] range for base {}ms",
                    d.as_millis(),
                    lo,
                    hi,
                    base_ms,
                );
            }
        }
    }
}
