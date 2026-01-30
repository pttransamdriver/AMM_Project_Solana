use anchor_lang::prelude::*;

/// Liquidity Pool state account
#[account]
pub struct LiquidityPool {
    /// Authority that can manage the pool
    pub authority: Pubkey,
    
    /// Token A mint
    pub token_a_mint: Pubkey,
    
    /// Token B mint
    pub token_b_mint: Pubkey,
    
    /// Token A vault account
    pub token_a_vault: Pubkey,
    
    /// Token B vault account
    pub token_b_vault: Pubkey,
    
    /// LP token mint
    pub lp_mint: Pubkey,
    
    /// Token A reserve amount
    pub token_a_reserve: u64,
    
    /// Token B reserve amount
    pub token_b_reserve: u64,
    
    /// Constant product K (token_a_reserve * token_b_reserve)
    pub constant_product_k: u128,
    
    /// Fee numerator (e.g., 997 for 0.3% fee)
    pub fee_numerator: u64,
    
    /// Fee denominator (e.g., 1000)
    pub fee_denominator: u64,
    
    /// Total LP tokens minted
    pub total_lp_supply: u64,
    
    /// Bump seed for PDA
    pub bump: u8,
    
    /// Pool authority bump
    pub authority_bump: u8,
    
    /// LP mint bump
    pub lp_mint_bump: u8,
    
    /// Is pool initialized
    pub is_initialized: bool,
    
    /// Last trade slot (for cooldown)
    pub last_trade_slot: u64,
    
    /// Total fees collected in token A
    pub total_fees_token_a: u64,
    
    /// Total fees collected in token B
    pub total_fees_token_b: u64,
}

impl LiquidityPool {
    pub const LEN: usize = 8 + // discriminator
        32 + // authority
        32 + // token_a_mint
        32 + // token_b_mint
        32 + // token_a_vault
        32 + // token_b_vault
        32 + // lp_mint
        8 +  // token_a_reserve
        8 +  // token_b_reserve
        16 + // constant_product_k
        8 +  // fee_numerator
        8 +  // fee_denominator
        8 +  // total_lp_supply
        1 +  // bump
        1 +  // authority_bump
        1 +  // lp_mint_bump
        1 +  // is_initialized
        8 +  // last_trade_slot
        8 +  // total_fees_token_a
        8;   // total_fees_token_b
}

/// User trade history for anti-wash-trading
#[account]
pub struct UserTradeHistory {
    /// User's public key
    pub user: Pubkey,
    
    /// Last trade slot
    pub last_trade_slot: u64,
    
    /// Total volume traded
    pub total_volume: u64,
    
    /// Trade count
    pub trade_count: u64,
    
    /// Bump seed
    pub bump: u8,
}

impl UserTradeHistory {
    pub const LEN: usize = 8 + // discriminator
        32 + // user
        8 +  // last_trade_slot
        8 +  // total_volume
        8 +  // trade_count
        1;   // bump
}

