# 🚀 Quick Start Guide - Solana AMM

Get your Solana AMM up and running in 5 minutes!

---

## Prerequisites

Make sure you have these installed:

- **Rust** (1.70+)
- **Solana CLI** (1.18+)
- **Anchor** (0.30+)
- **Node.js** (18+)
- **Yarn** or **npm**

---

## Step 1: Install Dependencies

### Install Rust
```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

### Install Solana CLI
```bash
sh -c "$(curl -sSfL https://release.solana.com/stable/install)"
export PATH="$HOME/.local/share/solana/install/active_release/bin:$PATH"
```

### Install Anchor
```bash
cargo install --git https://github.com/coral-xyz/anchor avm --locked --force
avm install latest
avm use latest
```

### Install Node Dependencies
```bash
cd AMM_Project_Solana
npm install
# or
yarn install
```

---

## Step 2: Configure Solana

### Create a Keypair (if you don't have one)
```bash
solana-keygen new
```

### Set to Localnet
```bash
solana config set --url localhost
```

### Start Local Validator (in a separate terminal)
```bash
solana-test-validator
```

### Airdrop SOL for Testing
```bash
solana airdrop 10
```

---

## Step 3: Build the Program

```bash
anchor build
```

This will:
- Compile the Rust program
- Generate the IDL (Interface Definition Language)
- Create the program binary in `target/deploy/`

---

## Step 4: Run Tests

```bash
anchor test
```

This will:
- Start a local validator
- Deploy the program
- Run all tests
- Show results

Expected output:
```
  solana-amm
    ✅ Initializes the pool
    ✅ Adds initial liquidity
    ✅ Swaps token A for token B
    ✅ Removes liquidity
    ✅ Enforces slippage protection

  5 passing (10s)
```

---

## Step 5: Deploy to Devnet (Optional)

### Switch to Devnet
```bash
solana config set --url devnet
```

### Airdrop Devnet SOL
```bash
solana airdrop 2
```

### Deploy
```bash
anchor deploy --provider.cluster devnet
```

### Update Program ID

After deployment, update the program ID in:
1. `Anchor.toml` - Update `[programs.devnet]`
2. `programs/solana-amm/src/lib.rs` - Update `declare_id!(...)`

Then rebuild:
```bash
anchor build
anchor deploy --provider.cluster devnet
```

---

## Step 6: Run Deployment Script

```bash
ts-node scripts/deploy.ts
```

This will:
- Create test token mints
- Initialize a pool
- Add initial liquidity
- Display all addresses

---

## Common Commands

### Build
```bash
anchor build
```

### Test
```bash
anchor test
```

### Deploy to Localnet
```bash
anchor deploy
```

### Deploy to Devnet
```bash
anchor deploy --provider.cluster devnet
```

### Clean Build
```bash
anchor clean
anchor build
```

### Check Program ID
```bash
solana address -k target/deploy/solana_amm-keypair.json
```

---

## Troubleshooting

### "Program not deployed"
```bash
# Make sure validator is running
solana-test-validator

# In another terminal, deploy
anchor deploy
```

### "Insufficient funds"
```bash
# Airdrop more SOL
solana airdrop 10
```

### "Account already exists"
```bash
# Clean and rebuild
anchor clean
anchor build
anchor test
```

### "Program ID mismatch"
```bash
# Get the program ID
solana address -k target/deploy/solana_amm-keypair.json

# Update in lib.rs and Anchor.toml
# Then rebuild
anchor build
```

---

## Next Steps

1. ✅ **Explore the Code** - Check out `programs/solana-amm/src/`
2. ✅ **Read Technical Docs** - See `TECHNICAL.md`
3. ✅ **Modify Parameters** - Try different fees in `constants.rs`
4. ✅ **Add Features** - Implement flashloans or multi-hop swaps
5. ✅ **Build a Frontend** - Create a React UI for the AMM

---

## Useful Resources

- [Anchor Book](https://book.anchor-lang.com/)
- [Solana Cookbook](https://solanacookbook.com/)
- [SPL Token Docs](https://spl.solana.com/token)
- [Solana Program Library](https://github.com/solana-labs/solana-program-library)

---

## Need Help?

- Check `README.md` for detailed documentation
- Review `TECHNICAL.md` for architecture details
- Look at test files in `tests/` for usage examples

---

**Happy Building! 🚀**

