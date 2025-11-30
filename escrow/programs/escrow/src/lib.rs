use anchor_lang::prelude::*;
pub mod instructions;
pub mod state;
use instructions::{initialize::*, swap::*};

declare_id!("7Y3mf1K4Srg4bPoXx3jDexryBWFrMCJt2HqrvPFGBXXP");

#[program]
pub mod solpg {
    use super::*;
    pub fn initialize(ctx: Context<Initialize>) -> Result<()> {
        initialize_handler(ctx)
    }
    pub fn swap(ctx: Context<Swap>, amount: u64) -> Result<()> {
        swap_handler(ctx, amount)
    }
}
