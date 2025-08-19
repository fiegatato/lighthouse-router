use solana_sdk::pubkey::Pubkey;

use crate::pool::Quoter;

#[derive(Debug, Clone)]
pub struct Pool {
    pub address: Pubkey,
    pub mint_a: Pubkey,
    pub mint_b: Pubkey,
    pub reserve_a: u64,
    pub reserve_b: u64,
    pub fee_bps: u16,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    AtoB,
    BtoA,
}

impl Quoter for Pool {
    fn venue(&self) -> &'static str {
        "constant-product"
    }

    fn address(&self) -> Pubkey {
        self.address
    }

    fn mints(&self) -> (Pubkey, Pubkey) {
        (self.mint_a, self.mint_b)
    }

    fn quote(&self, side: Side, amount_in: u64) -> u64 {
        let (rin, rout) = match side {
            Side::AtoB => (self.reserve_a, self.reserve_b),
            Side::BtoA => (self.reserve_b, self.reserve_a),
        };
        crate::math::cp_quote_out_with_fee(rin, rout, amount_in, self.fee_bps)
    }
    fn is_active(&self) -> bool {
        self.reserve_a > 0 && self.reserve_b > 0
    }
}
