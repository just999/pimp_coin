use crate::{Collateral, Config, CustomError, FEED_ID, MAXIMUM_AGE, PRICE_FEED_DECIMAL_ADJUSTMENT};
use anchor_lang::prelude::*;

pub fn withdraw_sol<'info>(to: &AccountInfo<'info>, amount: u64) -> Result<()> {
    **to.lamports.borrow_mut() = to
        .lamports()
        .checked_add(amount)
        .ok_or(CustomError::NumericalOverflow)?;

    Ok(())
}
