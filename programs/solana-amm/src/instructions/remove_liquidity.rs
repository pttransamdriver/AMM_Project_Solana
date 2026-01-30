use anchor_lang::prelude::*;
use anchor_spl::token::{self, Burn, Mint, Token, TokenAccount, Transfer};

use crate::constants::*;
use crate::errors::AmmError;
use crate::state::LiquidityPool;

#[derive(Accounts)]
pub struct RemoveLiquidity<'info> {
    #[account(mut)]
    pub user: Signer<'info>,

    /// Liquidity pool state account
    #[account(
        mut,
        seeds = [
            POOL_SEED,
            pool.token_a_mint.as_ref(),
            pool.token_b_mint.as_ref(),
        ],
        bump = pool.bump,
        constraint = pool.is_initialized @ AmmError::PoolNotInitialized,
    )]
    pub pool: Account<'info, LiquidityPool>,

    /// Pool authority PDA
    /// CHECK: This is a PDA used as authority
    #[account(
        seeds = [
            POOL_AUTHORITY_SEED,
            pool.key().as_ref(),
        ],
        bump = pool.authority_bump,
    )]
    pub pool_authority: UncheckedAccount<'info>,

    /// User's token A account
    #[account(
        mut,
        constraint = user_token_a.mint == pool.token_a_mint @ AmmError::InvalidTokenMint,
    )]
    pub user_token_a: Account<'info, TokenAccount>,

    /// User's token B account
    #[account(
        mut,
        constraint = user_token_b.mint == pool.token_b_mint @ AmmError::InvalidTokenMint,
    )]
    pub user_token_b: Account<'info, TokenAccount>,

    /// Token A vault
    #[account(
        mut,
        constraint = token_a_vault.key() == pool.token_a_vault @ AmmError::InvalidTokenMint,
    )]
    pub token_a_vault: Account<'info, TokenAccount>,

    /// Token B vault
    #[account(
        mut,
        constraint = token_b_vault.key() == pool.token_b_vault @ AmmError::InvalidTokenMint,
    )]
    pub token_b_vault: Account<'info, TokenAccount>,

    /// LP token mint
    #[account(
        mut,
        constraint = lp_mint.key() == pool.lp_mint @ AmmError::InvalidTokenMint,
    )]
    pub lp_mint: Account<'info, Mint>,

    /// User's LP token account
    #[account(
        mut,
        constraint = user_lp_token.mint == pool.lp_mint @ AmmError::InvalidTokenMint,
    )]
    pub user_lp_token: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

pub fn handler(
    ctx: Context<RemoveLiquidity>,
    lp_token_amount: u64,
    min_token_a: u64,
    min_token_b: u64,
) -> Result<()> {
    require!(lp_token_amount > 0, AmmError::InvalidAmount);

    let pool = &mut ctx.accounts.pool;

    require!(pool.total_lp_supply > 0, AmmError::ZeroLiquidity);

    // Calculate proportional token amounts to return
    let token_a_amount = (lp_token_amount as u128)
        .checked_mul(pool.token_a_reserve as u128)
        .ok_or(AmmError::MathOverflow)?
        .checked_div(pool.total_lp_supply as u128)
        .ok_or(AmmError::MathOverflow)? as u64;

    let token_b_amount = (lp_token_amount as u128)
        .checked_mul(pool.token_b_reserve as u128)
        .ok_or(AmmError::MathOverflow)?
        .checked_div(pool.total_lp_supply as u128)
        .ok_or(AmmError::MathOverflow)? as u64;

    // Check slippage protection
    require!(
        token_a_amount >= min_token_a && token_b_amount >= min_token_b,
        AmmError::SlippageExceeded
    );

    // Burn LP tokens from user
    let cpi_accounts_burn = Burn {
        mint: ctx.accounts.lp_mint.to_account_info(),
        from: ctx.accounts.user_lp_token.to_account_info(),
        authority: ctx.accounts.user.to_account_info(),
    };
    token::burn(
        CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts_burn),
        lp_token_amount,
    )?;

    // Transfer tokens from vault to user
    let pool_key = pool.key();
    let authority_seeds = &[
        POOL_AUTHORITY_SEED,
        pool_key.as_ref(),
        &[pool.authority_bump],
    ];
    let signer_seeds = &[&authority_seeds[..]];

    let cpi_accounts_a = Transfer {
        from: ctx.accounts.token_a_vault.to_account_info(),
        to: ctx.accounts.user_token_a.to_account_info(),
        authority: ctx.accounts.pool_authority.to_account_info(),
    };
    token::transfer(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            cpi_accounts_a,
            signer_seeds,
        ),
        token_a_amount,
    )?;

    let cpi_accounts_b = Transfer {
        from: ctx.accounts.token_b_vault.to_account_info(),
        to: ctx.accounts.user_token_b.to_account_info(),
        authority: ctx.accounts.pool_authority.to_account_info(),
    };
    token::transfer(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            cpi_accounts_b,
            signer_seeds,
        ),
        token_b_amount,
    )?;

    // Update pool state
    pool.token_a_reserve = pool
        .token_a_reserve
        .checked_sub(token_a_amount)
        .ok_or(AmmError::MathOverflow)?;
    pool.token_b_reserve = pool
        .token_b_reserve
        .checked_sub(token_b_amount)
        .ok_or(AmmError::MathOverflow)?;
    pool.total_lp_supply = pool
        .total_lp_supply
        .checked_sub(lp_token_amount)
        .ok_or(AmmError::MathOverflow)?;
    pool.constant_product_k = (pool.token_a_reserve as u128)
        .checked_mul(pool.token_b_reserve as u128)
        .ok_or(AmmError::MathOverflow)?;

    msg!("Liquidity removed successfully");
    msg!("LP tokens burned: {}", lp_token_amount);
    msg!("Token A withdrawn: {}", token_a_amount);
    msg!("Token B withdrawn: {}", token_b_amount);

    Ok(())
}

