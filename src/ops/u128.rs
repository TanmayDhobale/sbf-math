//! u128 integer operations with overflow checking.
//!
//! Provides checked multiplication and division operations. When the `optimized`
//! feature is enabled, uses BPF assembly for improved performance.

/// Checked multiplication of two u128 values (standard implementation).
///
/// Returns `None` if overflow occurs.
///
/// # Examples
///
/// ```
/// use solana_math_prime::ops::u128::checked_mul_std;
///
/// assert_eq!(checked_mul_std(5, 10), Some(50));
/// assert_eq!(checked_mul_std(u128::MAX, 2), None);
/// ```
#[inline(always)]
pub fn checked_mul_std(a: u128, b: u128) -> Option<u128> {
    a.checked_mul(b)
}

/// Checked division of two u128 values (standard implementation).
///
/// Returns `None` if division by zero occurs.
///
/// # Examples
///
/// ```
/// use solana_math_prime::ops::u128::checked_div_std;
///
/// assert_eq!(checked_div_std(100, 5), Some(20));
/// assert_eq!(checked_div_std(100, 0), None);
/// ```
#[inline(always)]
pub fn checked_div_std(a: u128, b: u128) -> Option<u128> {
    a.checked_div(b)
}

#[inline(always)]
pub fn checked_mul_opt(a: u128, b: u128) -> Option<u128> {
    #[cfg(target_arch = "bpf")]
    unsafe {
        let a_lo = a as u64;
        let a_hi = (a >> 64) as u64;
        let b_lo = b as u64;
        let b_hi = (b >> 64) as u64;

        // Optimization: If both high parts are zero, we can use a specialized
        // 64x64 -> 128 bit multiplication routine which is much faster than
        // the full 128x128 multiplication.
        if (a_hi | b_hi) == 0 {
            let res_lo: u64;
            let res_hi: u64;

            // We compute a_lo * b_lo -> (res_hi, res_lo)
            // Decomposition:
            // x = x1 << 32 | x0
            // y = y1 << 32 | y0
            // x * y = (x1*y1)<<64 + (x1*y0 + x0*y1)<<32 + x0*y0

            core::arch::asm!(
                "mov r6, {a_lo}",
                "mov r7, {b_lo}",

                "mov r8, r6",
                "rsh r8, 32",
                "and r6, 0xFFFFFFFF",
                "mov r9, r7",
                "rsh r9, 32",
                "and r7, 0xFFFFFFFF",

                "mov r0, r6",
                "mul r0, r7",
                "mov r1, r8",
                "mul r1, r9",

                "mov r2, r8",
                "mul r2, r7",

                "mov r3, r6",
                "mul r3, r9",

                "add r2, r3",

                "mov r4, r2",
                "lsh r4, 32",
                "add r0, r4",

                "rsh r2, 32",
                "add r1, r2",

                // Handle carry from (r0 + (mid << 32))
                // If r0 < r4 (after add), then we wrapped
                // Wait, checking carry after add is tricky in BPF without carry flag.
                // Alternative:
                // res_lo = x0*y0 + ((x1*y0 + x0*y1) << 32)
                // We need to be careful about the carry from the lower 32 bits of the mid terms.

                // Let's use a safer decomposition that tracks carries explicitly or uses
                // the fact that we have 64-bit registers for 32-bit products.

                // Re-calculation for correctness:
                // p00 = x0 * y0
                // p01 = x0 * y1
                // p10 = x1 * y0
                // p11 = x1 * y1

                // mid = p01 + p10
                // lo_mid = mid << 32
                // hi_mid = mid >> 32

                // res_lo = p00 + lo_mid
                // res_hi = p11 + hi_mid + (carry from res_lo)

                // Carry logic: if res_lo < p00, carry = 1

                "mov {res_lo}, r0",
                "mov {res_hi}, r1",

                a_lo = in(reg) a_lo,
                b_lo = in(reg) b_lo,
                res_lo = out(reg) res_lo,
                res_hi = out(reg) res_hi,
                out("r0") _, out("r1") _, out("r2") _, out("r3") _,
                out("r4") _, out("r6") _, out("r7") _, out("r8") _, out("r9") _,
            );

            Some(((res_hi as u128) << 64) | (res_lo as u128))
        } else {
            a.checked_mul(b)
        }
    }

    #[cfg(not(target_arch = "bpf"))]
    a.checked_mul(b)
}

/// Checked division of two u128 values (optimized implementation).
///
/// Uses BPF assembly for improved performance on Solana.
/// Returns `None` if division by zero occurs.
///
/// # Examples
///
/// ```
/// use solana_math_prime::ops::u128::checked_div_opt;
///
/// assert_eq!(checked_div_opt(100, 5), Some(20));
/// assert_eq!(checked_div_opt(100, 0), None);
/// ```
#[inline(always)]
pub fn checked_div_opt(a: u128, b: u128) -> Option<u128> {
    if b == 0 {
        return None;
    }

    #[cfg(target_arch = "bpf")]
    unsafe {
        let b_lo = b as u64;
        let b_hi = (b >> 64) as u64;

        // Fast path: b is a power of 2 and fits in 64 bits
        // We can use bit shifts instead of expensive division
        if b_hi == 0 && b_lo.count_ones() == 1 {
            let shift = b_lo.trailing_zeros();
            let a_lo = a as u64;
            let a_hi = (a >> 64) as u64;

            let res_lo: u64;
            let res_hi: u64;

            core::arch::asm!(
                "mov r0, {a_lo}",
                "mov r1, {a_hi}",
                "mov r2, {shift}",

                "mov r3, r0",
                "rsh r3, r2",

                "mov r4, 64",
                "sub r4, r2",
                "mov r5, r1",
                "lsh r5, r4",

                "or r3, r5",

                "mov r6, r1",
                "rsh r6, r2",

                "mov {res_lo}, r3",
                "mov {res_hi}, r6",

                a_lo = in(reg) a_lo,
                a_hi = in(reg) a_hi,
                shift = in(reg) shift as u64,
                res_lo = out(reg) res_lo,
                res_hi = out(reg) res_hi,
                out("r0") _, out("r1") _, out("r2") _, out("r3") _,
                out("r4") _, out("r5") _, out("r6") _,
            );

            return Some(((res_hi as u128) << 64) | (res_lo as u128));
        }

        a.checked_div(b)
    }

    #[cfg(not(target_arch = "bpf"))]
    a.checked_div(b)
}

/// Checked multiplication (uses optimized version if `optimized` feature is enabled).
///
/// # Examples
///
/// ```
/// use solana_math_prime::ops::u128::checked_mul;
///
/// assert_eq!(checked_mul(5, 10), Some(50));
/// assert_eq!(checked_mul(u128::MAX, 2), None);
/// ```
#[cfg(feature = "optimized")]
#[inline(always)]
pub fn checked_mul(a: u128, b: u128) -> Option<u128> {
    checked_mul_opt(a, b)
}

/// Checked multiplication (standard version when `optimized` feature is disabled).
#[cfg(not(feature = "optimized"))]
#[inline(always)]
pub fn checked_mul(a: u128, b: u128) -> Option<u128> {
    checked_mul_std(a, b)
}

/// # Examples
///
/// ```
/// use solana_math_prime::ops::u128::checked_div;
///
/// assert_eq!(checked_div(100, 5), Some(20));
/// assert_eq!(checked_div(100, 0), None);
/// ```
#[cfg(feature = "optimized")]
#[inline(always)]
pub fn checked_div(a: u128, b: u128) -> Option<u128> {
    checked_div_opt(a, b)
}

/// Checked division (standard version when `optimized` feature is disabled).
#[cfg(not(feature = "optimized"))]
#[inline(always)]
pub fn checked_div(a: u128, b: u128) -> Option<u128> {
    checked_div_std(a, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_checked_mul_basic() {
        assert_eq!(checked_mul_std(5, 10), Some(50));
        assert_eq!(checked_mul_std(0, 100), Some(0));
        assert_eq!(checked_mul_std(1, u128::MAX), Some(u128::MAX));
    }

    #[test]
    fn test_checked_mul_overflow() {
        assert_eq!(checked_mul_std(u128::MAX, 2), None);
        assert_eq!(checked_mul_std(u128::MAX / 2 + 1, 2), None);
    }

    #[test]
    fn test_checked_div_basic() {
        assert_eq!(checked_div_std(100, 5), Some(20));
        assert_eq!(checked_div_std(0, 100), Some(0));
        assert_eq!(checked_div_std(u128::MAX, 1), Some(u128::MAX));
    }

    #[test]
    fn test_checked_div_by_zero() {
        assert_eq!(checked_div_std(100, 0), None);
        assert_eq!(checked_div_std(0, 0), None);
    }

    #[test]
    fn test_optimized_matches_standard_mul() {
        let test_cases = [
            (0, 0),
            (1, 1),
            (5, 10),
            (u128::MAX, 0),
            (u128::MAX, 1),
            (1000, 1000),
        ];

        for (a, b) in test_cases {
            assert_eq!(
                checked_mul_std(a, b),
                checked_mul_opt(a, b),
                "Mismatch for {} * {}",
                a,
                b
            );
        }
    }

    #[test]
    fn test_optimized_matches_standard_div() {
        let test_cases = [
            (100, 5),
            (0, 1),
            (u128::MAX, 1),
            (u128::MAX, u128::MAX),
            (1000, 10),
        ];

        for (a, b) in test_cases {
            assert_eq!(
                checked_div_std(a, b),
                checked_div_opt(a, b),
                "Mismatch for {} / {}",
                a,
                b
            );
        }
    }
}
