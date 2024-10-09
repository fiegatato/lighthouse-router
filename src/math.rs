// Constant-product AMM math: x * y = k.
//
// dy = (y * dx_eff) / (x + dx_eff), where dx_eff is dx net of fees.
//
// To avoid precision loss we don't divide by BPS_DENOM until the very end:
//
//      num = (BPS - fee) * dx * y
//      den = BPS * x + (BPS - fee) * dx
//      dy  = num / den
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
    let bps_denom = BPS_DENOM as u128;
    if bps >= bps_denom {
        return 0;
    }
    let x = reserve_in as u128;
    let y = reserve_out as u128;
    let dx = amount_in as u128;

    let net = bps_denom - bps;
    let num = net * dx * y;
    let den = bps_denom * x + net * dx;
    (num / den) as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn balanced_pool_no_fee() {
        // dy = 1_000_000 * 1_000 / 1_001_000 = 999 (rounded down)
        assert_eq!(cp_quote_out(1_000_000, 1_000_000, 1_000), 999);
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
    }

    #[test]
    fn fee_25bps_known_value() {
        // (9975 * 1000 * 1_000_000) / (10000 * 1_000_000 + 9975 * 1000) = 996
        assert_eq!(cp_quote_out_with_fee(1_000_000, 1_000_000, 1_000, 25), 996);
    }
}
