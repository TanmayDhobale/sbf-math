//! DeFi calculation examples.

use solana_math_prime::ops::{u128, u64};

fn main() {
    println!("DeFi Calculations with Solana Math Prime\n");

    // Example 1: Token swap with slippage
    println!("=== Token Swap with Slippage ===");
    let swap_amount: u64 = 5_000_000; // 5M tokens
    let slippage_tolerance_bp: u64 = 100; // 1%

    let slippage =
        u64::mul_bp(swap_amount, slippage_tolerance_bp).expect("Slippage calculation overflow");
    let min_output = swap_amount - slippage;

    println!("Swap amount: {}", swap_amount);
    println!("Slippage (1%): {}", slippage);
    println!("Minimum output: {}", min_output);

    // Example 2: AMM Constant Product
    println!("\n=== AMM Constant Product (x * y = k) ===");
    let reserve_x: u128 = 10_000_000; // 10M tokens
    let reserve_y: u128 = 5_000_000; // 5M tokens
    let k = u128::checked_mul(reserve_x, reserve_y).expect("K calculation overflow");

    println!("Reserve X: {}", reserve_x);
    println!("Reserve Y: {}", reserve_y);
    println!("K (constant): {}", k);

    // Simulate swap: add 100k to X
    let dx: u128 = 100_000;
    let new_x = reserve_x + dx;
    let new_y = u128::checked_div(k, new_x).expect("Division failed");
    let dy = reserve_y - new_y;

    println!("\nSwap {} X tokens", dx);
    println!("New X reserve: {}", new_x);
    println!("New Y reserve: {}", new_y);
    println!("Receive {} Y tokens", dy);

    // Example 3: Trading fee calculation
    println!("\n=== Trading Fee Calculation ===");
    let trade_amount: u64 = 1_000_000;
    let fee_bp: u64 = 30; // 0.3% (typical Uniswap fee)

    let fee = u64::mul_bp(trade_amount, fee_bp).expect("Fee calculation overflow");
    let net_amount = trade_amount - fee;

    println!("Trade amount: {}", trade_amount);
    println!("Fee (0.3%): {}", fee);
    println!("Net amount: {}", net_amount);

    // Example 4: Sqrt price (Uniswap V3 style)
    println!("\n=== Sqrt Price Calculation ===");
    // In Uniswap V3, prices are stored as sqrt(price) * 2^96
    // Simplified example: if price is 100, sqrt is 10
    let price_ratio: u64 = 10000; // Price = 1.0000 in basis points
    let sqrt_price = u64::sqrt(price_ratio);

    println!("Price ratio: {}", price_ratio);
    println!("Sqrt(price): {}", sqrt_price);

    // Example 5: Yield calculation
    println!("\n=== Yield Calculation ===");
    let staked_amount: u64 = 10_000_000;
    let apy_bp: u64 = 1250; // 12.5% APY

    let annual_yield = u64::mul_bp(staked_amount, apy_bp).expect("Yield calculation overflow");

    // Daily yield (APY / 365)
    let daily_yield_bp = apy_bp / 365;
    let daily_yield = u64::mul_bp(staked_amount, daily_yield_bp).expect("Daily yield overflow");

    println!("Staked: {}", staked_amount);
    println!("APY: 12.5%");
    println!("Annual yield: {}", annual_yield);
    println!("Daily yield: {}", daily_yield);
}
