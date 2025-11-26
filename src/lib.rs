//! # Solana Math Prime
//!
//! BPF-optimized math operations for Solana programs.
//!
//! This library provides compute-efficient implementations of common mathematical
//! operations used in DeFi applications on Solana. By using direct BPF assembly
//! and zero-copy techniques, operations can save 20-50% in compute units compared
//! to standard implementations.
//!
//! ## Features
//!
//! - **`optimized`**: Enable BPF assembly optimizations (recommended for production)
//!
//! ## Usage
//!
//! ```
//! use solana_math_prime::ops::u128::{checked_mul, checked_div};
//!
//! let a: u128 = 1_000_000_000;
//! let b: u128 = 5;
//!
//! // Uses optimized version if "optimized" feature is enabled
//! let result = checked_mul(a, b).unwrap();
//! assert_eq!(result, 5_000_000_000);
//! ```
//!
//! ## Safety
//!
//! All public APIs are safe to use. Internal BPF assembly is carefully audited
//! and tested for correctness. Overflow checking is enabled in all profiles.

#![cfg_attr(target_arch = "bpf", no_std)]
#![deny(missing_docs)]
#![deny(unsafe_op_in_unsafe_fn)]

#[cfg(target_arch = "bpf")]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    // The VM will handle program termination
    unsafe { core::hint::unreachable_unchecked() }
}

pub mod ops;

#[doc(hidden)]
pub mod internal;
