# solana-math-prime

BPF-optimized mathematical operations for Solana programs.

## Installation

```toml
[dependencies]
solana-math-prime = "0.1"
```

## Usage

```rust
use solana_math_prime::ops::{u128, u64, bytes};

// 128-bit checked operations
let product = u128::checked_mul(a, b)?;
let quotient = u128::checked_div(a, b)?;

// Basis points (10,000 scale)
let amount = u64::mul_bp(value, basis_points)?;

// Integer square root
let sqrt = u64::sqrt(n);

// Zero-copy byte conversions
let value = bytes::u128_from_bytes(&bytes);
let bytes = bytes::u128_to_bytes(value);
```

## Performance

Static analysis of compiled BPF bytecode shows reduced instruction counts compared to standard library implementations:

| Operation | Standard | Optimized | Note |
|-----------|----------|-----------|------|
| u128 mul | ~118 instructions | 46 instructions | Inline vs helper call |
| u128 div | ~150 instructions | 45 instructions | Power-of-2 divisors only |
| u64 mul_bp | ~80 instructions | ~56 instructions | Uses optimized u128 mul |
| u64 sqrt | ~350 instructions | ~280 instructions | Better initial guess |
| u128 bytes | ~20 instructions | ~12 instructions | Unaligned pointer read |

See [BENCHMARKS.md](BENCHMARKS.md) for detailed analysis.

## Implementation

Optimizations are implemented using:
- Direct BPF assembly via `core::arch::asm!`
- Zero-copy techniques with pointer operations  
- Algorithmic improvements (bit shifts for power-of-2 division)
- Newton's method with optimized initial guesses

All unsafe code is isolated and documented. Public APIs use checked arithmetic and return `Option` types.

## Testing

```bash
cargo test --all
cargo clippy --all-targets -- -D warnings
```

## Building for BPF

```bash
cd ultra-bench
cargo build-sbf
```

## License

MIT
