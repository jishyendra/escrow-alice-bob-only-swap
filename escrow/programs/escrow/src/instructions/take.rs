use crate::state::*;
use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, TokenAccount};
use anchor_spl::token_interface::{mint_to, transfer_checked, MintTo, TokenInterface};

pub fn take_handler(ctx: Context<Take>) -> Result<()> {
    msg!("Take handler");
    Ok(())
}
#[derive(Accounts)]
pub struct Take<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    #[account(
        seeds=[b"alice"],
        bump=alice.bump,
    )]
    pub alice: Account<'info, AliceState>,

    #[account(
        mint::authority=alice,
        mint::decimals=8,
    )]
    pub alice_mint: InterfaceAccount<'info, Mint>,

    #[account(
        associated_token::mint = alice_mint,
        associated_token::authority = alice,
        associated_token::token_program = token_program,
    )]
    pub alice_ata: InterfaceAccount<'info, TokenAccount>,

    #[account(
        seeds=[b"bob"],
        bump=bob.bump,
    )]
    pub bob: Account<'info, BobState>,

    #[account(
        mint::authority=bob,
        mint::decimals=8,
    )]
    pub bob_mint: InterfaceAccount<'info, Mint>,

    #[account(
        associated_token::mint = alice_mint,
        associated_token::authority = alice,
        associated_token::token_program = token_program,
    )]
    pub bob_ata: InterfaceAccount<'info, TokenAccount>,

    pub system_program: Program<'info, System>,
    pub token_program: Interface<'info, TokenInterface>,
}
