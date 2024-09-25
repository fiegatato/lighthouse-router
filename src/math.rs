// Constant-product AMM math: x * y = k.
//
// Given reserves (x, y) and an input amount dx, the output dy that keeps
// k invariant is:
//
//      dy = (y * dx) / (x + dx)
//
// All computations use u128 internally to avoid overflow on big reserves.

pub fn cp_quote_out(reserve_in: u64, reserve_out: u64, amount_in: u64) -> u64 {
    if amount_in == 0 || reserve_in == 0 || reserve_out == 0 {
        return 0;
    }
    let x = reserve_in as u128;
    let y = reserve_out as u128;
    let dx = amount_in as u128;
    let num = y * dx;
    let den = x + dx;
    (num / den) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn balanced_pool_half_input() {
        // x = y = 1_000_000, input = 1_000  ->  dy = 1_000_000 * 1_000 / 1_001_000
        // = 999.000999... rounded down -> 999
        let out = cp_quote_out(1_000_000, 1_000_000, 1_000);
        assert_eq!(out, 999);
    }

    #[test]
    fn empty_reserve_returns_zero() {
        assert_eq!(cp_quote_out(0, 1_000, 100), 0);
        assert_eq!(cp_quote_out(1_000, 0, 100), 0);
    }

    #[test]
    fn zero_input_returns_zero() {
        assert_eq!(cp_quote_out(1_000, 1_000, 0), 0);
    }
}
