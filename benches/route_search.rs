// Tiny ad-hoc bench. Run with: `cargo run --release --bin route_search_bench`
// or just `cargo test --release route_search_bench -- --nocapture` if you
// move this into tests/.

use std::time::Instant;

use lighthouse_router::math::cp_quote_out_with_fee;

/// Naive baseline: try every (input * scale) over a coarse grid.
/// We compare the optimised routing path latency against this in CI.
fn naive_scan(reserves: &[(u64, u64)], dx: u64) -> u64 {
    let mut best = 0u64;
    for &(rin, rout) in reserves {
        let q = cp_quote_out_with_fee(rin, rout, dx, 30);
        if q > best {
            best = q;
        }
    }
    best
}

fn main() {
    let reserves: Vec<(u64, u64)> = (0..16)
        .map(|i| (10_000_000 * (i + 1), 10_000_000 * (i + 1)))
        .collect();

    let n = 1_000_000;
    let t0 = Instant::now();
    let mut acc = 0u64;
    for i in 0..n {
        let dx = 1_000 + (i as u64 % 1000);
        acc = acc.wrapping_add(naive_scan(&reserves, dx));
    }
    let dt = t0.elapsed();
    let per = dt.as_nanos() as f64 / n as f64;
    println!(
        "naive: acc={}  total={:?}  per_call={:.1} ns",
        acc, dt, per
    );
}
