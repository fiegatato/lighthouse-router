use solana_sdk::pubkey::Pubkey;

#[derive(Debug, Clone)]
pub struct Pool {
    pub address: Pubkey,
    pub mint_a: Pubkey,
    pub mint_b: Pubkey,
    pub reserve_a: u64,
    pub reserve_b: u64,
    // TODO: fee_bps, decimals, etc.
}

#[derive(Debug, Clone, Copy)]
pub enum Side {
    AtoB,
    BtoA,
}
