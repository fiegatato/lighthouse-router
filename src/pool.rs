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

    /// Whether the pool currently has any liquidity. Defaults to true; the
    /// graph builder uses this to skip pools that would only ever quote 0
    /// (and could otherwise show up in cycle reconstruction with NaN weights).
    fn is_active(&self) -> bool {
        true
    }
}

/// Sum type holding any concrete pool. We dispatch through this so the
/// router and graph can be generic over a single type while still mixing
/// venues at runtime.
pub enum AnyPool {
    ConstantProduct(crate::types::Pool),
    Whirlpool(crate::orca::Whirlpool),
    Phoenix(crate::phoenix::OrderBook),
}

impl Quoter for AnyPool {
    fn venue(&self) -> &'static str {
        match self {
            AnyPool::ConstantProduct(p) => p.venue(),
            AnyPool::Whirlpool(p) => p.venue(),
            AnyPool::Phoenix(p) => p.venue(),
        }
    }
    fn address(&self) -> Pubkey {
        match self {
            AnyPool::ConstantProduct(p) => p.address(),
            AnyPool::Whirlpool(p) => p.address(),
            AnyPool::Phoenix(p) => p.address(),
        }
    }
    fn mints(&self) -> (Pubkey, Pubkey) {
        match self {
            AnyPool::ConstantProduct(p) => p.mints(),
            AnyPool::Whirlpool(p) => p.mints(),
            AnyPool::Phoenix(p) => p.mints(),
        }
    }
    fn quote(&self, side: Side, amount_in: u64) -> u64 {
        match self {
            AnyPool::ConstantProduct(p) => p.quote(side, amount_in),
            AnyPool::Whirlpool(p) => p.quote(side, amount_in),
            AnyPool::Phoenix(p) => p.quote(side, amount_in),
        }
    }
    fn is_active(&self) -> bool {
        match self {
            AnyPool::ConstantProduct(p) => p.is_active(),
            AnyPool::Whirlpool(p) => p.is_active(),
            AnyPool::Phoenix(p) => p.is_active(),
        }
    }
}
