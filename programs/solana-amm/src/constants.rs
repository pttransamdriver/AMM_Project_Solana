use anchor_lang::prelude::*;

/// Seed for the liquidity pool PDA
pub const POOL_SEED: &[u8] = b"pool";

/// Seed for the LP token mint PDA
pub const LP_MINT_SEED: &[u8] = b"lp_mint";

/// Seed for the pool authority PDA
pub const POOL_AUTHORITY_SEED: &[u8] = b"pool_authority";

/// Minimum liquidity that must be locked in the pool (prevents division by zero)
pub const MINIMUM_LIQUIDITY: u64 = 1000;

/// Default fee: 0.3% (997/1000 after fee)
pub const DEFAULT_FEE_NUMERATOR: u64 = 997;
pub const DEFAULT_FEE_DENOMINATOR: u64 = 1000;

/// Maximum slippage tolerance (10%)
pub const MAX_SLIPPAGE_BPS: u64 = 1000;

/// Minimum trade amount to prevent dust attacks
pub const MINIMUM_TRADE_AMOUNT: u64 = 1000;

/// Trade cooldown in slots (anti-wash-trading)
pub const TRADE_COOLDOWN_SLOTS: u64 = 1;

/// Maximum price impact per trade (5%)
pub const MAX_PRICE_IMPACT_BPS: u64 = 500;

