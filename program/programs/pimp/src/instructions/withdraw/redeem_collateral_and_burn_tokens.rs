use anchor_lang::{prelude::*, solana_program::native_token::LAMPORTS_PER_SOL};
use anchor_spl::{
    token_2022::{mint_to, MintTo, Token2022},
    token_interface::{Mint, TokenAccount},
};
use pyth_solana_receiver_sdk::price_update::PriceUpdateV2;

use crate::{Collateral, Config, SEED_COLLATERAL_ACCOUNT, SEED_CONFIG_ACCOUNT};

#[derive(Accounts)]
pub struct RedeemCollateralAndBurnTokens<'info> {
    #[account(mut)]
    pub depositor: Signer<'info>,

    pub price_update: Account<'info, PriceUpdateV2>,
    #[account(
      seeds = [SEED_CONFIG_ACCOUNT],
      bump = config_account.bump,
      has_one = mint_account,
  )]
    pub config_account: Account<'info, Config>,

    // #[account(mut)]
    // pub mint_account: InterfaceAccount<'info, Mint>,
    #[account(
      mut,
      seeds = [SEED_COLLATERAL_ACCOUNT, depositor.key().as_ref()],
      bump = collateral_account.bump,
      has_one = sol_account,
      has_one = token_account,
      // constraint = collateral_account.amount_minted >= amount_to_burn @ ErrorCode::InsufficientMintedAmount,
  )]
    pub collateral_account: Account<'info, Collateral>,

    #[account(mut)]
    pub sol_account: SystemAccount<'info>,

    #[account(mut)]
    pub mint_account: InterfaceAccount<'info, Mint>,

    #[account(mut)]
    pub token_account: InterfaceAccount<'info, TokenAccount>,
    pub system_program: Program<'info, System>,
    pub token_program: Program<'info, Token2022>,
    // #[account(
    //   mut,
    //   seeds = [SEED_SOL_ACCOUNT, depositor.key().as_ref()],
    //   bump,
    // )]
    // pub sol_account: SystemAccount<'info>,

    // #[account(
    //   mut,
    //   associated_token::mint = mint_account,
    //   associated_token::authority = depositor,
    //   associated_token::token_program = token_program,
    // )]
    // pub token_account: InterfaceAccount<'info, TokenAccount>,

    // pub token_program: Program<'info, Token2022>,
    // pub associated_token_program: Program<'info, AssociatedToken>,
    // pub system_program: Program<'info, System>,
}
