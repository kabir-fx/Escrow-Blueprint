//! # Escrow Blueptrint
//!
//! A Solana smart contract that implements a secure escrow system for token-to-token exchanges.
//! This program allows users to create offers for token trades that are held in escrow
//! until another user accepts the offer, ensuring trustless exchanges.
//!
//! ## Features
//!
//! - **Make Offer**: Users can create escrow offers by depositing tokens into a vault
//! - **Take Offer**: Other users can accept offers by providing the requested tokens
//! - **Refund Offer**: Makers can refund their tokens if offers remain unaccepted
//! - **PDA-based Security**: All escrow accounts use PDAs (Program Derived Addresses) for security
//! - **Token Extensions Support**: Compatible with both classic Token Program and Token Extensions

#![allow(unexpected_cfgs)]

pub mod error;
pub mod handlers;
pub mod state;
use handlers::*;

use anchor_lang::prelude::*;
declare_id!("AJpwJAWYrFnWJuaA4aNCXgqkq5z7MsSzvXM3Xv5DamWV");

#[program]
pub mod escrow {
    use super::*;

    /// Creates a new escrow offer.
    ///
    /// This instruction allows a user (maker) to create an offer to exchange a
    /// token A (`token_mint_a`) for a different token B `token_mint_b`. The
    /// amounts for the tokens - both wanted (`token_b_wanted_amount`) and offering
    /// (`token_a_offered_amount`) are configured by the maker itself.
    /// The maker's tokens are deposited into an escrow vault until the offer is
    /// taken or refunded.
    ///
    /// # Arguments
    ///
    /// * `ctx` - The instruction context containing all required accounts
    /// * `id` - A unique identifier for this offer (used in PDA derivation)
    /// * `token_a_offered_amount` - Amount of token A the maker is offering (must be > 0)
    /// * `token_b_wanted_amount` - Amount of token B the maker wants in exchange (must be > 0)
    ///
    /// # Accounts Required
    ///
    /// * `maker` - The user creating the offer (signer, writable)
    /// * `token_mint_a` - Mint of the token being offered
    /// * `token_mint_b` - Mint of the token wanted in exchange (must be different from token_mint_a)
    /// * `maker_token_account_a` - Maker's token account for token A (writable) currently holding the tokens
    /// * `offer_account_pda` - PDA to store offer details (init, writable)
    /// * `vault` - Token account that will hold escrowed tokens (init, writable)
    /// * System programs and token programs
    ///
    /// # Errors
    ///
    /// * `InvalidAmount` - If either amount is zero
    /// * `InvalidTokenMint` - If both token mints are the same
    /// * `InsufficientMakerBalance` - If maker doesn't have enough tokens
    pub fn make_offer(
        ctx: Context<MakeOffer>,
        id: u64,
        token_a_offered_amount: u64,
        token_b_wanted_amount: u64,
    ) -> Result<()> {
        handlers::make_offer(ctx, id, token_a_offered_amount, token_b_wanted_amount)
    }

    /// Accepts an existing escrow offer.
    ///
    /// This instruction allows a user (taker) to accept an offer by providing
    /// the requested token B amount. The exchange is executed atomically:
    /// taker receives token A from vault, maker receives token B from taker.
    ///
    /// # Arguments
    ///
    /// * `ctx` - The instruction context containing all required accounts
    ///
    /// # Accounts Required
    ///
    /// * `maker` - The original offer creator (not a signer in this instruction)
    /// * `taker` - The user accepting the offer (signer, writable)
    /// * `token_mint_a` - Mint of token A (offered token by the maker)
    /// * `token_mint_b` - Mint of token B (wanted token by the maker)
    /// * `taker_token_account_a` - Takar's token A account (init_if_needed, writable)
    /// * `taker_token_account_b` - Takar's token B account (writable)
    /// * `maker_token_account_b` - Maker's token B account (init_if_needed, writable)
    /// * `offer_account_pda` - The offer PDA (writable, will be closed)
    /// * `vault` - The escrow vault holding token A (writable, will be closed)
    ///
    /// # Errors
    ///
    /// * `InsufficientTakerBalance` - If taker doesn't have enough token B
    /// * `FailedVaultWithdrawal` - If vault token transfer fails
    /// * `FailedVaultClosure` - If vault account closure fails
    pub fn take_offer(ctx: Context<TakeOffer>) -> Result<()> {
        handlers::take_offer(ctx)
    }

    /// Refunds an unaccepted escrow offer.
    ///
    /// This instruction allows the maker to refund their tokens from the escrow vault
    /// if the offer has not been accepted. The offer account and vault are closed,
    /// returning rent to the maker.
    ///
    /// # Arguments
    ///
    /// * `ctx` - The instruction context containing all required accounts
    ///
    /// # Accounts Required
    ///
    /// * `maker` - The offer creator (signer, writable)
    /// * `token_mint_a` - Mint of the escrowed token
    /// * `maker_token_account_a` - Maker's token account for token A (writable)
    /// * `offer_account_pda` - The offer PDA (writable, will be closed)
    /// * `vault` - The escrow vault (writable, will be closed)
    ///
    /// # Errors
    ///
    /// * `FailedRefundTransfer` - If vault token transfer fails
    /// * `FailedRefundClosure` - If vault account closure fails
    pub fn refund_offer(ctx: Context<RefundOffer>) -> Result<()> {
        handlers::refund_offer(ctx)
    }
}
