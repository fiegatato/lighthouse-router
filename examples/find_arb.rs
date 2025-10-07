//! Synthetic arbitrage example: 3 pools form a triangle whose product of
//! prices > 1, i.e. a profitable cycle in the graph.

use lighthouse_router::{find_negative_cycle, AnyPool, Graph, Pool};
use solana_sdk::pubkey::Pubkey;

fn main() {
    let a = Pubkey::new_unique();
    let b = Pubkey::new_unique();
    let c = Pubkey::new_unique();

    // Mispriced triangle: A->B->C->A nets a small gain.
    let pools = vec![
        AnyPool::ConstantProduct(Pool {
            address: Pubkey::new_unique(),
            mint_a: a, mint_b: b,
            reserve_a: 100_000_000, reserve_b: 100_500_000,
            fee_bps: 0,
        }),
        AnyPool::ConstantProduct(Pool {
            address: Pubkey::new_unique(),
            mint_a: b, mint_b: c,
            reserve_a: 100_000_000, reserve_b: 100_500_000,
            fee_bps: 0,
        }),
        AnyPool::ConstantProduct(Pool {
            address: Pubkey::new_unique(),
            mint_a: c, mint_b: a,
            reserve_a: 100_000_000, reserve_b: 100_500_000,
            fee_bps: 0,
        }),
    ];

    let graph = Graph::build(pools);
    match find_negative_cycle(&graph, a, 1_000, 4) {
        Some(cycle) => {
            println!("found cycle of length {} (log_weight={:.6})",
                     cycle.mints.len(), cycle.log_weight);
            for (i, m) in cycle.mints.iter().enumerate() {
                println!("  {}: {}", i, m);
            }
        }
        None => println!("no arbitrage cycle reachable from start"),
    }
}
