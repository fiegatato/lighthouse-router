// Raydium AMM v4 account decoding.
// Layout reference: AmmInfo struct, ~752 bytes.
// TODO: this only pulls the fields I need for routing right now.

use crate::types::Pool;
use solana_sdk::pubkey::Pubkey;

const RAYDIUM_AMM_V4_LAYOUT_LEN: usize = 752;

pub fn decode_amm_info(_data: &[u8]) -> Option<Pool> {
    // wip — coming back to this
    None
}

#[allow(dead_code)]
fn read_pubkey(data: &[u8], offset: usize) -> Pubkey {
    let mut bytes = [0u8; 32];
    bytes.copy_from_slice(&data[offset..offset + 32]);
    Pubkey::new_from_array(bytes)
}

#[allow(dead_code)]
fn read_u64(data: &[u8], offset: usize) -> u64 {
    let mut bytes = [0u8; 8];
    bytes.copy_from_slice(&data[offset..offset + 8]);
    u64::from_le_bytes(bytes)
}
