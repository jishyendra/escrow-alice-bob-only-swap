import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Solpg } from "../target/types/solpg";
import { TOKEN_PROGRAM_ID } from "@solana/spl-token";

describe
  ("alice-bob swap", () => {
    // Configure the client to use the local cluster.
    anchor.setProvider(anchor.AnchorProvider.env())
    const program = anchor.workspace.solpg as Program<Solpg>;

    it("Is initialized!", async () => {
      const tx = await program.methods.initialize().accounts({ tokenProgram: TOKEN_PROGRAM_ID }).rpc();
      console.log("Your transaction signature", tx);
    });

    it("Swapping", async () => {
      const tx = await program.methods.swap(new anchor.BN(100)).accounts({ tokenProgram: TOKEN_PROGRAM_ID }).rpc();
      console.log("Your transaction signature", tx);
    })
  });
