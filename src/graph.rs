//! Token graph construction.
//!
//! Each token mint is a node; each pool produces two directed edges (one per
//! side). The router walks this graph to find paths.

use std::collections::HashMap;

use solana_sdk::pubkey::Pubkey;

use crate::pool::Quoter;
use crate::types::Side;

#[derive(Clone)]
pub struct Edge {
    pub pool_idx: usize,
    pub from: Pubkey,
    pub to: Pubkey,
    pub side: Side,
}

pub struct Graph<Q: Quoter> {
    pub pools: Vec<Q>,
    pub adj: HashMap<Pubkey, Vec<Edge>>,
}

impl<Q: Quoter> Graph<Q> {
    pub fn build(pools: Vec<Q>) -> Self {
        let mut adj: HashMap<Pubkey, Vec<Edge>> = HashMap::new();
        for (i, p) in pools.iter().enumerate() {
            let (a, b) = p.mints();
            adj.entry(a).or_default().push(Edge {
                pool_idx: i,
                from: a,
                to: b,
                side: Side::AtoB,
            });
            adj.entry(b).or_default().push(Edge {
                pool_idx: i,
                from: b,
                to: a,
                side: Side::BtoA,
            });
        }
        Self { pools, adj }
    }

    pub fn neighbors(&self, mint: &Pubkey) -> &[Edge] {
        self.adj.get(mint).map(|v| v.as_slice()).unwrap_or(&[])
    }

    pub fn token_count(&self) -> usize {
        self.adj.len()
    }
}
