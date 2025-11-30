use crate::state::*;
use anchor_lang::prelude::*;
use anchor_spl::associated_token::AssociatedToken;
use anchor_spl::token_interface::{mint_to, Mint, MintTo, TokenAccount, TokenInterface};

pub fn initialize_handler(ctx: Context<Initialize>) -> Result<()> {
    let alice = &mut ctx.accounts.alice;
    alice.bump = ctx.bumps.alice;
    let bob = &mut ctx.accounts.bob;
    bob.bump = ctx.bumps.bob;

    let alice_seeds: &[&[&[u8]]] = &[&[b"alice", &ctx.bumps.alice.to_le_bytes()]];
    let bob_seeds: &[&[&[u8]]] = &[&[b"bob", &ctx.bumps.bob.to_le_bytes()]];

    msg!("Minting tokens");
    mint_to(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            MintTo {
                mint: ctx.accounts.mint_a.to_account_info(),
                to: ctx.accounts.alice_ata_a.to_account_info(),
                authority: ctx.accounts.alice.to_account_info(),
            },
            &alice_seeds[..],
        ),
        MINT_AMOUNT,
    )?;

    mint_to(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            MintTo {
                mint: ctx.accounts.mint_b.to_account_info(),
                to: ctx.accounts.bob_ata_b.to_account_info(),
                authority: ctx.accounts.bob.to_account_info(),
            },
            &bob_seeds[..],
        ),
        MINT_AMOUNT,
    )?;
    msg!("Minting success");

    Ok(())
}

#[derive(Accounts)]

pub struct Initialize<'info> {
    #[account(mut)]
    pub user: Signer<'info>,
    #[account(
        init,
        seeds=[b"alice"],
        space=8+AliceState::INIT_SPACE,
        payer=user,
        bump,
    )]
    pub alice: Account<'info, AliceState>,
    #[account(
        init,
        seeds=[b"bob"],
        space=8+BobState::INIT_SPACE,
        payer=user,
        bump,
    )]
    pub bob: Account<'info, BobState>,

    #[account(
        init,
        payer=user,
        seeds=[b"mint_a"],
        bump,
        mint::authority=alice,
        mint::decimals=DECIMALS,
    )]
    pub mint_a: InterfaceAccount<'info, Mint>,
    #[account(
        init,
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

    pub token_program: Interface<'info, TokenInterface>,
    pub associated_token_program: Program<'info, AssociatedToken>,
    pub system_program: Program<'info, System>,
}
