//! Arbitrage cycle detection.
//!
//! We build a price graph using -log(quote_ratio) as edge weights
//! (see `graph::edge_log_weight`). A negative-weight cycle in this graph
//! means the product of price ratios around the cycle exceeds 1, i.e. a
//! profitable arbitrage exists at marginal sizes.
//!
//! We use Bellman-Ford with relaxation tracking, then walk back through
//! the predecessor table to reconstruct the cycle.

use std::collections::HashMap;

use solana_sdk::pubkey::Pubkey;

use crate::graph::{edge_log_weight, Graph};
use crate::pool::Quoter;

#[derive(Debug, Clone)]
pub struct ArbCycle {
    pub mints: Vec<Pubkey>,
    pub pool_indices: Vec<usize>,
    /// Sum of -log(price) along the cycle. Negative => profitable.
    pub log_weight: f64,
}

/// Find one arbitrage cycle starting from `start_mint`, or `None` if the
/// graph has no negative-weight cycle reachable from it.
///
/// `probe`: the input size used to approximate the marginal price on each
/// edge — pick something small relative to typical pool reserves.
/// `max_len`: cap on cycle length (hops). Solana DEX arbs are usually
/// small (3-4 hops), and capping keeps Bellman-Ford bounded.
pub fn find_negative_cycle<Q: Quoter>(
    graph: &Graph<Q>,
    start_mint: Pubkey,
    probe: u64,
    max_len: usize,
) -> Option<ArbCycle> {
    let mut dist: HashMap<Pubkey, f64> = HashMap::new();
    let mut pred: HashMap<Pubkey, (Pubkey, usize)> = HashMap::new(); // node -> (prev, pool_idx)
    dist.insert(start_mint, 0.0);

    let nodes: Vec<Pubkey> = graph.adj.keys().copied().collect();
    let iters = max_len.max(1).min(nodes.len().max(1));

    let mut last_relaxed: Option<Pubkey> = None;
    for _ in 0..iters {
        last_relaxed = None;
        for u in &nodes {
            let du = match dist.get(u) {
                Some(v) => *v,
                None => continue,
            };
            for edge in graph.neighbors(u) {
                let w = match edge_log_weight(graph, edge, probe) {
                    Some(w) => w,
                    None => continue,
                };
                let alt = du + w;
                let cur = dist.get(&edge.to).copied().unwrap_or(f64::INFINITY);
                // Tightened epsilon: a balanced cycle relaxes by ~1e-15 due
                // to f64 rounding through ln(); 1e-9 keeps real arbs but
                // rejects phantom cycles. See tests/arb_regression.rs.
                if alt + 1e-9 < cur {
                    dist.insert(edge.to, alt);
                    pred.insert(edge.to, (*u, edge.pool_idx));
                    last_relaxed = Some(edge.to);
                }
            }
        }
        if last_relaxed.is_none() {
            return None;
        }
    }

    // If we still relaxed on the final iteration, walk back from that
    // node enough times to land inside the cycle, then reconstruct.
    let mut node = last_relaxed?;
    for _ in 0..nodes.len() {
        node = pred.get(&node)?.0;
    }

    let cycle_anchor = node;
    let mut mints = vec![cycle_anchor];
    let mut pools = Vec::new();
    let mut cur = pred.get(&cycle_anchor)?.clone();
    pools.push(cur.1);
    while cur.0 != cycle_anchor {
        mints.push(cur.0);
        cur = pred.get(&cur.0)?.clone();
        pools.push(cur.1);
    }
    mints.reverse();
    pools.reverse();

    let log_weight = pools
        .iter()
        .zip(mints.windows(2).chain(std::iter::once(&[*mints.last()?, mints[0]][..])))
        .filter_map(|(idx, pair)| {
            let edge = graph
                .neighbors(&pair[0])
                .iter()
                .find(|e| e.pool_idx == *idx && e.to == pair[1])?;
            edge_log_weight(graph, edge, probe)
        })
        .sum::<f64>();

    Some(ArbCycle {
        mints,
        pool_indices: pools,
        log_weight,
    })
}
