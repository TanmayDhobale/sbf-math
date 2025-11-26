# Contributing to Solana Math Prime

Thank you for your interest in contributing! This project aims to provide the most compute-efficient math operations for Solana programs.

## Development Setup

1. **Install Rust** (stable and nightly):
```bash
rustup install stable nightly
```

2. **Install Solana toolchain**:
```bash
sh -c "$(curl -sSfL https://release.solana.com/stable/install)"
```

3. **Install BPF tools**:
```bash
cargo install sbpf-linker
```

4. **Clone and test**:
```bash
git clone https://github.com/yourusername/solana-math-prime
cd solana-math-prime
cargo test
```

## Code Guidelines

### Style

- Run `cargo fmt` before committing
- Run `cargo clippy` and fix all warnings
- Add documentation comments (`///`) to all public APIs
- Keep lines under 100 characters
- Use meaningful variable names

### Testing

- **All new functions must have tests**
- Unit tests in the same file as the code
- Integration tests in `tests/`
- Ensure optimized versions match standard behavior:
  ```rust
  assert_eq!(operation_std(a, b), operation_opt(a, b));
  ```

### Benchmarking

When adding BPF optimizations:

1. Implement both `_std` and `_opt` versions
2. Add benchmark test in `benches/compute_units.rs`
3. Measure actual CU consumption with Mollusk
4. Document savings in PR description

### Performance Requirements

- **Minimum 20% CU savings** for optimized versions
- If savings < 20%, the optimization isn't worth the complexity
- Benchmark on actual BPF, not just native

## Pull Request Process

1. **Fork** the repository
2. **Create a feature branch**: `git checkout -b feature/my-optimization`
3. **Make your changes** following the guidelines above
4. **Add tests** and ensure they all pass:
   ```bash
   cargo test
   cargo test --test integration
   cargo test --benches
   ```
5. **Run quality checks**:
   ```bash
   cargo clippy -- -D warnings
   cargo fmt --check
   ```
6. **Commit with clear messages**:
   ```
   Add u256 multiplication optimization
   
   - Implement BPF assembly version of u256 mul
   - Add comprehensive tests
   - Benchmark shows 35% CU savings
   ```
7. **Open a PR** with:
   - Clear description of what you're adding
   - Benchmark results (if applicable)
   - Any breaking changes highlighted

## What to Contribute

### High Priority

- BPF assembly implementations for existing operations
- Compute unit benchmarking improvements
- Real-world DeFi integration examples
- Documentation improvements

### Welcome Additions

- u256 type and operations
- Additional fixed-point operations
- Logarithm/exponential functions
- Bug fixes
- Performance improvements

### Please Avoid

- Adding operations without benchmarks
- Optimizations with <20% CU savings
- Breaking API changes without discussion
- Unsafe code without thorough justification and review

## Questions?

- Open an [issue](https://github.com/yourusername/solana-math-prime/issues)
- Start a [discussion](https://github.com/yourusername/solana-math-prime/discussions)

## Code of Conduct

Be respectful, constructive, and collaborative. We're all here to make Solana better.

---

 ⚡
