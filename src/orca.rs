//! Orca Whirlpool (concentrated liquidity) pool parsing.
//!
//! Whirlpool layout uses a current sqrt_price (Q64.64), an active in-range
//! `liquidity` value, and tick arrays for crossings. We only decode the
//! fields needed for routing.

use solana_sdk::pubkey::Pubkey;

use crate::pool::Quoter;
use crate::types::Side;

const WHIRLPOOL_DISCRIMINATOR: [u8; 8] = [63, 149, 209, 12, 225, 128, 99, 9];

/// Q64.64 fixed-point one.
const Q64: u128 = 1u128 << 64;

#[derive(Debug, Clone)]
pub struct Whirlpool {
    pub address: Pubkey,
    pub mint_a: Pubkey,
    pub mint_b: Pubkey,
    pub fee_rate_bps: u16,
    pub tick_spacing: u16,
    pub liquidity: u128,
    pub sqrt_price_x64: u128,
    pub current_tick: i32,
}

pub fn decode_whirlpool(address: Pubkey, data: &[u8]) -> Option<Whirlpool> {
    // Whirlpool accounts begin with an 8-byte Anchor discriminator.
    if data.len() < 8 + 261 {
        return None;
    }
    if data[..8] != WHIRLPOOL_DISCRIMINATOR {
        return None;
    }

    // Offsets are relative to data[8..]. These match the on-chain layout
    // of the Whirlpool struct used by orca's Anchor program.
    let body = &data[8..];

    // bump (1) + tick_spacing (2) + tick_spacing_seed (2) + fee_rate (2) + protocol_fee_rate (2)
    let tick_spacing = u16_at(body, 1)?;
    let fee_rate = u16_at(body, 5)?;       // expressed in hundredths of a bp (1e-6)
    // ... we skip protocol_fee_rate at offset 7
    // liquidity (16) at offset 9
    let liquidity = u128_at(body, 9)?;
    let sqrt_price_x64 = u128_at(body, 25)?;
    let current_tick = i32_at(body, 41)?;
    // mint_a / mint_b are further down — these offsets line up with the
    // upstream layout (token_mint_a / token_mint_b), modulo the vault
    // pubkeys we're skipping.
    let mint_a = pubkey_at(body, 101)?;
    let mint_b = pubkey_at(body, 181)?;

    Some(Whirlpool {
        address,
        mint_a,
        mint_b,
        // Whirlpool fee_rate is in hundredths of a bp; convert to bps (rounding up).
        fee_rate_bps: ((fee_rate as u32 + 99) / 100) as u16,
        tick_spacing,
        liquidity,
        sqrt_price_x64,
        current_tick,
    })
}

fn u16_at(d: &[u8], o: usize) -> Option<u16> {
    Some(u16::from_le_bytes(d.get(o..o + 2)?.try_into().ok()?))
}
fn i32_at(d: &[u8], o: usize) -> Option<i32> {
    Some(i32::from_le_bytes(d.get(o..o + 4)?.try_into().ok()?))
}
fn u128_at(d: &[u8], o: usize) -> Option<u128> {
    Some(u128::from_le_bytes(d.get(o..o + 16)?.try_into().ok()?))
}
fn pubkey_at(d: &[u8], o: usize) -> Option<Pubkey> {
    let bytes: [u8; 32] = d.get(o..o + 32)?.try_into().ok()?;
    Some(Pubkey::new_from_array(bytes))
}

impl Whirlpool {
    /// Single-tick-range quote. This is exact while the swap stays inside
    /// the current tick's liquidity range; for larger trades that cross
    /// boundaries the caller has to walk the tick arrays (see tick.rs).
    /// Conservative ceiling on input amount before the swap would leave
    /// the current tick's liquidity range. We use the next tick boundary
    /// derived from `tick_spacing` and approximate the max in-range input.
    /// If the requested amount exceeds this, callers should fall back to
    /// a tick-walking implementation; for now we just refuse to quote.
    pub fn max_in_range_input(&self, side: Side) -> u128 {
        // sqrt_price_at_tick(t) ≈ 1.0001^(t/2). For the current tick,
        // the next boundary is current_tick ± tick_spacing.
        let l = self.liquidity;
        let sp = self.sqrt_price_x64;
        let spacing = self.tick_spacing.max(1) as f64;
        let cur = self.current_tick as f64;
        // The next *crossing* boundary is the next tick that lies on a
        // multiple of `tick_spacing`. We were previously stepping a full
        // `tick_spacing` from current_tick regardless of where the current
        // tick sits in its range, which over-estimated the headroom by up
        // to one spacing on the wrong side and under-estimated by one on
        // the right. Round to the nearest multiple of spacing instead.
        let cur_quant = (cur / spacing).floor() * spacing;
        let target_tick = match side {
            Side::AtoB => cur_quant,            // price moves down for AtoB
            Side::BtoA => cur_quant + spacing,  // price moves up for BtoA
        };
        let target_sp = (1.0001_f64.powf(target_tick / 2.0) * Q64 as f64) as u128;
        // Approximate input that brings sqrt-price to target.
        match side {
            Side::AtoB => {
                if target_sp == 0 || sp == 0 {
                    return 0;
                }
                // dx ≈ L * (1/sqrt(P_t) - 1/sqrt(P)) * Q64
                let inv_t = Q64.checked_mul(Q64).unwrap_or(u128::MAX) / target_sp;
                let inv_c = Q64.checked_mul(Q64).unwrap_or(u128::MAX) / sp;
                l.saturating_mul(inv_t.saturating_sub(inv_c)) / Q64
            }
            Side::BtoA => {
                // dy ≈ L * (sqrt(P_t) - sqrt(P))
                l.saturating_mul(target_sp.saturating_sub(sp)) / Q64
            }
        }
    }

    pub fn quote_in_range(&self, side: Side, amount_in: u64) -> u64 {
        if self.liquidity == 0 || amount_in == 0 || self.fee_rate_bps >= 10_000 {
            return 0;
        }
        // Refuse to quote if the input would cross into the next tick range.
        // The caller can split or fall back to a tick-walking route.
        if (amount_in as u128) > self.max_in_range_input(side) {
            return 0;
        }
        let l = self.liquidity;
        let sp = self.sqrt_price_x64;
        let net = (10_000u128 - self.fee_rate_bps as u128)
            .saturating_mul(amount_in as u128)
            / 10_000u128;
        if net == 0 {
            return 0;
        }

        // Concentrated liquidity update for an exact-input swap that stays
        // in the current range. Derivation:
        //   AtoB:  1/sqrt(P') = 1/sqrt(P) + dx_net / L
        //   BtoA:  sqrt(P')   = sqrt(P)   + dy_net / L
        // The output is then L * |sqrt(P') - sqrt(P)| (or the reciprocal
        // form for the other side), accounting for the Q64.64 scaling.
        let result: Option<u128> = (|| match side {
            Side::AtoB => {
                let num = l.checked_mul(sp)?;
                let term = net.checked_mul(sp)? / Q64;
                let den = l.checked_add(term)?;
                if den == 0 {
                    return None;
                }
                let sp_new = num / den;
                Some(l.checked_mul(sp.saturating_sub(sp_new))? / Q64)
            }
            Side::BtoA => {
                let sp_new = sp.checked_add(net.checked_mul(Q64)? / l)?;
                let diff = sp_new.saturating_sub(sp);
                let num = l.checked_mul(diff)?.checked_mul(Q64)?;
                let den = sp_new.checked_mul(sp)?;
                if den == 0 {
                    return None;
                }
                Some(num / den)
            }
        })();
        result
            .and_then(|v| u64::try_from(v).ok())
            .unwrap_or(0)
    }
}

impl Quoter for Whirlpool {
    fn venue(&self) -> &'static str {
        "orca-whirlpool"
    }
    fn address(&self) -> Pubkey {
        self.address
    }
    fn mints(&self) -> (Pubkey, Pubkey) {
        (self.mint_a, self.mint_b)
    }
    fn quote(&self, side: Side, amount_in: u64) -> u64 {
        self.quote_in_range(side, amount_in)
    }
    fn is_active(&self) -> bool {
        self.liquidity > 0
    }
}

