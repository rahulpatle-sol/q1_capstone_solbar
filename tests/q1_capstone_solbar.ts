import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Q1CapstoneSolbar } from "../target/types/q1_capstone_solbar";
import { Keypair, SystemProgram, PublicKey } from "@solana/web3.js";
import { expect } from "chai";

describe("q1_capstone_solbar", () => {
  // Provider set karo
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);

  const program = anchor.workspace.Q1CapstoneSolbar as Program<Q1CapstoneSolbar>;

  // Global State ke liye ek naya Keypair generate karo
  const globalState = Keypair.generate();
  const admin = provider.wallet;

  it("Is initialized!", async () => {
    try {
      const tx = await program.methods
        .initialize()
        .accounts({
          globalState: globalState.publicKey,
          admin: admin.publicKey,
          systemProgram: SystemProgram.programId,
        })
        .signers([globalState]) // Kyunki ye 'init' ho raha hai aur hum Keypair use kar rahe hain
        .rpc();

      console.log("Initialization Signature:", tx);

      // Verify karo ki data sahi store hua ya nahi
      const account = await program.account.globalState.fetch(globalState.publicKey);
      expect(account.admin.toBase58()).to.equal(admin.publicKey.toBase58());
      expect(account.totalGoldTokenized.toNumber()).to.equal(0);
      
    } catch (err) {
      console.error("Test failed:", err);
      throw err;
    }
  });

  it("Adds a user to whitelist", async () => {
    const userToVerify = Keypair.generate().publicKey;
    
    // PDA find karo (seeds [b"whitelist", user_pubkey] jo humne Rust mein likha tha)
    const [whitelistEntry] = PublicKey.findProgramAddressSync(
      [Buffer.from("whitelist"), userToVerify.toBuffer()],
      program.programId
    );

    const tx = await program.methods
      .addToWhitelist(userToVerify)
      .accounts({
        admin: admin.publicKey,
        whitelistEntry: whitelistEntry,
        globalState: globalState.publicKey,
        systemProgram: SystemProgram.programId,
      })
      .rpc();

    console.log("Whitelist Signature:", tx);
    
    const entry = await program.account.whitelistEntry.fetch(whitelistEntry);
    expect(entry.isActive).to.be.true;
  });
});