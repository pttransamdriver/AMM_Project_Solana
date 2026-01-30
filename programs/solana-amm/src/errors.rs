use anchor_lang::prelude::*;

#[error_code]
pub enum AmmError {
    #[msg("Invalid fee parameters")]
    InvalidFee,
    
    #[msg("Slippage tolerance exceeded")]
    SlippageExceeded,
    
    #[msg("Insufficient liquidity in pool")]
    InsufficientLiquidity,
    
    #[msg("Invalid token amount")]
    InvalidAmount,
    
    #[msg("Pool is not initialized")]
    PoolNotInitialized,
    
    #[msg("Pool already initialized")]
    PoolAlreadyInitialized,
    
    #[msg("Math overflow occurred")]
    MathOverflow,
    
    #[msg("Deadline has passed")]
    DeadlineExceeded,
    
    #[msg("Trade amount too small")]
    TradeTooSmall,
    
    #[msg("Trade cooldown active")]
    TradeCooldownActive,
    
    #[msg("Price impact too high")]
    PriceImpactTooHigh,
    
    #[msg("Invalid token mint")]
    InvalidTokenMint,
    
    #[msg("Identical token addresses")]
    IdenticalTokens,
    
    #[msg("Zero liquidity")]
    ZeroLiquidity,
    
    #[msg("Insufficient output amount")]
    InsufficientOutputAmount,
    
    #[msg("Insufficient input amount")]
    InsufficientInputAmount,
    
    #[msg("Invalid constant product K")]
    InvalidK,
}

