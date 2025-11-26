//! Math operations module.
//!
//! This module provides optimized implementations of common mathematical operations.
//! Each operation has both a standard implementation and an optimized BPF assembly
//! version (enabled with the `optimized` feature).


pub mod u128;
pub mod u64;
pub mod bytes;
