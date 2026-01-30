import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { SolanaAmm } from "../target/types/solana_amm";
import {
  createMint,
  getOrCreateAssociatedTokenAccount,
  mintTo,
} from "@solana/spl-token";

/**
 * Deployment script for Solana AMM
 * 
 * This script:
 * 1. Creates test token mints (or uses existing ones)
 * 2. Initializes the AMM pool
 * 3. Adds initial liquidity
 * 
 * Usage:
 *   ts-node scripts/deploy.ts
 */

async function main() {
  // Configure the client
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.SolanaAmm as Program<SolanaAmm>;
  const payer = provider.wallet as anchor.Wallet;

  console.log("🚀 Starting Solana AMM deployment...");
  console.log("Program ID:", program.programId.toString());
  console.log("Payer:", payer.publicKey.toString());

  // Step 1: Create token mints (for testing)
  console.log("\n📝 Creating token mints...");
  
  const tokenAMint = await createMint(
    provider.connection,
    payer.payer,
    payer.publicKey,
    null,
    6 // 6 decimals
  );
  console.log("Token A Mint:", tokenAMint.toString());

  const tokenBMint = await createMint(
    provider.connection,
    payer.payer,
    payer.publicKey,
    null,
    6 // 6 decimals
  );
  console.log("Token B Mint:", tokenBMint.toString());

  // Step 2: Derive PDAs
  console.log("\n🔑 Deriving PDAs...");
  
  const [pool] = anchor.web3.PublicKey.findProgramAddressSync(
    [
      Buffer.from("pool"),
      tokenAMint.toBuffer(),
      tokenBMint.toBuffer(),
    ],
    program.programId
  );
  console.log("Pool:", pool.toString());

  const [poolAuthority] = anchor.web3.PublicKey.findProgramAddressSync(
    [Buffer.from("pool_authority"), pool.toBuffer()],
    program.programId
  );
  console.log("Pool Authority:", poolAuthority.toString());

  const [lpMint] = anchor.web3.PublicKey.findProgramAddressSync(
    [Buffer.from("lp_mint"), pool.toBuffer()],
    program.programId
  );
  console.log("LP Mint:", lpMint.toString());

  // Step 3: Create vault accounts
  console.log("\n💰 Creating vault accounts...");
  
  const tokenAVaultAccount = await getOrCreateAssociatedTokenAccount(
    provider.connection,
    payer.payer,
    tokenAMint,
    poolAuthority,
    true
  );
  const tokenAVault = tokenAVaultAccount.address;
  console.log("Token A Vault:", tokenAVault.toString());

  const tokenBVaultAccount = await getOrCreateAssociatedTokenAccount(
    provider.connection,
    payer.payer,
    tokenBMint,
    poolAuthority,
    true
  );
  const tokenBVault = tokenBVaultAccount.address;
  console.log("Token B Vault:", tokenBVault.toString());

  // Step 4: Initialize pool
  console.log("\n🏊 Initializing pool...");
  
  const feeNumerator = new anchor.BN(997); // 0.3% fee
  const feeDenominator = new anchor.BN(1000);

  try {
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
    console.log("✅ Pool initialized successfully");
  } catch (error) {
    console.error("❌ Failed to initialize pool:", error);
    throw error;
  }

  // Step 5: Create user token accounts and mint tokens
  console.log("\n💵 Setting up user accounts...");
  
  const userTokenA = await getOrCreateAssociatedTokenAccount(
    provider.connection,
    payer.payer,
    tokenAMint,
    payer.publicKey
  );

  const userTokenB = await getOrCreateAssociatedTokenAccount(
    provider.connection,
    payer.payer,
    tokenBMint,
    payer.publicKey
  );

  const userLpToken = await getOrCreateAssociatedTokenAccount(
    provider.connection,
    payer.payer,
    lpMint,
    payer.publicKey
  );

  // Mint initial tokens to user
  const mintAmount = 1_000_000_000_000; // 1 million tokens
  await mintTo(
    provider.connection,
    payer.payer,
    tokenAMint,
    userTokenA.address,
    payer.publicKey,
    mintAmount
  );

  await mintTo(
    provider.connection,
    payer.payer,
    tokenBMint,
    userTokenB.address,
    payer.publicKey,
    mintAmount
  );
  console.log("✅ User accounts funded");

  // Step 6: Add initial liquidity
  console.log("\n💧 Adding initial liquidity...");

  const tokenAAmount = new anchor.BN(100_000_000); // 100 tokens
  const tokenBAmount = new anchor.BN(100_000_000); // 100 tokens
  const minLpTokens = new anchor.BN(1000);

  try {
    await program.methods
      .addLiquidity(tokenAAmount, tokenBAmount, minLpTokens)
      .accounts({
        user: payer.publicKey,
        pool: pool,
        poolAuthority: poolAuthority,
        userTokenA: userTokenA.address,
        userTokenB: userTokenB.address,
        tokenAVault: tokenAVault,
        tokenBVault: tokenBVault,
        lpMint: lpMint,
        userLpToken: userLpToken.address,
      })
      .rpc();
    console.log("✅ Initial liquidity added");
  } catch (error) {
    console.error("❌ Failed to add liquidity:", error);
    throw error;
  }

  // Summary
  console.log("\n🎉 Deployment complete!");
  console.log("\n📋 Summary:");
  console.log("═══════════════════════════════════════════════════════");
  console.log("Program ID:      ", program.programId.toString());
  console.log("Pool:            ", pool.toString());
  console.log("Token A Mint:    ", tokenAMint.toString());
  console.log("Token B Mint:    ", tokenBMint.toString());
  console.log("LP Mint:         ", lpMint.toString());
  console.log("Fee:             ", "0.3% (997/1000)");
  console.log("Initial Liquidity:");
  console.log("  Token A:       ", tokenAAmount.toString());
  console.log("  Token B:       ", tokenBAmount.toString());
  console.log("═══════════════════════════════════════════════════════");
}

main()
  .then(() => {
    console.log("\n✅ Script completed successfully");
    process.exit(0);
  })
  .catch((error) => {
    console.error("\n❌ Script failed:", error);
    process.exit(1);
  });


