//! Orca Whirlpool (concentrated liquidity) pool parsing.
//!
//! Whirlpool layout uses a current sqrt_price (Q64.64), an active in-range
//! `liquidity` value, and tick arrays for crossings. We only decode the
//! fields needed for routing.

use solana_sdk::pubkey::Pubkey;

const WHIRLPOOL_DISCRIMINATOR: [u8; 8] = [63, 149, 209, 12, 225, 128, 99, 9];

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
