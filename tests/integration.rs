//! Integration tests for correctness verification.

use solana_math_prime::ops::{bytes, u128, u64};

#[test]
fn test_defi_slippage_calculation() {
    // Example: Calculate 0.5% slippage on a swap
    let swap_amount: u64 = 1_000_000; // 1M tokens
    let slippage_bp: u64 = 50; // 0.5%

    let slippage_amount = u64::mul_bp(swap_amount, slippage_bp).unwrap();
    let min_output = swap_amount - slippage_amount;

    assert_eq!(slippage_amount, 5_000); // 0.5% of 1M = 5k
    assert_eq!(min_output, 995_000);
}

#[test]
fn test_amm_constant_product() {
    // Simple constant product AMM: x * y = k
    // If we have reserves of 1M and 1M, k = 1T
    let reserve_x: u128 = 1_000_000;
    let reserve_y: u128 = 1_000_000;
    let k = u128::checked_mul(reserve_x, reserve_y).unwrap();

    assert_eq!(k, 1_000_000_000_000);

    // Swap 1000 tokens, calculate new reserves
    let dx: u128 = 1_000;
    let new_x = reserve_x + dx;
    let new_y = u128::checked_div(k, new_x).unwrap();

    assert_eq!(new_x, 1_001_000);
    assert_eq!(new_y, 999_000); // approximately
}

#[test]
fn test_sqrt_price_calculation() {
    // Uniswap V3 style sqrt price
    // If price = 100, sqrt(price) = 10
    let price_squared: u64 = 100;
    let sqrt_price = u64::sqrt(price_squared);

    assert_eq!(sqrt_price, 10);

    // Large numbers
    let large_price_squared: u64 = 1_000_000;
    assert_eq!(u64::sqrt(large_price_squared), 1_000);
}

#[test]
fn test_token_amount_conversions() {
    // Convert between different decimal representations
    let amount: u128 = 1_000_000_000_000; // 1M tokens with 6 decimals

    // Convert to bytes for account storage
    let bytes = bytes::u128_to_bytes(amount);
    assert_eq!(bytes.len(), 16);

    // Convert back
    let recovered = bytes::u128_from_bytes(&bytes);
    assert_eq!(recovered, amount);
}

#[test]
fn test_compound_interest_approximation() {
    // Simple interest calculation using basis points
    let principal: u64 = 1_000_000;
    let annual_rate_bp: u64 = 500; // 5%

    let interest = u64::mul_bp(principal, annual_rate_bp).unwrap();
    assert_eq!(interest, 50_000); // 5% of 1M
}
