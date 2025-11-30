use crate::state::*;
use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token_interface::{
    transfer_checked, Mint, TokenAccount, TokenInterface, TransferChecked,
};

pub fn swap_handler(ctx: Context<Swap>, amount: u64) -> Result<()> {
    let alice_seeds: &[&[&[u8]]] = &[&[b"alice", &ctx.accounts.alice.bump.to_le_bytes()]];
    let bob_seeds: &[&[&[u8]]] = &[&[b"bob", &ctx.accounts.bob.bump.to_le_bytes()]];
    transfer_checked(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            TransferChecked {
                from: ctx.accounts.alice_ata_a.to_account_info(),
                mint: ctx.accounts.mint_a.to_account_info(),
                to: ctx.accounts.bob_ata_a.to_account_info(),
                authority: ctx.accounts.alice.to_account_info(),
            },
            alice_seeds,
        ),
        amount,
        ctx.accounts.mint_a.decimals,
    )?;
    transfer_checked(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            TransferChecked {
                from: ctx.accounts.bob_ata_b.to_account_info(),
                mint: ctx.accounts.mint_b.to_account_info(),
                to: ctx.accounts.alice_ata_b.to_account_info(),
                authority: ctx.accounts.bob.to_account_info(),
            },
            bob_seeds,
        ),
        amount,
        ctx.accounts.mint_b.decimals,
    )?;
    Ok(())
}

#[derive(Accounts)]
pub struct Swap<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(
        init_if_needed,
        seeds=[b"alice"],
        space=8+AliceState::INIT_SPACE,
        payer=user,
        bump,
    )]
    pub alice: Account<'info, AliceState>,
    #[account(
        init_if_needed,
        seeds=[b"bob"],
        space=8+BobState::INIT_SPACE,
        payer=user,
        bump,
    )]
    pub bob: Account<'info, BobState>,

    #[account(
        init_if_needed,
        payer=user,
        seeds=[b"mint_a"],
        bump,
        mint::authority=alice,
        mint::decimals=DECIMALS,
    )]
    pub mint_a: InterfaceAccount<'info, Mint>,
    #[account(
        init_if_needed,
        payer=user,
        seeds=[b"mint_b"],
        mint::authority=bob,
        mint::decimals=DECIMALS,
        bump,
    )]
    pub mint_b: InterfaceAccount<'info, Mint>,

    #[account(
        init_if_needed,
        payer=user,
        associated_token::mint=mint_a,
        associated_token::authority = alice,
    )]
    pub alice_ata_a: InterfaceAccount<'info, TokenAccount>,
    #[account(
        init_if_needed,
        payer=user,
        associated_token::mint=mint_b,
        associated_token::authority = alice,
    )]
    pub alice_ata_b: InterfaceAccount<'info, TokenAccount>,

    #[account(
        init_if_needed,
        payer=user,
        associated_token::mint=mint_a,
        associated_token::authority = bob,
    )]
    pub bob_ata_a: InterfaceAccount<'info, TokenAccount>,
    #[account(
        init_if_needed,
        payer=user,
        associated_token::mint=mint_b,
        associated_token::authority = bob,
    )]
    pub bob_ata_b: InterfaceAccount<'info, TokenAccount>,

    pub system_program: Program<'info, System>,
    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
}
