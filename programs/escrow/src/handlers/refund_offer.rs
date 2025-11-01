//! # Refund Offer Handler
//!
//! This module implements the logic for refunding unaccepted escrow offers.
//! Makers can refund their escrowed tokens if no taker has accepted their offer.

use super::shared_utils::transfer_tokens;
use crate::{error::ErrorCode, handlers::close_token_account, state::Offer};
use anchor_lang::prelude::*;
use anchor_spl::token_interface::{Mint, TokenAccount, TokenInterface};

/// Accounts required for refunding an escrow offer.
///
/// This struct defines the accounts needed to refund an unaccepted offer.
/// Only the original maker can initiate a refund.
#[derive(Accounts)]
pub struct RefundOffer<'info> {
    /// The Solana System Program (required for PDA creation and transfers).
    ///
    /// A Program type that wraps aroung System Program.
    pub system_program: Program<'info, System>,

    /// The Token Program used to interact with tokens that
    /// are not SOL.
    ///
    /// An Interface type that wraps around The Token Interdace allowing us
    /// to work with either the classic token program or the newer token
    /// extensions program.
    pub token_program: Interface<'info, TokenInterface>,

    /// The maker who created the offer (must be the signer)
    #[account(mut)]
    pub maker: Signer<'info>,

    /// The token mint of the escrowed tokens
    #[account(mint::token_program = token_program)]
    pub token_mint_a: InterfaceAccount<'info, Mint>,

    /// The maker's token account that will receive the refunded tokens
    #[account(
        mut,
        associated_token::mint = token_mint_a,
        associated_token::authority = maker,
        associated_token::token_program = token_program,
    )]
    pub maker_token_account_a: InterfaceAccount<'info, TokenAccount>,

    /// The offer PDA that stores the offer details.
    /// Must be owned by the maker and will be closed after refund.
    #[account(
        mut,
        close = maker,
        has_one = maker,
        seeds = [b"offer", offer_account_pda.id.to_le_bytes().as_ref()],
        bump = offer_account_pda.bump
    )]
    pub offer_account_pda: Account<'info, Offer>,

    /// The vault holding the escrowed tokens.
    /// Will be emptied and closed after refund.
    #[account(
        mut,
        associated_token::mint = token_mint_a,
        associated_token::authority = offer_account_pda,
        associated_token::token_program = token_program,
    )]
    pub vault: InterfaceAccount<'info, TokenAccount>,
}

/// Refunds an unaccepted escrow offer to the maker.
///
/// This function allows the original maker to reclaim their tokens
/// from the escrow vault if the offer has not been accepted.
/// The vault and offer accounts are closed, returning rent to the maker.
///
/// # Arguments
///
/// * `ctx` - The instruction context containing all required accounts
///
/// # Authorization
///
/// Only the original maker can refund their offer (enforced by `has_one = maker`).
///
/// # Errors
///
/// * `FailedRefundTransfer` - If vault token transfer fails
/// * `FailedRefundClosure` - If vault account closure fails
pub fn refund_offer(ctx: Context<RefundOffer>) -> Result<()> {
    // Signer seeds for PDA signing
    let offer_account_seeds = &[
        b"offer",
        &ctx.accounts.offer_account_pda.id.to_le_bytes()[..],
        &[ctx.accounts.offer_account_pda.bump],
    ];
    let signer_seeds = Some(&offer_account_seeds[..]);

    // Transfer tokens from vault back to maker
    transfer_tokens(
        &ctx.accounts.vault,
        &ctx.accounts.maker_token_account_a,
        &ctx.accounts.vault.amount,
        &ctx.accounts.token_mint_a,
        &ctx.accounts.offer_account_pda.to_account_info(),
        &ctx.accounts.token_program,
        signer_seeds,
    )
    .map_err(|_| ErrorCode::FailedRefundTransfer)?;

    // Close the vault account
    close_token_account(
        &ctx.accounts.vault,
        &ctx.accounts.maker.to_account_info(),
        &ctx.accounts.offer_account_pda.to_account_info(),
        &ctx.accounts.token_program,
        signer_seeds,
    )
    .map_err(|_| ErrorCode::FailedVaultClosure)?;

    Ok(())
}
