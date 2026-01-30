# 🏦 Solana AMM - Automated Market Maker

**A production-grade Automated Market Maker (AMM) built on Solana using Anchor Framework**

[![Solana](https://img.shields.io/badge/Solana-14F195?style=for-the-badge&logo=solana&logoColor=white)](https://solana.com)
[![Anchor](https://img.shields.io/badge/Anchor-6F4FF2?style=for-the-badge&logo=anchor&logoColor=white)](https://www.anchor-lang.com/)
[![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![TypeScript](https://img.shields.io/badge/TypeScript-007ACC?style=for-the-badge&logo=typescript&logoColor=white)](https://www.typescriptlang.org/)

---

## 🎯 Project Overview

This is a **Solana-native implementation** of an Automated Market Maker (AMM) decentralized exchange, inspired by the Ethereum-based [amm-master](../amm-master) project. Built as a **proof-of-skill demonstration** for blockchain development roles.

**Purpose:** Showcase expertise in Solana development, Anchor framework, DeFi protocols, and security-first architecture.

---

## 🌟 Key Features

### Core AMM Functionality
- ✅ **Constant Product Formula** (x * y = k) - Same as Uniswap V2
- ✅ **Token Swapping** with slippage protection and deadline enforcement
- ✅ **Liquidity Provision** with LP token minting/burning
- ✅ **0.3% Trading Fee** (configurable)
- ✅ **Multi-token Support** via SPL Token standard

### Security Features
- ✅ **Slippage Protection** - Minimum output amount enforcement
- ✅ **Deadline Enforcement** - Prevents stale transactions
- ✅ **Anti-Wash-Trading** - Trade cooldown and minimum trade amounts
- ✅ **Price Impact Limits** - Maximum 5% price impact per trade
- ✅ **Overflow Protection** - Checked math operations throughout
- ✅ **PDA-based Authority** - Secure vault management

### Technical Highlights
- ✅ **Anchor Framework** - Modern Solana development
- ✅ **Program Derived Addresses (PDAs)** - Secure account management
- ✅ **Comprehensive Tests** - Full test coverage with TypeScript
- ✅ **Gas Optimized** - Efficient account structure and operations
- ✅ **Production Ready** - Deployment scripts for devnet/mainnet

---

## 📊 Comparison: Ethereum vs Solana Implementation

| Feature | Ethereum (amm-master) | Solana (this project) |
|---------|----------------------|----------------------|
| **Language** | Solidity | Rust (Anchor) |
| **Gas Model** | Per-operation gas fees | Rent-exempt accounts |
| **Account Model** | Contract storage | Account-based storage |
| **Token Standard** | ERC-20 | SPL Token |
| **Security** | ReentrancyGuard | Anchor's built-in checks |
| **Testing** | Hardhat/Ethers.js | Anchor/TypeScript |
| **Deployment** | Hardhat scripts | Anchor CLI |
| **Transaction Speed** | ~15 seconds | ~400ms |
| **Transaction Cost** | $5-50 (variable) | $0.00025 (fixed) |

---

## 🏗️ Architecture

### Program Structure

```
AMM_Project_Solana/
├── programs/
│   └── solana-amm/
│       ├── src/
│       │   ├── lib.rs              # Program entry point
│       │   ├── constants.rs        # Constants (fees, limits, seeds)
│       │   ├── errors.rs           # Custom error types
│       │   ├── state.rs            # Account structures
│       │   └── instructions/
│       │       ├── mod.rs
│       │       ├── initialize_pool.rs  # Create new pool
│       │       ├── add_liquidity.rs    # Add liquidity
│       │       ├── remove_liquidity.rs # Remove liquidity
│       │       └── swap.rs             # Token swap
│       └── Cargo.toml
├── tests/
│   └── solana-amm.ts           # Comprehensive test suite
├── scripts/
│   └── deploy.ts               # Deployment script
├── Anchor.toml                 # Anchor configuration
├── Cargo.toml                  # Workspace configuration
└── package.json                # Node dependencies
```

### Core Accounts

**LiquidityPool** - Main pool state account
- Token A/B mints and vaults
- Reserves and constant product K
- Fee configuration
- LP token mint
- Security tracking (last trade slot, fees collected)

**PDAs (Program Derived Addresses)**
- `pool` - Pool state account
- `pool_authority` - Authority for token vaults
- `lp_mint` - LP token mint

---

## 🚀 Getting Started

### Prerequisites

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Install Solana CLI
sh -c "$(curl -sSfL https://release.solana.com/stable/install)"

# Install Anchor
cargo install --git https://github.com/coral-xyz/anchor avm --locked --force
avm install latest
avm use latest

# Install Node dependencies
npm install
```

### Build

```bash
# Build the program
anchor build

# Run tests
anchor test

# Deploy to localnet
anchor deploy

# Deploy to devnet
anchor deploy --provider.cluster devnet
```

---

## 📖 Usage Examples

### Initialize a Pool

```typescript
const feeNumerator = new anchor.BN(997);  // 0.3% fee
const feeDenominator = new anchor.BN(1000);

await program.methods
  .initializePool(feeNumerator, feeDenominator)
  .accounts({
    authority: payer.publicKey,
    tokenAMint: tokenAMint,
    tokenBMint: tokenBMint,
    pool: pool,
    poolAuthority: poolAuthority,
    tokenAVault: tokenAVault,
    tokenBVault: tokenBVault,
    lpMint: lpMint,
  })
  .rpc();
```

### Add Liquidity

```typescript
const tokenAAmount = new anchor.BN(100_000_000);  // 100 tokens
const tokenBAmount = new anchor.BN(100_000_000);  // 100 tokens
const minLpTokens = new anchor.BN(1000);

await program.methods
  .addLiquidity(tokenAAmount, tokenBAmount, minLpTokens)
  .accounts({
    user: payer.publicKey,
    pool: pool,
    poolAuthority: poolAuthority,
    userTokenA: userTokenA,
    userTokenB: userTokenB,
    tokenAVault: tokenAVault,
    tokenBVault: tokenBVault,
    lpMint: lpMint,
    userLpToken: userLpToken,
  })
  .rpc();
```

### Swap Tokens

```typescript
const amountIn = new anchor.BN(1_000_000);  // 1 token
const minimumAmountOut = new anchor.BN(900_000);  // 10% slippage tolerance
const deadline = new anchor.BN(Math.floor(Date.now() / 1000) + 60);  // 1 minute

await program.methods
  .swap(amountIn, minimumAmountOut, deadline)
  .accounts({
    user: payer.publicKey,
    pool: pool,
    poolAuthority: poolAuthority,
    tokenInMint: tokenAMint,
    tokenOutMint: tokenBMint,
    userTokenIn: userTokenA,
    userTokenOut: userTokenB,
    tokenInVault: tokenAVault,
    tokenOutVault: tokenBVault,
  })
  .rpc();
```

### Remove Liquidity

```typescript
const lpTokenAmount = new anchor.BN(50_000_000);  // 50 LP tokens
const minTokenA = new anchor.BN(1);
const minTokenB = new anchor.BN(1);

await program.methods
  .removeLiquidity(lpTokenAmount, minTokenA, minTokenB)
  .accounts({
    user: payer.publicKey,
    pool: pool,
    poolAuthority: poolAuthority,
    userTokenA: userTokenA,
    userTokenB: userTokenB,
    tokenAVault: tokenAVault,
    tokenBVault: tokenBVault,
    lpMint: lpMint,
    userLpToken: userLpToken,
  })
  .rpc();
```

---

## 🔐 Security Features

### 1. Slippage Protection
Every swap and liquidity operation includes minimum output amount checks to protect against front-running and price manipulation.

### 2. Deadline Enforcement
Transactions include a deadline parameter to prevent execution of stale transactions that could be exploited.

### 3. Anti-Wash-Trading
- **Minimum Trade Amount**: 1000 tokens minimum to prevent dust attacks
- **Trade Cooldown**: 1 slot cooldown between trades
- **Price Impact Limits**: Maximum 5% price impact per trade

### 4. Overflow Protection
All mathematical operations use checked arithmetic to prevent overflow/underflow vulnerabilities.

### 5. PDA-based Security
- Pool authority is a PDA (Program Derived Address)
- No private keys needed for vault management
- Deterministic and secure account derivation

---

## 🧪 Testing

The project includes comprehensive tests covering:

- ✅ Pool initialization
- ✅ Adding liquidity (initial and subsequent)
- ✅ Token swaps (both directions)
- ✅ Removing liquidity
- ✅ Slippage protection
- ✅ Error handling

Run tests:
```bash
anchor test
```

---

## 📈 AMM Mathematics

### Constant Product Formula

The AMM uses the constant product market maker model:

```
x * y = k
```

Where:
- `x` = Token A reserve
- `y` = Token B reserve
- `k` = Constant product (must remain constant after swaps)

### Swap Calculation

```
amount_out = (reserve_out * amount_in_with_fee) / (reserve_in + amount_in_with_fee)
```

Where:
- `amount_in_with_fee = amount_in * fee_numerator / fee_denominator`
- Default fee: 0.3% (997/1000)

### LP Token Calculation

**Initial liquidity:**
```
lp_tokens = sqrt(token_a_amount * token_b_amount)
```

**Subsequent liquidity:**
```
lp_tokens = min(
  (token_a_amount * total_lp_supply) / token_a_reserve,
  (token_b_amount * total_lp_supply) / token_b_reserve
)
```

---

## 🎓 Learning Resources

### Solana Development
- [Solana Cookbook](https://solanacookbook.com/)
- [Anchor Book](https://book.anchor-lang.com/)
- [Solana Program Library](https://spl.solana.com/)

### AMM Concepts
- [Uniswap V2 Whitepaper](https://uniswap.org/whitepaper.pdf)
- [Constant Product Market Maker](https://docs.uniswap.org/protocol/V2/concepts/protocol-overview/how-uniswap-works)

---

## 🚧 Future Enhancements

Potential improvements for production deployment:

- [ ] **Flashloan Support** - Similar to Ethereum version
- [ ] **Multi-hop Swaps** - Route through multiple pools
- [ ] **Price Oracle Integration** - Pyth or Switchboard
- [ ] **Governance Token** - DAO-controlled parameters
- [ ] **Farming/Staking** - Yield farming for LP providers
- [ ] **Admin Functions** - Fee collection, emergency pause
- [ ] **Frontend UI** - React/Next.js interface
- [ ] **Analytics Dashboard** - Pool metrics and charts

---

## 📝 License

MIT License - See [LICENSE](LICENSE) file for details

---

## 👨‍💻 Author

**Tim Illguth**

This project demonstrates:
- ✅ Solana/Anchor development expertise
- ✅ DeFi protocol implementation
- ✅ Security-first development practices
- ✅ Cross-chain knowledge (Ethereum → Solana)
- ✅ Production-ready code quality

---

## 🙏 Acknowledgments

- Inspired by the Ethereum [amm-master](../amm-master) project
- Built with [Anchor Framework](https://www.anchor-lang.com/)
- Solana blockchain and SPL Token standard
- Uniswap V2 for AMM design patterns

---

## 📞 Contact

For questions or collaboration opportunities, please reach out through GitHub.

**Built with ❤️ on Solana**

