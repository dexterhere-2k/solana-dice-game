use anchor_lang::prelude::*;

#[error_code]
pub enum DiceError {

    #[msg("Bump error")]
    BumpError,

    #[msg("Overflow")]
    Overflow,

    #[msg("Minimum bet is 0.01 Sol")]
    MinimumBet,

    #[msg("Maximum bet exceeded")]
    MaximumBet,

    #[msg("Minimum roll is 2")]
    MinimumRoll,

    #[msg("Maximum roll is 96")]
    MaximumRoll,

    #[msg("Timeout yet not reached")]
    TimeoutNotReached,

    #[msg("Introspected instruction must target this program")]
    InvalidIntrospectedProgram,

    #[msg("Introspected instruction is not a SubmitRoll instruction")]
    InvalidIntrospectedInstruction,

    #[msg("SubmitRoll instruction must be signed by the house")]
    InvalidRollSigner,

    #[msg("SubmitRoll instruction does not reference this bet")]
    BetMismatch,

    #[msg("Roll value must be between 1 and 100")]
    InvalidRollValue,

    #[msg("Ed25519 instruction header is malformed")]
    Ed25519Header,

    #[msg("Ed25519 signature does not match")]
    Ed25519Signature,

    #[msg("Ed25519 signature instruction index must be 0xFFFF")]
    Ed25519SignatureMustBeOne,

    #[msg("Ed25519 message does not match expected payload")]
    Ed25519Message,

    #[msg("Ed25519 public key does not match house")]
    Ed25519Pubkey,

    #[msg("Ed25519 program id missing from instructions sysvar")]
    Ed25519Program,

    #[msg("Ed25519 instruction must not have accounts")]
    Ed25519Accounts,

    #[msg("Ed25519 data length is invalid")]
    Ed25519DataLength,
}
