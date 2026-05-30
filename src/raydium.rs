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
fn read_pubkey(data: &[u8], offset: usize) -> Option<Pubkey> {
    let end = offset.checked_add(32)?;
    let slice = data.get(offset..end)?;
    let bytes: [u8; 32] = slice.try_into().ok()?;
    Some(Pubkey::new_from_array(bytes))
}

#[allow(dead_code)]
fn read_u64(data: &[u8], offset: usize) -> Option<u64> {
    let end = offset.checked_add(8)?;
    let slice = data.get(offset..end)?;
    let bytes: [u8; 8] = slice.try_into().ok()?;
    Some(u64::from_le_bytes(bytes))
}
