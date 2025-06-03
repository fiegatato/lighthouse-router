//! Solana RPC wrapper: parallel account fetching for pool refreshes.

use std::sync::Arc;
use std::time::Duration;

use solana_client::nonblocking::rpc_client::RpcClient;
use solana_sdk::commitment_config::CommitmentConfig;
use solana_sdk::pubkey::Pubkey;
use tokio::task::JoinSet;

use crate::error::{Result, RouterError};

pub struct SolanaClient {
    inner: Arc<RpcClient>,
}

impl SolanaClient {
    pub fn new(rpc_url: impl Into<String>) -> Self {
        let inner = RpcClient::new_with_commitment(rpc_url.into(), CommitmentConfig::confirmed());
        Self { inner: Arc::new(inner) }
    }

    pub async fn fetch_account(&self, pubkey: Pubkey) -> Result<Vec<u8>> {
        self.inner
            .get_account_data(&pubkey)
            .await
            .map_err(|e| RouterError::Rpc(e.to_string()))
    }

    /// Fetch many accounts in parallel. We deliberately fan out as
    /// individual requests rather than using `getMultipleAccounts` so that
    /// we benefit from per-request retry semantics and don't trip the
    /// 100-account batch ceiling.
    pub async fn fetch_many(&self, keys: &[Pubkey]) -> Vec<(Pubkey, Result<Vec<u8>>)> {
        let mut set: JoinSet<(Pubkey, Result<Vec<u8>>)> = JoinSet::new();
        for k in keys {
            let inner = self.inner.clone();
            let key = *k;
            set.spawn(async move {
                let res = inner
                    .get_account_data(&key)
                    .await
                    .map_err(|e| RouterError::Rpc(e.to_string()));
                (key, res)
            });
        }
        let mut out = Vec::with_capacity(keys.len());
        while let Some(r) = set.join_next().await {
            match r {
                Ok(pair) => out.push(pair),
                Err(e) => out.push((Pubkey::default(), Err(RouterError::Rpc(e.to_string())))),
            }
        }
        out
    }

    pub fn with_timeout(self, _t: Duration) -> Self {
        // RpcClient timeout is set at construction time; this is a
        // placeholder so callers can chain without conditional code.
        self
    }
}
