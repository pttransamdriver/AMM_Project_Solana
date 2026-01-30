use anchor_lang::prelude::*;
use anchor_spl::token::{self, Mint, Token, TokenAccount, Transfer};

use crate::constants::*;
use crate::errors::AmmError;
use crate::state::LiquidityPool;

#[derive(Accounts)]
pub struct Swap<'info> {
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

    /// Token mint being swapped in
    pub token_in_mint: Account<'info, Mint>,

    /// Token mint being swapped out
    pub token_out_mint: Account<'info, Mint>,

    /// User's input token account
    #[account(
        mut,
        constraint = user_token_in.mint == token_in_mint.key() @ AmmError::InvalidTokenMint,
    )]
    pub user_token_in: Account<'info, TokenAccount>,

    /// User's output token account
    #[account(
        mut,
        constraint = user_token_out.mint == token_out_mint.key() @ AmmError::InvalidTokenMint,
    )]
    pub user_token_out: Account<'info, TokenAccount>,

    /// Pool's input token vault
    #[account(
        mut,
        constraint = (
            (token_in_vault.key() == pool.token_a_vault && token_in_mint.key() == pool.token_a_mint) ||
            (token_in_vault.key() == pool.token_b_vault && token_in_mint.key() == pool.token_b_mint)
        ) @ AmmError::InvalidTokenMint,
    )]
    pub token_in_vault: Account<'info, TokenAccount>,

    /// Pool's output token vault
    #[account(
        mut,
        constraint = (
            (token_out_vault.key() == pool.token_a_vault && token_out_mint.key() == pool.token_a_mint) ||
            (token_out_vault.key() == pool.token_b_vault && token_out_mint.key() == pool.token_b_mint)
        ) @ AmmError::InvalidTokenMint,
    )]
    pub token_out_vault: Account<'info, TokenAccount>,

    pub token_program: Program<'info, Token>,
}

pub fn handler(
    ctx: Context<Swap>,
    amount_in: u64,
    minimum_amount_out: u64,
    deadline: i64,
) -> Result<()> {
    // Check deadline
    let clock = Clock::get()?;
    require!(clock.unix_timestamp <= deadline, AmmError::DeadlineExceeded);

    // Anti-wash-trading: minimum trade amount
    require!(amount_in >= MINIMUM_TRADE_AMOUNT, AmmError::TradeTooSmall);

    let pool = &mut ctx.accounts.pool;

    // Anti-wash-trading: trade cooldown
    require!(
        clock.slot > pool.last_trade_slot + TRADE_COOLDOWN_SLOTS,
        AmmError::TradeCooldownActive
    );

    // Determine which direction we're swapping
    let is_a_to_b = ctx.accounts.token_in_mint.key() == pool.token_a_mint;

    let (reserve_in, reserve_out) = if is_a_to_b {
        (pool.token_a_reserve, pool.token_b_reserve)
    } else {
        (pool.token_b_reserve, pool.token_a_reserve)
    };

    require!(reserve_in > 0 && reserve_out > 0, AmmError::InsufficientLiquidity);

    // Calculate output amount using constant product formula with fee
    // amount_out = (reserve_out * amount_in_with_fee) / (reserve_in + amount_in_with_fee)
    let amount_in_with_fee = (amount_in as u128)
        .checked_mul(pool.fee_numerator as u128)
        .ok_or(AmmError::MathOverflow)?
        .checked_div(pool.fee_denominator as u128)
        .ok_or(AmmError::MathOverflow)?;

    let numerator = (reserve_out as u128)
        .checked_mul(amount_in_with_fee)
        .ok_or(AmmError::MathOverflow)?;

    let denominator = (reserve_in as u128)
        .checked_add(amount_in_with_fee)
        .ok_or(AmmError::MathOverflow)?;

    let amount_out = numerator
        .checked_div(denominator)
        .ok_or(AmmError::MathOverflow)? as u64;

    // Slippage protection
    require!(
        amount_out >= minimum_amount_out,
        AmmError::SlippageExceeded
    );

    // Price impact check
    let price_impact = ((amount_out as u128)
        .checked_mul(10000)
        .ok_or(AmmError::MathOverflow)?
        .checked_div(reserve_out as u128)
        .ok_or(AmmError::MathOverflow)?) as u64;

    require!(
        price_impact <= MAX_PRICE_IMPACT_BPS,
        AmmError::PriceImpactTooHigh
    );

    // Transfer input tokens from user to vault
    let cpi_accounts_in = Transfer {
        from: ctx.accounts.user_token_in.to_account_info(),
        to: ctx.accounts.token_in_vault.to_account_info(),
        authority: ctx.accounts.user.to_account_info(),
    };
    token::transfer(
        CpiContext::new(ctx.accounts.token_program.to_account_info(), cpi_accounts_in),
        amount_in,
    )?;

    // Transfer output tokens from vault to user
    let pool_key = pool.key();
    let authority_seeds = &[
        POOL_AUTHORITY_SEED,
        pool_key.as_ref(),
        &[pool.authority_bump],
    ];
    let signer_seeds = &[&authority_seeds[..]];

    let cpi_accounts_out = Transfer {
        from: ctx.accounts.token_out_vault.to_account_info(),
        to: ctx.accounts.user_token_out.to_account_info(),
        authority: ctx.accounts.pool_authority.to_account_info(),
    };
    token::transfer(
        CpiContext::new_with_signer(
            ctx.accounts.token_program.to_account_info(),
            cpi_accounts_out,
            signer_seeds,
        ),
        amount_out,
    )?;

    // Update pool reserves
    if is_a_to_b {
        pool.token_a_reserve = pool
            .token_a_reserve
            .checked_add(amount_in)
            .ok_or(AmmError::MathOverflow)?;
        pool.token_b_reserve = pool
            .token_b_reserve
            .checked_sub(amount_out)
            .ok_or(AmmError::MathOverflow)?;

        // Track fees
        let fee_amount = amount_in
            .checked_sub((amount_in_with_fee as u64))
            .unwrap_or(0);
        pool.total_fees_token_a = pool
            .total_fees_token_a
            .checked_add(fee_amount)
            .ok_or(AmmError::MathOverflow)?;
    } else {
        pool.token_b_reserve = pool
            .token_b_reserve
            .checked_add(amount_in)
            .ok_or(AmmError::MathOverflow)?;
        pool.token_a_reserve = pool
            .token_a_reserve
            .checked_sub(amount_out)
            .ok_or(AmmError::MathOverflow)?;

        // Track fees
        let fee_amount = amount_in
            .checked_sub((amount_in_with_fee as u64))
            .unwrap_or(0);
        pool.total_fees_token_b = pool
            .total_fees_token_b
            .checked_add(fee_amount)
            .ok_or(AmmError::MathOverflow)?;
    }

    // Update constant product K
    pool.constant_product_k = (pool.token_a_reserve as u128)
        .checked_mul(pool.token_b_reserve as u128)
        .ok_or(AmmError::MathOverflow)?;

    // Update last trade slot
    pool.last_trade_slot = clock.slot;

    msg!("Swap executed successfully");
    msg!("Amount in: {}", amount_in);
    msg!("Amount out: {}", amount_out);
    msg!("Price impact: {}bps", price_impact);

    Ok(())
}

