//! Routing across the pool graph.
//!
//! We currently use exhaustive DFS up to a small max depth. For Solana DEXs
//! this is fine: the realistic hop ceiling is 3-4 (USDC -> intermediate ->
//! target), and the branching factor per token is bounded.

use solana_sdk::pubkey::Pubkey;

use crate::error::{Result, RouterError};
use crate::graph::Graph;
use crate::pool::Quoter;

#[derive(Debug, Clone)]
pub struct RouteStep {
    pub pool_idx: usize,
    pub venue: &'static str,
    pub from: Pubkey,
    pub to: Pubkey,
    pub amount_in: u64,
    pub amount_out: u64,
}

#[derive(Debug, Clone)]
pub struct Route {
    pub steps: Vec<RouteStep>,
    pub amount_out: u64,
}

/// Best single-hop quote between two mints.
pub fn best_direct<Q: Quoter>(
    graph: &Graph<Q>,
    from: Pubkey,
    to: Pubkey,
    amount_in: u64,
) -> Result<Route> {
    let mut best: Option<RouteStep> = None;
    for edge in graph.neighbors(&from) {
        if edge.to != to {
            continue;
        }
        let pool = &graph.pools[edge.pool_idx];
        let out = pool.quote(edge.side, amount_in);
        if out == 0 {
            continue;
        }
        if best.as_ref().map(|s| s.amount_out).unwrap_or(0) < out {
            best = Some(RouteStep {
                pool_idx: edge.pool_idx,
                venue: pool.venue(),
                from,
                to,
                amount_in,
                amount_out: out,
            });
        }
    }

    match best {
        Some(step) => {
            let out = step.amount_out;
            Ok(Route {
                steps: vec![step],
                amount_out: out,
            })
        }
        None => Err(RouterError::NoRoute),
    }
}

/// Best multi-hop route up to `max_hops` (>= 1).
pub fn best_route<Q: Quoter>(
    graph: &Graph<Q>,
    from: Pubkey,
    to: Pubkey,
    amount_in: u64,
    max_hops: usize,
) -> Result<Route> {
    if max_hops == 0 {
        return Err(RouterError::NoRoute);
    }
    let mut best: Option<Route> = None;
    let mut visited: Vec<Pubkey> = vec![from];
    let mut steps: Vec<RouteStep> = Vec::with_capacity(max_hops);
    dfs(
        graph, from, to, amount_in, max_hops, &mut visited, &mut steps, &mut best,
    );
    best.ok_or(RouterError::NoRoute)
}

fn dfs<Q: Quoter>(
    graph: &Graph<Q>,
    cur: Pubkey,
    to: Pubkey,
    amount_in: u64,
    hops_left: usize,
    visited: &mut Vec<Pubkey>,
    steps: &mut Vec<RouteStep>,
    best: &mut Option<Route>,
) {
    if hops_left == 0 || amount_in == 0 {
        return;
    }
    for edge in graph.neighbors(&cur) {
        if visited.contains(&edge.to) {
            continue; // no cycles in a forward route
        }
        let pool = &graph.pools[edge.pool_idx];
        let out = pool.quote(edge.side, amount_in);
        if out == 0 {
            continue;
        }
        let step = RouteStep {
            pool_idx: edge.pool_idx,
            venue: pool.venue(),
            from: cur,
            to: edge.to,
            amount_in,
            amount_out: out,
        };

        if edge.to == to {
            let candidate = Route {
                steps: {
                    let mut s = steps.clone();
                    s.push(step.clone());
                    s
                },
                amount_out: out,
            };
            if best.as_ref().map(|r| r.amount_out).unwrap_or(0) < candidate.amount_out {
                *best = Some(candidate);
            }
            continue;
        }

        steps.push(step);
        visited.push(edge.to);
        dfs(graph, edge.to, to, out, hops_left - 1, visited, steps, best);
        visited.pop();
        steps.pop();
    }
}
