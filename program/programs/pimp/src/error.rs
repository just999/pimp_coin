use anchor_lang::prelude::*;

#[error_code]
pub enum CustomError {
    #[msg("Invalid price retrieved from the oracle.")]
    InvalidPrice,
    #[msg("Below health factor.")]
    BelowMinHealthFactor,
    #[msg("Numerical overflow.")]
    NumericalOverflow,
    #[msg("The provided price data is too old.")]
    PriceDataTooOld,
    #[msg("Insufficient funds for the operation.")]
    InsufficientFunds,
    #[msg("Health factor is below the minimum required threshold.")]
    HealthFactorTooLow,
    #[msg("Unauthorized action attempted.")]
    Unauthorized,
}
