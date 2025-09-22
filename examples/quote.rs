//! End-to-end quote example with two synthetic constant-product pools.
//!
//! Run with: cargo run --example quote

use lighthouse_router::{best_route, AnyPool, Graph, Pool};
use solana_sdk::pubkey::Pubkey;

fn main() {
    let usdc = Pubkey::new_unique();
    let sol = Pubkey::new_unique();
    let usdt = Pubkey::new_unique();

    let pools = vec![
        AnyPool::ConstantProduct(Pool {
            address: Pubkey::new_unique(),
            mint_a: usdc,
            mint_b: sol,
            reserve_a: 100_000_000_000, // 100k USDC (6dp)
            reserve_b: 1_000_000_000_000, // 1k SOL (9dp)
            fee_bps: 25,
        }),
        AnyPool::ConstantProduct(Pool {
            address: Pubkey::new_unique(),
            mint_a: sol,
            mint_b: usdt,
            reserve_a: 1_000_000_000_000,
            reserve_b: 100_000_000_000,
            fee_bps: 25,
        }),
        AnyPool::ConstantProduct(Pool {
            address: Pubkey::new_unique(),
            mint_a: usdc,
            mint_b: usdt,
            reserve_a: 50_000_000_000,
            reserve_b: 50_000_000_000,
            fee_bps: 5,
        }),
    ];

    let graph = Graph::build(pools);
    let route = best_route(&graph, usdc, usdt, 1_000_000_000, 3).expect("a route exists");

    println!("input  : 1_000_000_000 USDC atoms");
    println!("output : {} USDT atoms", route.amount_out);
    println!("hops   :");
    for (i, step) in route.steps.iter().enumerate() {
        println!(
            "  {} venue={} pool={} {} -> {}",
            i + 1,
            step.venue,
            step.pool_idx,
            step.amount_in,
            step.amount_out
        );
    }
}
