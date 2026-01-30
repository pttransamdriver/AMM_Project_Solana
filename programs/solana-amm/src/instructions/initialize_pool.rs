use anchor_lang::prelude::*;
use anchor_spl::token::{Mint, Token, TokenAccount};

use crate::constants::*;
use crate::errors::AmmError;
use crate::state::LiquidityPool;

#[derive(Accounts)]
pub struct InitializePool<'info> {
    #[account(mut)]
    pub authority: Signer<'info>,

    /// Token A mint
    pub token_a_mint: Account<'info, Mint>,

    /// Token B mint
    pub token_b_mint: Account<'info, Mint>,

    /// Liquidity pool state account
    #[account(
        init,
        payer = authority,
        space = LiquidityPool::LEN,
        seeds = [
            POOL_SEED,
            token_a_mint.key().as_ref(),
            token_b_mint.key().as_ref(),
        ],
        bump
    )]
    pub pool: Account<'info, LiquidityPool>,

    /// Pool authority PDA
    /// CHECK: This is a PDA used as authority for token accounts
    #[account(
        seeds = [
            POOL_AUTHORITY_SEED,
            pool.key().as_ref(),
        ],
        bump
    )]
    pub pool_authority: UncheckedAccount<'info>,

    /// Token A vault
    #[account(
        init,
        payer = authority,
        token::mint = token_a_mint,
        token::authority = pool_authority,
    )]
    pub token_a_vault: Account<'info, TokenAccount>,

    /// Token B vault
    #[account(
        init,
        payer = authority,
        token::mint = token_b_mint,
        token::authority = pool_authority,
    )]
    pub token_b_vault: Account<'info, TokenAccount>,

    /// LP token mint
    #[account(
        init,
        payer = authority,
        mint::decimals = 9,
        mint::authority = pool_authority,
        seeds = [
            LP_MINT_SEED,
            pool.key().as_ref(),
        ],
        bump
    )]
    pub lp_mint: Account<'info, Mint>,

    pub token_program: Program<'info, Token>,
    pub system_program: Program<'info, System>,
    pub rent: Sysvar<'info, Rent>,
}

pub fn handler(
    ctx: Context<InitializePool>,
    fee_numerator: u64,
    fee_denominator: u64,
) -> Result<()> {
    // Validate fee parameters
    require!(
        fee_denominator > 0 && fee_numerator <= fee_denominator,
        AmmError::InvalidFee
    );

    // Ensure tokens are different
    require!(
        ctx.accounts.token_a_mint.key() != ctx.accounts.token_b_mint.key(),
        AmmError::IdenticalTokens
    );

    let pool = &mut ctx.accounts.pool;
    
    // Initialize pool state
    pool.authority = ctx.accounts.authority.key();
    pool.token_a_mint = ctx.accounts.token_a_mint.key();
    pool.token_b_mint = ctx.accounts.token_b_mint.key();
    pool.token_a_vault = ctx.accounts.token_a_vault.key();
    pool.token_b_vault = ctx.accounts.token_b_vault.key();
    pool.lp_mint = ctx.accounts.lp_mint.key();
    pool.token_a_reserve = 0;
    pool.token_b_reserve = 0;
    pool.constant_product_k = 0;
    pool.fee_numerator = fee_numerator;
    pool.fee_denominator = fee_denominator;
    pool.total_lp_supply = 0;
    pool.bump = ctx.bumps.pool;
    pool.authority_bump = ctx.bumps.pool_authority;
    pool.lp_mint_bump = ctx.bumps.lp_mint;
    pool.is_initialized = true;
    pool.last_trade_slot = 0;
    pool.total_fees_token_a = 0;
    pool.total_fees_token_b = 0;

    msg!("Pool initialized successfully");
    msg!("Token A: {}", pool.token_a_mint);
    msg!("Token B: {}", pool.token_b_mint);
    msg!("Fee: {}/{}", fee_numerator, fee_denominator);

    Ok(())
}

