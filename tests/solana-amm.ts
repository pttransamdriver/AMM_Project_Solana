import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { SolanaAmm } from "../target/types/solana_amm";
import {
  createMint,
  getOrCreateAssociatedTokenAccount,
  mintTo,
  getAccount,
} from "@solana/spl-token";
import { assert } from "chai";

describe("solana-amm", () => {
  // Configure the client to use the local cluster
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.SolanaAmm as Program<SolanaAmm>;
  const payer = provider.wallet as anchor.Wallet;

  let tokenAMint: anchor.web3.PublicKey;
  let tokenBMint: anchor.web3.PublicKey;
  let userTokenA: anchor.web3.PublicKey;
  let userTokenB: anchor.web3.PublicKey;
  let userLpToken: anchor.web3.PublicKey;
  let pool: anchor.web3.PublicKey;
  let poolAuthority: anchor.web3.PublicKey;
  let tokenAVault: anchor.web3.PublicKey;
  let tokenBVault: anchor.web3.PublicKey;
  let lpMint: anchor.web3.PublicKey;

  const INITIAL_MINT_AMOUNT = 1_000_000_000_000; // 1 million tokens with 6 decimals

  before(async () => {
    // Create token mints
    tokenAMint = await createMint(
      provider.connection,
      payer.payer,
      payer.publicKey,
      null,
      6
    );

    tokenBMint = await createMint(
      provider.connection,
      payer.payer,
      payer.publicKey,
      null,
      6
    );

    console.log("Token A Mint:", tokenAMint.toString());
    console.log("Token B Mint:", tokenBMint.toString());

    // Create user token accounts
    const userTokenAAccount = await getOrCreateAssociatedTokenAccount(
      provider.connection,
      payer.payer,
      tokenAMint,
      payer.publicKey
    );
    userTokenA = userTokenAAccount.address;

    const userTokenBAccount = await getOrCreateAssociatedTokenAccount(
      provider.connection,
      payer.payer,
      tokenBMint,
      payer.publicKey
    );
    userTokenB = userTokenBAccount.address;

    // Mint tokens to user
    await mintTo(
      provider.connection,
      payer.payer,
      tokenAMint,
      userTokenA,
      payer.publicKey,
      INITIAL_MINT_AMOUNT
    );

    await mintTo(
      provider.connection,
      payer.payer,
      tokenBMint,
      userTokenB,
      payer.publicKey,
      INITIAL_MINT_AMOUNT
    );

    console.log("User Token A:", userTokenA.toString());
    console.log("User Token B:", userTokenB.toString());
  });

  it("Initializes the pool", async () => {
    // Derive PDAs
    [pool] = anchor.web3.PublicKey.findProgramAddressSync(
      [
        Buffer.from("pool"),
        tokenAMint.toBuffer(),
        tokenBMint.toBuffer(),
      ],
      program.programId
    );

    [poolAuthority] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("pool_authority"), pool.toBuffer()],
      program.programId
    );

    [lpMint] = anchor.web3.PublicKey.findProgramAddressSync(
      [Buffer.from("lp_mint"), pool.toBuffer()],
      program.programId
    );

    // Create vault accounts
    const tokenAVaultAccount = await getOrCreateAssociatedTokenAccount(
      provider.connection,
      payer.payer,
      tokenAMint,
      poolAuthority,
      true
    );
    tokenAVault = tokenAVaultAccount.address;

    const tokenBVaultAccount = await getOrCreateAssociatedTokenAccount(
      provider.connection,
      payer.payer,
      tokenBMint,
      poolAuthority,
      true
    );
    tokenBVault = tokenBVaultAccount.address;

    console.log("Pool:", pool.toString());
    console.log("Pool Authority:", poolAuthority.toString());
    console.log("LP Mint:", lpMint.toString());

    // Initialize pool with 0.3% fee (997/1000)
    const feeNumerator = new anchor.BN(997);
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

    // Verify pool state
    const poolAccount = await program.account.liquidityPool.fetch(pool);
    assert.equal(poolAccount.isInitialized, true);
    assert.equal(poolAccount.feeNumerator.toString(), "997");
    assert.equal(poolAccount.feeDenominator.toString(), "1000");
    console.log("✅ Pool initialized successfully");
  });

  it("Adds initial liquidity", async () => {
    // Create user LP token account
    const userLpTokenAccount = await getOrCreateAssociatedTokenAccount(
      provider.connection,
      payer.payer,
      lpMint,
      payer.publicKey
    );
    userLpToken = userLpTokenAccount.address;

    const tokenAAmount = new anchor.BN(100_000_000); // 100 tokens
    const tokenBAmount = new anchor.BN(100_000_000); // 100 tokens
    const minLpTokens = new anchor.BN(1000); // Minimum liquidity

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

    // Verify pool reserves
    const poolAccount = await program.account.liquidityPool.fetch(pool);
    assert.equal(poolAccount.tokenAReserve.toString(), tokenAAmount.toString());
    assert.equal(poolAccount.tokenBReserve.toString(), tokenBAmount.toString());

    // Verify LP tokens minted
    const lpTokenAccount = await getAccount(provider.connection, userLpToken);
    assert.ok(lpTokenAccount.amount > BigInt(0));
    console.log("✅ Initial liquidity added successfully");
    console.log("LP tokens minted:", lpTokenAccount.amount.toString());
  });

  it("Swaps token A for token B", async () => {
    const amountIn = new anchor.BN(1_000_000); // 1 token
    const minimumAmountOut = new anchor.BN(900_000); // Accept 10% slippage
    const deadline = new anchor.BN(Math.floor(Date.now() / 1000) + 60); // 1 minute from now

    // Get balances before swap
    const userTokenABefore = await getAccount(provider.connection, userTokenA);
    const userTokenBBefore = await getAccount(provider.connection, userTokenB);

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

    // Get balances after swap
    const userTokenAAfter = await getAccount(provider.connection, userTokenA);
    const userTokenBAfter = await getAccount(provider.connection, userTokenB);

    // Verify token A decreased
    assert.ok(userTokenAAfter.amount < userTokenABefore.amount);
    // Verify token B increased
    assert.ok(userTokenBAfter.amount > userTokenBBefore.amount);

    console.log("✅ Swap executed successfully");
    console.log("Token A spent:", (userTokenABefore.amount - userTokenAAfter.amount).toString());
    console.log("Token B received:", (userTokenBAfter.amount - userTokenBBefore.amount).toString());
  });

  it("Removes liquidity", async () => {
    // Get LP token balance
    const lpTokenAccount = await getAccount(provider.connection, userLpToken);
    const lpTokenAmount = new anchor.BN(lpTokenAccount.amount.toString()).div(new anchor.BN(2)); // Remove half
    const minTokenA = new anchor.BN(1);
    const minTokenB = new anchor.BN(1);

    // Get balances before
    const userTokenABefore = await getAccount(provider.connection, userTokenA);
    const userTokenBBefore = await getAccount(provider.connection, userTokenB);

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

    // Get balances after
    const userTokenAAfter = await getAccount(provider.connection, userTokenA);
    const userTokenBAfter = await getAccount(provider.connection, userTokenB);

    // Verify tokens increased
    assert.ok(userTokenAAfter.amount > userTokenABefore.amount);
    assert.ok(userTokenBAfter.amount > userTokenBBefore.amount);

    console.log("✅ Liquidity removed successfully");
    console.log("Token A received:", (userTokenAAfter.amount - userTokenABefore.amount).toString());
    console.log("Token B received:", (userTokenBAfter.amount - userTokenBBefore.amount).toString());
  });

  it("Enforces slippage protection", async () => {
    const amountIn = new anchor.BN(1_000_000);
    const minimumAmountOut = new anchor.BN(10_000_000_000); // Unrealistic expectation
    const deadline = new anchor.BN(Math.floor(Date.now() / 1000) + 60);

    try {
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
      assert.fail("Should have failed due to slippage");
    } catch (error) {
      assert.ok(error.toString().includes("SlippageExceeded"));
      console.log("✅ Slippage protection working correctly");
    }
  });
});


