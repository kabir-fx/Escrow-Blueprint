//! # Make Offer Handler
//!
//! This module implements the logic for creating new escrow offers.
//! When a user wants to exchange tokens, they create an offer by
//! depositing their tokens into an escrow vault.

use super::shared_utils::transfer_tokens;
use crate::{error::ErrorCode, state::Offer};
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{Mint, TokenAccount, TokenInterface},
};

// Accounts required for creating an escrow offer.
///
/// This struct defines all the accounts needed to create a new offer.
#[derive(Accounts)]
#[instruction(id: u64)]
pub struct MakeOffer<'info> {
    /// The Solana System Program (required for PDA creation and transfers).
    ///
    /// A Program type that wraps aroung System Program.
    pub system_program: Program<'info, System>,

    /// The Associated Token Program - used to manage associated token accounts i.e. where a
    /// wallet holds a specific type of token.
    ///
    /// A Program type that wraps aroung Associated Token Program.
    pub associated_token_program: Program<'info, AssociatedToken>,

    /// The Token Program used to interact with tokens that
    /// are not SOL.
    ///
    /// An Interface type that wraps around The Token Interdace allowing us
    /// to work with either the classic token program or the newer token
    /// extensions program.
    pub token_program: Interface<'info, TokenInterface>,

    /// The user initiating the trade
    #[account(mut)]
    pub maker: Signer<'info>,

    /// The mint for the token 'maker' is offering to exchange
    #[account(mint::token_program = token_program)]
    pub token_mint_a: InterfaceAccount<'info, Mint>,

    /// The mint for the token 'maker' wants in exchange
    #[account(mint::token_program = token_program)]
    pub token_mint_b: InterfaceAccount<'info, Mint>,

    /// The token account that will temporarily hold the maker's
    /// 'a' tokens in its derived PDA
    #[account(
        mut,
        associated_token::mint = token_mint_a,
        associated_token::authority = maker,
        associated_token::token_program = token_program,
    )]
    pub maker_token_account_a: InterfaceAccount<'info, TokenAccount>,

    /// The token account (PDA) which will store all the offer details.
    /// Created with PDA seeds `["offer", id]` for deterministic addressing.
    #[account(
        init,
        payer = maker,
        space = Offer::INIT_SPACE + Offer::DISCRIMINATOR.len(),
        seeds = [b"offer", id.to_le_bytes().as_ref()],
        bump,
    )]
    pub offer_account_pda: Account<'info, Offer>,

    /// Token account actually storing the tokens deposited by the maker.
    /// This vault holds the escrowed tokens until the offer is taken or refunded.
    #[account(
        init,
        payer = maker,
        associated_token::mint = token_mint_a,
        associated_token::authority = offer_account_pda,
        associated_token::token_program = token_program,
    )]
    pub vault: InterfaceAccount<'info, TokenAccount>,
}

/// Creates a new escrow offer.
///
/// This function validates the offer parameters, transfers tokens from the maker
/// to the escrow vault, and initializes the offer account with the offer details.
///
/// # Arguments
///
/// * `ctx` - The instruction context containing all required accounts
/// * `id` - Unique identifier for this offer
/// * `token_a_offered_amount` - Amount of token A that will be deposited to escrow for exchange (must be > 0)
/// * `token_b_wanted_amount` - Amount of token B maker is requesting for this exchange (must be > 0)
///
/// # Errors
///
/// * `InvalidAmount` - If either amount is zero
/// * `InvalidTokenMint` - If both token mints are the same
/// * `InsufficientMakerBalance` - If maker lacks tokens for the transfer
pub fn make_offer(
    ctx: Context<MakeOffer>,
    id: u64,
    token_a_offered_amount: u64,
    token_b_wanted_amount: u64,
) -> Result<()> {
    // Validate amounts to ensure that both (wanted, required) tokens are more than 0
    require!(token_a_offered_amount > 0, ErrorCode::InvalidAmount);
    require!(token_b_wanted_amount > 0, ErrorCode::InvalidAmount);

    // Validate that the maker places offer for different tokens
    require!(
        ctx.accounts.token_mint_a.key() != ctx.accounts.token_mint_b.key(),
        ErrorCode::InvalidTokenMint
    );

    // Transfer tokens from maker to vault using CPI
    transfer_tokens(
        &ctx.accounts.maker_token_account_a,
        &ctx.accounts.vault,
        &token_a_offered_amount,
        &ctx.accounts.token_mint_a,
        &ctx.accounts.maker,
        &ctx.accounts.token_program,
        None,
    )
    .map_err(|_| ErrorCode::InsufficientMakerBalance)?;

    // Save the details of the offer to the offer account
    ctx.accounts.offer_account_pda.set_inner(Offer {
        id,
        maker: ctx.accounts.maker.key(),
        token_mint_a: ctx.accounts.token_mint_a.key(),
        token_mint_b: ctx.accounts.token_mint_b.key(),
        token_b_wanted_amount,
        bump: ctx.bumps.offer_account_pda,
    });

    Ok(())
}
