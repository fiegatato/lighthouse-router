//! Quoter abstraction. Each DEX integration implements `Quoter` so the
//! router can mix venues in a single graph.

use solana_sdk::pubkey::Pubkey;

use crate::types::Side;

pub trait Quoter {
    /// Stable identifier for this venue (e.g. "raydium-amm-v4").
    fn venue(&self) -> &'static str;

    /// Pool address.
    fn address(&self) -> Pubkey;

    /// (mint_a, mint_b) — order is canonical to the pool.
    fn mints(&self) -> (Pubkey, Pubkey);

    /// Quote how much output a swap of `amount_in` in `side` direction
    /// would produce, given the pool's current state.
    fn quote(&self, side: Side, amount_in: u64) -> u64;
}
