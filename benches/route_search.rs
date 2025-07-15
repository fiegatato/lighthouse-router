// Tiny ad-hoc bench. Run with: `cargo run --release --bin route_search_bench`
// or just `cargo test --release route_search_bench -- --nocapture` if you
// move this into tests/.

use std::time::Instant;

use lighthouse_router::math::cp_quote_out_with_fee;

fn main() {
    let n = 5_000_000;
    let t0 = Instant::now();
    let mut acc = 0u64;
    for i in 0..n {
        let dx = 1_000 + (i as u64 % 1000);
        acc = acc.wrapping_add(cp_quote_out_with_fee(
            10_000_000,
            10_000_000,
            dx,
            30,
        ));
    }
    let dt = t0.elapsed();
    let per = dt.as_nanos() as f64 / n as f64;
    println!("acc={}  total={:?}  per_quote={:.1} ns", acc, dt, per);
}
