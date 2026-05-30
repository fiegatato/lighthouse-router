//! Phoenix on-chain CLOB integration.
//!
//! Phoenix markets keep bids and asks as ladders sorted by price. To quote,
//! we walk the levels on the side opposite our trade until the input is
//! exhausted, accumulating output.
//!
//! We don't decode the full market account here — a real client uses the
//! upstream phoenix-sdk for that. Instead we expose a typed `OrderBook`
//! and a quoter; the loader is the integration point that fills it.

use solana_sdk::pubkey::Pubkey;

use crate::pool::Quoter;
use crate::types::Side;

/// One ladder level. `price` is base/quote (i.e., quote per base) in
/// integer ticks; `base_qty` is the size in base lots.
#[derive(Debug, Clone, Copy)]
pub struct Level {
    pub price_ticks: u64,
    pub base_qty: u64,
}

#[derive(Debug, Clone)]
pub struct OrderBook {
    pub address: Pubkey,
    pub mint_base: Pubkey,
    pub mint_quote: Pubkey,
    pub tick_size_quote_atoms: u64,
    pub base_lot_size: u64,
    pub taker_fee_bps: u16,
    /// Sorted descending: highest bid first.
    pub bids: Vec<Level>,
    /// Sorted ascending: lowest ask first.
    pub asks: Vec<Level>,
}

impl OrderBook {
    /// Walk one side of the book until `amount_in` is consumed.
    pub fn quote_walk(&self, side: Side, amount_in: u64) -> u64 {
        if amount_in == 0 || self.taker_fee_bps >= 10_000 {
            return 0;
        }
        let net_in = (amount_in as u128)
            .saturating_mul(10_000 - self.taker_fee_bps as u128)
            / 10_000;
        if net_in == 0 {
            return 0;
        }

        match side {
            // Selling base for quote => walk bids (someone else buying base).
            Side::AtoB => {
                let mut remaining_base = net_in;
                let mut acc_quote: u128 = 0;
                for lvl in &self.bids {
                    if remaining_base == 0 {
                        break;
                    }
                    let level_base = lvl.base_qty as u128;
                    let take = level_base.min(remaining_base);
                    // quote_atoms = take_base_lots * price_ticks * tick_size
                    let quote = take
                        .saturating_mul(lvl.price_ticks as u128)
                        .saturating_mul(self.tick_size_quote_atoms as u128);
                    acc_quote = acc_quote.saturating_add(quote);
                    remaining_base -= take;
                }
                u64::try_from(acc_quote).unwrap_or(u64::MAX)
            }
            // Buying base with quote => walk asks.
            Side::BtoA => {
                let mut remaining_quote = net_in;
                let mut acc_base: u128 = 0;
                for lvl in &self.asks {
                    if remaining_quote == 0 {
                        break;
                    }
                    let level_quote = (lvl.base_qty as u128)
                        .saturating_mul(lvl.price_ticks as u128)
                        .saturating_mul(self.tick_size_quote_atoms as u128);
                    if level_quote == 0 {
                        continue;
                    }
                    let take_quote = level_quote.min(remaining_quote);
                    // base = quote / (price * tick_size)
                    let denom = (lvl.price_ticks as u128)
                        .saturating_mul(self.tick_size_quote_atoms as u128);
                    if denom == 0 {
                        continue;
                    }
                    let take_base = take_quote / denom;
                    acc_base = acc_base.saturating_add(take_base);
                    remaining_quote -= take_quote;
                }
                u64::try_from(acc_base).unwrap_or(u64::MAX)
            }
        }
    }
}

impl Quoter for OrderBook {
    fn venue(&self) -> &'static str {
        "phoenix"
    }
    fn address(&self) -> Pubkey {
        self.address
    }
    fn mints(&self) -> (Pubkey, Pubkey) {
        (self.mint_base, self.mint_quote)
    }
    fn quote(&self, side: Side, amount_in: u64) -> u64 {
        self.quote_walk(side, amount_in)
    }
    fn is_active(&self) -> bool {
        !self.bids.is_empty() || !self.asks.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn book() -> OrderBook {
        OrderBook {
            address: Pubkey::new_unique(),
            mint_base: Pubkey::new_unique(),
            mint_quote: Pubkey::new_unique(),
            tick_size_quote_atoms: 1,
            base_lot_size: 1,
            taker_fee_bps: 0,
            bids: vec![
                Level { price_ticks: 100, base_qty: 10 },
                Level { price_ticks: 99, base_qty: 20 },
            ],
            asks: vec![
                Level { price_ticks: 101, base_qty: 10 },
                Level { price_ticks: 102, base_qty: 20 },
            ],
        }
    }

    #[test]
    fn sell_base_walks_bids() {
        // 5 base @ 100 = 500
        assert_eq!(book().quote_walk(Side::AtoB, 5), 500);
        // 15 base = 10@100 + 5@99 = 1000 + 495 = 1495
        assert_eq!(book().quote_walk(Side::AtoB, 15), 1495);
    }

    #[test]
    fn buy_base_walks_asks() {
        // 505 quote @ 101 -> 5 base (505/101 = 5)
        assert_eq!(book().quote_walk(Side::BtoA, 505), 5);
    }
}
