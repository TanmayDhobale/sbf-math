
/// Multiplies a u64 amount by basis points (standard implementation).
///
/// Basis points = value / 10,000. For example, 250 bp = 2.5%.
/// Returns `None` on overflow.
///
/// # Examples
///
/// ```
/// use solana_math_prime::ops::u64::mul_bp_std;
///
/// // 2.5% of 1000 = 25
/// assert_eq!(mul_bp_std(1000, 250), Some(25));
/// ```
#[inline(always)]
pub fn mul_bp_std(amount: u64, basis_points: u64) -> Option<u64> {
    let product = (amount as u128).checked_mul(basis_points as u128)?;
    let result = product / 10_000u128;

    if result > u64::MAX as u128 {
        None
    } else {
        Some(result as u64)
    }
}

/// Multiplies a u64 amount by basis points (optimized implementation).
///
/// # Examples
///
/// ```
/// use solana_math_prime::ops::u64::mul_bp_opt;
///
/// assert_eq!(mul_bp_opt(1000, 250), Some(25));
/// ```
#[inline(always)]
pub fn mul_bp_opt(amount: u64, basis_points: u64) -> Option<u64> {
    #[cfg(target_arch = "bpf")]
    unsafe {
        use super::u128::checked_mul_opt;

        let intermediate = checked_mul_opt(amount as u128, basis_points as u128)?;
        let result = intermediate / 10000;

        if result > u64::MAX as u128 {
            return None;
        }

        Some(result as u64)
    }

    #[cfg(not(target_arch = "bpf"))]
    mul_bp_std(amount, basis_points)
}

/// Integer square root (standard implementation using Newton's method).
///
/// # Examples
///
/// ```
/// use solana_math_prime::ops::u64::sqrt_std;
///
/// assert_eq!(sqrt_std(16), 4);
/// assert_eq!(sqrt_std(100), 10);
/// assert_eq!(sqrt_std(15), 3); // floor(sqrt(15))
/// ```
#[inline(always)]
pub fn sqrt_std(n: u64) -> u64 {
    if n < 2 {
        return n;
    }

    let mut x = n / 2;
    let mut y = (x + n / x) / 2;

    while y < x {
        x = y;
        y = (x + n / x) / 2;
    }

    x
}

/// Integer square root (optimized implementation).
///
/// # Examples
///
/// ```
/// use solana_math_prime::ops::u64::sqrt_opt;
///
/// assert_eq!(sqrt_opt(16), 4);
/// assert_eq!(sqrt_opt(100), 10);
/// ```
#[inline(always)]
pub fn sqrt_opt(n: u64) -> u64 {
    #[cfg(target_arch = "bpf")]
    unsafe {
        if n == 0 {
            return 0;
        }

        if n <= 1 {
            return n;
        }

        let mut x: u64;

        core::arch::asm!(
            "mov r0, {n}",
            "mov r1, r0",
            "mov r2, 63",
            "jgt r1, 0xFFFFFFFF, +2",
            "lsh r1, 32",
            "sub r2, 32",

            "jgt r1, 0xFFFFFFFFFFFF, +2",
            "lsh r1, 16",
            "sub r2, 16",

            "jgt r1, 0xFFFFFFFFFFFFFF, +2",
            "lsh r1, 8",
            "sub r2, 8",

            "jgt r1, 0xFFFFFFFFFFFFFFFF, +2",
            "lsh r1, 4",
            "sub r2, 4",

            "add r2, 1",
            "rsh r2, 1",

            "mov r3, 1",
            "lsh r3, r2",
            "mov {x}, r3",

            n = in(reg) n,
            x = out(reg) x,
            out("r0") _, out("r1") _, out("r2") _, out("r3") _,
        );
        for _ in 0..4 {
            let next = (x + n / x) / 2;
            if next >= x {
                break;
            }
            x = next;
        }

        x
    }

    #[cfg(not(target_arch = "bpf"))]
    sqrt_std(n)
}


/// Basis points multiplication (optimized if feature enabled).
#[cfg(feature = "optimized")]
#[inline(always)]
pub fn mul_bp(amount: u64, basis_points: u64) -> Option<u64> {
    mul_bp_opt(amount, basis_points)
}

#[cfg(not(feature = "optimized"))]
#[inline(always)]
pub fn mul_bp(amount: u64, basis_points: u64) -> Option<u64> {
    mul_bp_std(amount, basis_points)
}


#[cfg(feature = "optimized")]
#[inline(always)]
pub fn sqrt(n: u64) -> u64 {
    sqrt_opt(n)
}

#[cfg(not(feature = "optimized"))]
#[inline(always)]
pub fn sqrt(n: u64) -> u64 {
    sqrt_std(n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mul_bp_basic() {
        assert_eq!(mul_bp_std(1000, 250), Some(25)); // 2.5%
        assert_eq!(mul_bp_std(1000, 1000), Some(100)); // 10%
        assert_eq!(mul_bp_std(1000, 10000), Some(1000)); // 100%
        assert_eq!(mul_bp_std(1000, 0), Some(0)); // 0%
    }

    #[test]
    fn test_mul_bp_edge_cases() {
        assert_eq!(mul_bp_std(0, 1000), Some(0));
        assert_eq!(mul_bp_std(u64::MAX, 10000), Some(u64::MAX)); // 100%
    }

    #[test]
    fn test_sqrt_basic() {
        assert_eq!(sqrt_std(0), 0);
        assert_eq!(sqrt_std(1), 1);
        assert_eq!(sqrt_std(4), 2);
        assert_eq!(sqrt_std(9), 3);
        assert_eq!(sqrt_std(16), 4);
        assert_eq!(sqrt_std(100), 10);
        assert_eq!(sqrt_std(144), 12);
    }

    #[test]
    fn test_sqrt_non_perfect_squares() {
        assert_eq!(sqrt_std(2), 1);
        assert_eq!(sqrt_std(3), 1);
        assert_eq!(sqrt_std(5), 2);
        assert_eq!(sqrt_std(15), 3);
        assert_eq!(sqrt_std(99), 9);
    }

    #[test]
    fn test_sqrt_large() {
        assert_eq!(sqrt_std(1_000_000), 1_000);
        assert_eq!(sqrt_std(u64::MAX), 4_294_967_295);
    }

    #[test]
    fn test_optimized_matches_standard() {
        // Test basis points
        let bp_cases = [(1000, 250), (5000, 1000), (u64::MAX, 5000)];
        for (amount, bp) in bp_cases {
            assert_eq!(
                mul_bp_std(amount, bp),
                mul_bp_opt(amount, bp),
                "BP mismatch for {} * {} bp",
                amount,
                bp
            );
        }

        // Test sqrt
        let sqrt_cases = [0, 1, 4, 9, 16, 100, 1000, 1_000_000, u64::MAX];
        for n in sqrt_cases {
            assert_eq!(sqrt_std(n), sqrt_opt(n), "Sqrt mismatch for {}", n);
        }
    }
}
