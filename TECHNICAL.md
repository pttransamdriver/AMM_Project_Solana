# Technical Documentation - Solana AMM

## Table of Contents
1. [Architecture Overview](#architecture-overview)
2. [Account Structure](#account-structure)
3. [Instruction Details](#instruction-details)
4. [Security Mechanisms](#security-mechanisms)
5. [Mathematical Formulas](#mathematical-formulas)
6. [Gas Optimization](#gas-optimization)

---

## Architecture Overview

### Solana vs Ethereum Differences

**Ethereum (EVM)**
- Contract-based storage
- Single contract holds all state
- Reentrancy is a major concern
- Gas costs per operation

**Solana (SVM)**
- Account-based storage
- State distributed across accounts
- Parallel transaction processing
- Rent-exempt accounts (one-time cost)

### Program Design

The Solana AMM uses a **modular instruction-based architecture**:

```
lib.rs (Entry Point)
    ↓
instructions/
    ├── initialize_pool.rs    → Creates new pool
    ├── add_liquidity.rs      → Adds liquidity
    ├── remove_liquidity.rs   → Removes liquidity
    └── swap.rs               → Executes swaps
    ↓
state.rs (Account Structures)
    ├── LiquidityPool         → Pool state
    └── UserTradeHistory      → Anti-wash-trading
    ↓
constants.rs (Configuration)
errors.rs (Error Types)
```

---

## Account Structure

### LiquidityPool Account (280 bytes)

```rust
pub struct LiquidityPool {
    pub authority: Pubkey,              // 32 bytes - Pool creator
    pub token_a_mint: Pubkey,           // 32 bytes - Token A mint
    pub token_b_mint: Pubkey,           // 32 bytes - Token B mint
    pub token_a_vault: Pubkey,          // 32 bytes - Token A vault
    pub token_b_vault: Pubkey,          // 32 bytes - Token B vault
    pub lp_mint: Pubkey,                // 32 bytes - LP token mint
    pub token_a_reserve: u64,           // 8 bytes  - Token A balance
    pub token_b_reserve: u64,           // 8 bytes  - Token B balance
    pub constant_product_k: u128,       // 16 bytes - K value
    pub fee_numerator: u64,             // 8 bytes  - Fee numerator
    pub fee_denominator: u64,           // 8 bytes  - Fee denominator
    pub total_lp_supply: u64,           // 8 bytes  - Total LP tokens
    pub bump: u8,                       // 1 byte   - PDA bump
    pub authority_bump: u8,             // 1 byte   - Authority bump
    pub lp_mint_bump: u8,               // 1 byte   - LP mint bump
    pub is_initialized: bool,           // 1 byte   - Init flag
    pub last_trade_slot: u64,           // 8 bytes  - Last trade slot
    pub total_fees_token_a: u64,        // 8 bytes  - Fees collected A
    pub total_fees_token_b: u64,        // 8 bytes  - Fees collected B
}
```

### PDA Seeds

**Pool PDA:**
```rust
seeds = [
    b"pool",
    token_a_mint.key().as_ref(),
    token_b_mint.key().as_ref(),
]
```

**Pool Authority PDA:**
```rust
seeds = [
    b"pool_authority",
    pool.key().as_ref(),
]
```

**LP Mint PDA:**
```rust
seeds = [
    b"lp_mint",
    pool.key().as_ref(),
]
```

---

## Instruction Details

### 1. Initialize Pool

**Purpose:** Create a new liquidity pool for a token pair

**Accounts Required:**
- `authority` (signer, mut) - Pool creator
- `token_a_mint` - Token A mint account
- `token_b_mint` - Token B mint account
- `pool` (init, mut) - Pool state account (PDA)
- `pool_authority` - Pool authority (PDA)
- `token_a_vault` (init, mut) - Token A vault
- `token_b_vault` (init, mut) - Token B vault
- `lp_mint` (init, mut) - LP token mint (PDA)
- `token_program` - SPL Token program
- `system_program` - System program
- `rent` - Rent sysvar

**Parameters:**
- `fee_numerator: u64` - Fee numerator (e.g., 997)
- `fee_denominator: u64` - Fee denominator (e.g., 1000)

**Validations:**
- Fee denominator > 0
- Fee numerator ≤ fee denominator
- Token A ≠ Token B

**State Changes:**
- Creates pool account
- Initializes all pool fields
- Sets `is_initialized = true`

---

### 2. Add Liquidity

**Purpose:** Deposit tokens and receive LP tokens

**Accounts Required:**
- `user` (signer, mut) - Liquidity provider
- `pool` (mut) - Pool state account
- `pool_authority` - Pool authority PDA
- `user_token_a` (mut) - User's token A account
- `user_token_b` (mut) - User's token B account
- `token_a_vault` (mut) - Pool's token A vault
- `token_b_vault` (mut) - Pool's token B vault
- `lp_mint` (mut) - LP token mint
- `user_lp_token` (mut) - User's LP token account
- `token_program` - SPL Token program

**Parameters:**
- `token_a_amount: u64` - Amount of token A to deposit
- `token_b_amount: u64` - Amount of token B to deposit
- `min_lp_tokens: u64` - Minimum LP tokens to receive (slippage protection)

**LP Token Calculation:**

*First deposit:*
```rust
lp_tokens = sqrt(token_a_amount * token_b_amount)
```

*Subsequent deposits:*
```rust
lp_from_a = (token_a_amount * total_lp_supply) / token_a_reserve
lp_from_b = (token_b_amount * total_lp_supply) / token_b_reserve
lp_tokens = min(lp_from_a, lp_from_b)
```

**Validations:**
- Amounts > 0
- Pool is initialized
- LP tokens ≥ min_lp_tokens (slippage protection)
- First deposit ≥ MINIMUM_LIQUIDITY (1000)

**State Changes:**
- Transfers tokens from user to vaults
- Mints LP tokens to user
- Updates reserves
- Updates constant_product_k

---

### 3. Swap

**Purpose:** Exchange one token for another

**Accounts Required:**
- `user` (signer, mut) - Trader
- `pool` (mut) - Pool state account
- `pool_authority` - Pool authority PDA
- `token_in_mint` - Input token mint
- `token_out_mint` - Output token mint
- `user_token_in` (mut) - User's input token account
- `user_token_out` (mut) - User's output token account
- `token_in_vault` (mut) - Pool's input token vault
- `token_out_vault` (mut) - Pool's output token vault
- `token_program` - SPL Token program

**Parameters:**
- `amount_in: u64` - Amount of input tokens
- `minimum_amount_out: u64` - Minimum output tokens (slippage protection)
- `deadline: i64` - Transaction deadline (Unix timestamp)

**Swap Calculation:**
```rust
amount_in_with_fee = (amount_in * fee_numerator) / fee_denominator
numerator = reserve_out * amount_in_with_fee
denominator = reserve_in + amount_in_with_fee
amount_out = numerator / denominator
```

**Validations:**
- Current time ≤ deadline
- amount_in ≥ MINIMUM_TRADE_AMOUNT (1000)
- Current slot > last_trade_slot + TRADE_COOLDOWN_SLOTS
- Reserves > 0
- amount_out ≥ minimum_amount_out
- Price impact ≤ MAX_PRICE_IMPACT_BPS (500 = 5%)

**State Changes:**
- Transfers input tokens from user to vault
- Transfers output tokens from vault to user
- Updates reserves
- Updates constant_product_k
- Updates last_trade_slot
- Tracks fees collected

---

### 4. Remove Liquidity

**Purpose:** Burn LP tokens and receive underlying tokens

**Accounts Required:**
- `user` (signer, mut) - Liquidity provider
- `pool` (mut) - Pool state account
- `pool_authority` - Pool authority PDA
- `user_token_a` (mut) - User's token A account
- `user_token_b` (mut) - User's token B account
- `token_a_vault` (mut) - Pool's token A vault
- `token_b_vault` (mut) - Pool's token B vault
- `lp_mint` (mut) - LP token mint
- `user_lp_token` (mut) - User's LP token account
- `token_program` - SPL Token program

**Parameters:**
- `lp_token_amount: u64` - Amount of LP tokens to burn
- `min_token_a: u64` - Minimum token A to receive
- `min_token_b: u64` - Minimum token B to receive

**Token Calculation:**
```rust
token_a_amount = (lp_token_amount * token_a_reserve) / total_lp_supply
token_b_amount = (lp_token_amount * token_b_reserve) / total_lp_supply
```

**Validations:**
- lp_token_amount > 0
- total_lp_supply > 0
- token_a_amount ≥ min_token_a
- token_b_amount ≥ min_token_b

**State Changes:**
- Burns LP tokens from user
- Transfers tokens from vaults to user
- Updates reserves
- Updates total_lp_supply
- Updates constant_product_k

---

## Security Mechanisms

### 1. Slippage Protection

**Problem:** Price can change between transaction submission and execution

**Solution:** Minimum output amount parameters

```rust
// In swap
require!(
    amount_out >= minimum_amount_out,
    AmmError::SlippageExceeded
);

// In add_liquidity
require!(
    lp_tokens_to_mint >= min_lp_tokens,
    AmmError::SlippageExceeded
);

// In remove_liquidity
require!(
    token_a_amount >= min_token_a && token_b_amount >= min_token_b,
    AmmError::SlippageExceeded
);
```

### 2. Deadline Enforcement

**Problem:** Stale transactions can be exploited

**Solution:** Unix timestamp deadline parameter

```rust
let clock = Clock::get()?;
require!(
    clock.unix_timestamp <= deadline,
    AmmError::DeadlineExceeded
);
```

### 3. Anti-Wash-Trading

**Problem:** Rapid back-and-forth trades to manipulate metrics

**Solution:** Multiple protections

```rust
// Minimum trade amount
require!(
    amount_in >= MINIMUM_TRADE_AMOUNT,  // 1000
    AmmError::TradeTooSmall
);

// Trade cooldown
require!(
    clock.slot > pool.last_trade_slot + TRADE_COOLDOWN_SLOTS,  // 1 slot
    AmmError::TradeCooldownActive
);
```

### 4. Price Impact Limits

**Problem:** Large trades can drain the pool

**Solution:** Maximum price impact check

```rust
let price_impact = (amount_out * 10000) / reserve_out;
require!(
    price_impact <= MAX_PRICE_IMPACT_BPS,  // 500 = 5%
    AmmError::PriceImpactTooHigh
);
```

### 5. Overflow Protection

**Problem:** Integer overflow/underflow vulnerabilities

**Solution:** Checked arithmetic operations

```rust
// All operations use checked_* methods
pool.token_a_reserve = pool
    .token_a_reserve
    .checked_add(amount_in)
    .ok_or(AmmError::MathOverflow)?;
```

### 6. PDA-based Authority

**Problem:** Private key management for pool authority

**Solution:** Program Derived Addresses (PDAs)

```rust
// Pool authority is a PDA - no private key exists
let authority_seeds = &[
    POOL_AUTHORITY_SEED,
    pool_key.as_ref(),
    &[pool.authority_bump],
];
let signer_seeds = &[&authority_seeds[..]];

// Use PDA as signer for CPI calls
token::transfer(
    CpiContext::new_with_signer(
        token_program,
        cpi_accounts,
        signer_seeds,  // PDA signs
    ),
    amount,
)?;
```

---

## Mathematical Formulas

### Constant Product Formula

**Core Invariant:**
```
x * y = k
```

Where:
- `x` = Token A reserve
- `y` = Token B reserve
- `k` = Constant product (must remain constant after fees)

### Swap Output Calculation

**With 0.3% fee (997/1000):**

```
Given:
  reserve_in = current reserve of input token
  reserve_out = current reserve of output token
  amount_in = input token amount
  fee_numerator = 997
  fee_denominator = 1000

Calculate:
  amount_in_with_fee = (amount_in * 997) / 1000
  numerator = reserve_out * amount_in_with_fee
  denominator = reserve_in + amount_in_with_fee
  amount_out = numerator / denominator
```

**Example:**
```
Reserve A: 100,000 tokens
Reserve B: 100,000 tokens
Swap 1,000 A for B

amount_in_with_fee = (1000 * 997) / 1000 = 997
numerator = 100,000 * 997 = 99,700,000
denominator = 100,000 + 997 = 100,997
amount_out = 99,700,000 / 100,997 = 987.13 B

Fee collected: 1000 - 997 = 3 A tokens
```

### LP Token Calculation

**Initial Liquidity (Geometric Mean):**
```
lp_tokens = sqrt(token_a_amount * token_b_amount)
```

**Subsequent Liquidity (Proportional):**
```
lp_from_a = (token_a_amount * total_lp_supply) / token_a_reserve
lp_from_b = (token_b_amount * total_lp_supply) / token_b_reserve
lp_tokens = min(lp_from_a, lp_from_b)
```

**Withdrawal Calculation:**
```
token_a_out = (lp_tokens * token_a_reserve) / total_lp_supply
token_b_out = (lp_tokens * token_b_reserve) / total_lp_supply
```

### Price Impact Calculation

```
price_impact_bps = (amount_out * 10000) / reserve_out

Example:
  reserve_out = 100,000
  amount_out = 5,000
  price_impact = (5000 * 10000) / 100000 = 500 bps = 5%
```

---

## Gas Optimization

### Account Size Optimization

**LiquidityPool: 280 bytes**
- Uses u64 instead of u128 where possible
- Packs bump seeds together
- Minimal padding

**Rent Calculation:**
```
Rent-exempt minimum = (account_size + 128) * rent_per_byte_year * 2
For 280 bytes ≈ 0.002 SOL (one-time cost)
```

### Compute Unit Optimization

**Strategies:**
1. **Checked Math** - Prevents overflow without extra checks
2. **PDA Caching** - Store bumps to avoid recomputation
3. **Minimal Logs** - Only essential msg! calls
4. **Efficient Constraints** - Use Anchor's constraint system

**Typical Compute Units:**
- Initialize Pool: ~50,000 CU
- Add Liquidity: ~40,000 CU
- Swap: ~35,000 CU
- Remove Liquidity: ~40,000 CU

(Max per transaction: 1,400,000 CU)

---

## Comparison with Ethereum Implementation

| Aspect | Ethereum (Solidity) | Solana (Rust/Anchor) |
|--------|---------------------|----------------------|
| **Reentrancy** | ReentrancyGuard needed | Not applicable (account model) |
| **Storage** | Contract storage slots | Separate account data |
| **Authority** | Owner address | PDA (no private key) |
| **Token Standard** | ERC-20 interface | SPL Token CPI |
| **Gas/Fees** | Variable per operation | Fixed per transaction |
| **Parallelization** | Sequential | Parallel (non-overlapping accounts) |
| **State Access** | Direct storage access | Account deserialization |
| **Upgradability** | Proxy patterns | Program upgrades (if enabled) |

---

## Best Practices Implemented

1. ✅ **Anchor Framework** - Type-safe, modern Solana development
2. ✅ **PDA-based Authority** - Secure, keyless vault management
3. ✅ **Comprehensive Validation** - All inputs validated
4. ✅ **Checked Arithmetic** - Overflow protection
5. ✅ **Slippage Protection** - User-defined minimums
6. ✅ **Deadline Enforcement** - Prevents stale transactions
7. ✅ **Anti-Wash-Trading** - Cooldowns and minimums
8. ✅ **Price Impact Limits** - Protects pool from large trades
9. ✅ **Event Logging** - msg! for important state changes
10. ✅ **Modular Design** - Separate instruction files

---

## Testing Strategy

**Unit Tests:**
- Each instruction tested independently
- Edge cases covered (zero amounts, slippage, etc.)
- Error conditions validated

**Integration Tests:**
- Full user flows (deposit → swap → withdraw)
- Multi-user scenarios
- State consistency checks

**Security Tests:**
- Slippage protection enforcement
- Deadline expiration
- Overflow attempts
- Invalid account attacks

---

## Deployment Checklist

- [ ] Build program: `anchor build`
- [ ] Run tests: `anchor test`
- [ ] Update program ID in `lib.rs` and `Anchor.toml`
- [ ] Deploy to devnet: `anchor deploy --provider.cluster devnet`
- [ ] Verify deployment
- [ ] Initialize test pool
- [ ] Test all instructions on devnet
- [ ] Security audit (for mainnet)
- [ ] Deploy to mainnet: `anchor deploy --provider.cluster mainnet`

---

**End of Technical Documentation**

