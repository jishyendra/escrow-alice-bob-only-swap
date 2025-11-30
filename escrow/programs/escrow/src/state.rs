use anchor_lang::prelude::*;

pub const DECIMALS: u8 = 9;
pub const MINT_AMOUNT: u64 = 1000_000_000_000;
#[account]
#[derive(InitSpace)]
pub struct AliceState {
    pub bump: u8,
}

#[account]
#[derive(InitSpace)]
pub struct BobState {
    pub bump: u8,
}
