//! Simple math operations example.

use solana_math_prime::ops::{bytes, u128, u64};

fn main() {
    println!("Solana Math Prime - Examples\n");

    // u128 operations
    println!("=== u128 Operations ===");
    let a: u128 = 1_000_000_000;
    let b: u128 = 5;

    match u128::checked_mul(a, b) {
        Some(result) => println!("{} * {} = {}", a, b, result),
        None => println!("Overflow!"),
    }

    match u128::checked_div(a, b) {
        Some(result) => println!("{} / {} = {}", a, b, result),
        None => println!("Division by zero!"),
    }

    // Basis points
    println!("\n=== Basis Points (u64) ===");
    let amount: u64 = 1_000_000;
    let bps: u64 = 250; // 2.5%

    match u64::mul_bp(amount, bps) {
        Some(result) => println!("{}  * {} bp = {} (2.5%)", amount, bps, result),
        None => println!("Overflow!"),
    }

    // Square root
    println!("\n=== Square Root ===");
    let numbers = [4, 9, 16, 100, 1000];
    for n in numbers {
        println!("sqrt({}) = {}", n, u64::sqrt(n));
    }

    // Byte conversions
    println!("\n=== Byte Conversions ===");
    let value: u128 = 123456789;
    let bytes = bytes::u128_to_bytes(value);
    let recovered = bytes::u128_from_bytes(&bytes);
    println!("Original: {}", value);
    println!("Bytes: {:?}", &bytes[0..8]);
    println!("Recovered: {}", recovered);
    println!("Match: {}", value == recovered);
}
