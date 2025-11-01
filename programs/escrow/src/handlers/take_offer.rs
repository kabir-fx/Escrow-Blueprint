//! # Take Offer Handler
//!
//! This module implements the logic for accepting existing escrow offers.
//! When a taker accepts an offer, they provide the requested tokens and
//! receive the escrowed tokens in exchange.

use super::shared_utils::transfer_tokens;
use crate::{error::ErrorCode, handlers::close_token_account, state::Offer};
use anchor_lang::prelude::*;
use anchor_spl::{
    associated_token::AssociatedToken,
    token_interface::{Mint, TokenAccount, TokenInterface},
};

/// Accounts required for accepting an escrow offer.
///
/// This struct defines all accounts needed to accept an existing offer.
/// The taker provides token B and receives token A from the escrow vault.
#[derive(Accounts)]
pub struct TakeOffer<'info> {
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

    /// The user initiating the trade (maker of the orignal offer)
    #[account(mut)]
    pub maker: SystemAccount<'info>,

    /// The user accpeting the trade
    #[account(mut)]
    pub taker: Signer<'info>,

    /// The token 'taker' is offering to exchange (same as maker's offered token)
    #[account(mint::token_program = token_program)]
    pub token_mint_a: InterfaceAccount<'info, Mint>,

    /// The token 'taker' wants in exchange (same as maker's wanted token)
    #[account(mint::token_program = token_program)]
    pub token_mint_b: InterfaceAccount<'info, Mint>,

    /// The token account that is currently holding taker's
    /// 'a' tokens (will receive tokens from vault)
    #[account(
        mut,
        associated_token::mint = token_mint_a,
        associated_token::authority = taker,
        associated_token::token_program = token_program,
    )]
    pub taker_token_account_a: InterfaceAccount<'info, TokenAccount>,

    /// The Token account that will hold the tokens (B)  obtained from the escrow's vault
    #[account(
        init_if_needed,
        payer = taker,
        associated_token::mint = token_mint_b,
        associated_token::authority = taker,
        associated_token::token_program = token_program,
    )]
    pub taker_token_account_b: InterfaceAccount<'info, TokenAccount>,

    /// The Token account that will hold the tokens (B)  obtained from the taker
    #[account(
        init_if_needed,
        payer = taker,
        associated_token::mint = token_mint_b,
        associated_token::authority = maker,
        associated_token::token_program = token_program,
    )]
    pub maker_token_account_b: InterfaceAccount<'info, TokenAccount>,

    /// The token account (PDA) which will sign and intiate
    /// the transfer. This PDA owns tha vault.
    #[account(
        mut,
        close = maker,
        has_one = maker,
        has_one = token_mint_b,
        seeds = [b"offer", offer_account_pda.id.to_le_bytes().as_ref()],
        bump,
    )]
    pub offer_account_pda: Account<'info, Offer>,

    /// Token account actually storing the tokens deposited
    /// by maker. Will be emptied and closed after successful exchange.
    #[account(
        mut,
        associated_token::mint = token_mint_a,
        associated_token::authority = offer_account_pda,
        associated_token::token_program = token_program,
    )]
    pub vault: InterfaceAccount<'info, TokenAccount>,
}

/// Accepts an existing escrow offer.
///
/// This function executes the token exchange by:
/// 1. Transferring escrowed tokens from vault to taker
/// 2. Closing the vault account
/// 3. Transferring taker's tokens to maker
/// 4. Closing the offer account
///
/// The operation is atomic - all transfers must succeed or the transaction fails.
///
/// # Arguments
///
/// * `ctx` - The instruction context containing all required accounts
///
/// # Errors
///
/// * `FailedVaultWithdrawal` - If vault token transfer fails
/// * `FailedVaultClosure` - If vault account closure fails
pub fn take_offer(ctx: Context<TakeOffer>) -> Result<()> {
    // Signer seeds for PDA signing
    let offer_account_seeds = &[
        b"offer",
        &ctx.accounts.offer_account_pda.id.to_le_bytes()[..],
        &[ctx.bumps.offer_account_pda],
    ];
    let signer_seeds = Some(&offer_account_seeds[..]);

    // Transfer escrowed tokens from vault to taker
    transfer_tokens(
        &ctx.accounts.vault,
        &ctx.accounts.taker_token_account_a,
        &ctx.accounts.vault.amount,
        &ctx.accounts.token_mint_a,
        &ctx.accounts.offer_account_pda.to_account_info(),
        &ctx.accounts.token_program,
        signer_seeds,
    )
    .map_err(|_| ErrorCode::FailedVaultWithdrawal)?;

    // Close the vault and return the rent to the maker
    close_token_account(
        &ctx.accounts.vault,
        &ctx.accounts.maker.to_account_info(),
        &ctx.accounts.offer_account_pda.to_account_info(),
        &ctx.accounts.token_program,
        signer_seeds,
    )
    .map_err(|_| ErrorCode::FailedVaultClosure)?;

    // Transfer taker's tokens to maker
    transfer_tokens(
        &ctx.accounts.taker_token_account_b,
        &ctx.accounts.maker_token_account_b,
        &ctx.accounts.offer_account_pda.token_b_wanted_amount,
        &ctx.accounts.token_mint_b,
        &ctx.accounts.taker,
        &ctx.accounts.token_program,
        None,
    )
    .map_err(|_| ErrorCode::FailedVaultWithdrawal)?;

    Ok(())
}
