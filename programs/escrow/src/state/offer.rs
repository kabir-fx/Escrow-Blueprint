//! # Offer State
//!
//! This module defines the core data structure for escrow offers.
//! The `Offer` account stores all the necessary information about
//! a token exchange offer.

use anchor_lang::prelude::*;

/// Represents an escrow offer for token exchange.
///
/// This account is created when a user makes an offer and stores
/// the offer details, including the tokens involved, amounts,
/// and the maker's identity. The account is stored at a PDA
/// derived from `["offer", id]`.
#[account]
#[derive(InitSpace)]
pub struct Offer {
    /// Unique identifier for this offer.
    /// Used in PDA derivation and offer lookup.
    pub id: u64,

    /// The public key of the user who created this offer.
    pub maker: Pubkey,

    /// The mint address of the token being offered (token A).
    pub token_mint_a: Pubkey,

    /// The mint address of the token wanted for exchange (token B).
    pub token_mint_b: Pubkey,

    /// The amount of token B that the taker must provide
    pub token_b_wanted_amount: u64,

    /// The bump seed used in PDA derivation.
    pub bump: u8,
}
