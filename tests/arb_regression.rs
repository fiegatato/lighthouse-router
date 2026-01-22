//! Regression: a graph with no profitable cycle should return None
//! from `find_negative_cycle`. We had a bug where rounding error in the
//! log-weight computation could cause Bellman-Ford to relax a final
//! edge by ~1e-15 and report a phantom cycle.

use lighthouse_router::{find_negative_cycle, AnyPool, Graph, Pool};
use solana_sdk::pubkey::Pubkey;

#[test]
fn no_phantom_cycle_for_balanced_triangle() {
    let a = Pubkey::new_unique();
    let b = Pubkey::new_unique();
    let c = Pubkey::new_unique();

    // Perfectly balanced triangle: A=B=C in price.
    let pools = vec![
        AnyPool::ConstantProduct(Pool {
            address: Pubkey::new_unique(),
            mint_a: a, mint_b: b,
            reserve_a: 1_000_000, reserve_b: 1_000_000,
            fee_bps: 0,
        }),
        AnyPool::ConstantProduct(Pool {
            address: Pubkey::new_unique(),
            mint_a: b, mint_b: c,
            reserve_a: 1_000_000, reserve_b: 1_000_000,
            fee_bps: 0,
        }),
        AnyPool::ConstantProduct(Pool {
            address: Pubkey::new_unique(),
            mint_a: c, mint_b: a,
            reserve_a: 1_000_000, reserve_b: 1_000_000,
            fee_bps: 0,
        }),
    ];

    let graph = Graph::build(pools);
    // Probe small enough that price impact is negligible — no real arb.
    let result = find_negative_cycle(&graph, a, 100, 4);
    assert!(
        result.is_none(),
        "expected no cycle in a balanced triangle, got {:?}",
        result.map(|c| c.log_weight)
    );
}
