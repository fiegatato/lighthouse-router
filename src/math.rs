// Constant-product AMM math: x * y = k.
//
// Given reserves (x, y) and an input amount dx, the output dy that keeps
// k invariant is:
//
//      dy = (y * dx_eff) / (x + dx_eff)
//
// where dx_eff = dx * (10_000 - fee_bps) / 10_000 is the input net of fees
// (fees stay in the pool and accrue to LPs).
//
// All computations use u128 internally to avoid overflow on big reserves.

pub const BPS_DENOM: u64 = 10_000;

pub fn cp_quote_out(reserve_in: u64, reserve_out: u64, amount_in: u64) -> u64 {
    cp_quote_out_with_fee(reserve_in, reserve_out, amount_in, 0)
}

pub fn cp_quote_out_with_fee(
    reserve_in: u64,
    reserve_out: u64,
    amount_in: u64,
    fee_bps: u16,
) -> u64 {
    if amount_in == 0 || reserve_in == 0 || reserve_out == 0 {
        return 0;
    }
    let bps = fee_bps as u128;
    if bps >= BPS_DENOM as u128 {
        return 0;
    }
    let x = reserve_in as u128;
    let y = reserve_out as u128;
    let dx = amount_in as u128;
    let dx_eff = dx * (BPS_DENOM as u128 - bps) / BPS_DENOM as u128;
    let num = y * dx_eff;
    let den = x + dx_eff;
    (num / den) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn balanced_pool_half_input() {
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

    #[test]
    fn fee_30bps_reduces_output() {
        let no_fee = cp_quote_out_with_fee(1_000_000, 1_000_000, 1_000, 0);
        let fee = cp_quote_out_with_fee(1_000_000, 1_000_000, 1_000, 30);
        assert!(fee < no_fee);
        // ~0.3% less, give or take rounding
        assert!(fee >= 996 && fee <= 998, "fee output = {}", fee);
    }
}
