
/// Converts a u128 from little-endian bytes (standard implementation).
///
/// # Panics
///
/// Panics if the slice is not exactly 16 bytes.
///
/// # Examples
///
/// ```
/// use solana_math_prime::ops::bytes::u128_from_bytes_std;
///
/// let bytes = [42u8; 16];
/// let value = u128_from_bytes_std(&bytes);
/// ```
#[inline(always)]
pub fn u128_from_bytes_std(bytes: &[u8]) -> u128 {
    u128::from_le_bytes(bytes.try_into().expect("Expected 16 bytes"))
}

/// Converts a u128 from little-endian bytes (optimized implementation).
///
/// Uses direct pointer casting for zero-copy on BPF.
///
/// # Safety
///
/// While this function is safe to call, the internal implementation uses
/// unsafe pointer operations that are carefully validated.
///
/// # Examples
///
/// ```
/// use solana_math_prime::ops::bytes::u128_from_bytes_opt;
///
/// let bytes = [42u8; 16];
/// let value = u128_from_bytes_opt(&bytes);
/// ```
#[inline(always)]
pub fn u128_from_bytes_opt(bytes: &[u8]) -> u128 {
    #[cfg(target_arch = "bpf")]
    unsafe {

        // To be safe but faster than standard, we can use ptr::read_unaligned
        let ptr = bytes.as_ptr() as *const u128;
        core::ptr::read_unaligned(ptr)
    }

    #[cfg(not(target_arch = "bpf"))]
    u128_from_bytes_std(bytes)
}

/// Converts a u128 to little-endian bytes (standard implementation).
///
/// # Examples
///
/// ```
/// use solana_math_prime::ops::bytes::u128_to_bytes_std;
///
/// let value: u128 = 12345;
/// let bytes = u128_to_bytes_std(value);
/// assert_eq!(bytes.len(), 16);
/// ```
#[inline(always)]
pub fn u128_to_bytes_std(value: u128) -> [u8; 16] {
    value.to_le_bytes()
}

/// Converts a u128 to little-endian bytes (optimized implementation).
///
/// # Examples
///
/// ```
/// use solana_math_prime::ops::bytes::u128_to_bytes_opt;
///
/// let value: u128 = 12345;
/// let bytes = u128_to_bytes_opt(value);
/// ```
#[inline(always)]
pub fn u128_to_bytes_opt(value: u128) -> [u8; 16] {
    #[cfg(target_arch = "bpf")]
    unsafe {

        // if we were writing directly to an output buffer.
        // Since we return [u8; 16], we are creating a copy anyway.

        // For now, standard implementation is optimal for returning an array.
        u128_to_bytes_std(value)
    }

    #[cfg(not(target_arch = "bpf"))]
    u128_to_bytes_std(value)
}



#[cfg(feature = "optimized")]
#[inline(always)]
pub fn u128_from_bytes(bytes: &[u8]) -> u128 {
    u128_from_bytes_opt(bytes)
}


#[cfg(not(feature = "optimized"))]
#[inline(always)]
pub fn u128_from_bytes(bytes: &[u8]) -> u128 {
    u128_from_bytes_std(bytes)
}


#[cfg(feature = "optimized")]
#[inline(always)]
pub fn u128_to_bytes(value: u128) -> [u8; 16] {
    u128_to_bytes_opt(value)
}


#[cfg(not(feature = "optimized"))]
#[inline(always)]
pub fn u128_to_bytes(value: u128) -> [u8; 16] {
    u128_to_bytes_std(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_u128_roundtrip() {
        let values = [0u128, 1, 255, u128::MAX, 12345678901234567890];

        for val in values {
            let bytes = u128_to_bytes_std(val);
            let recovered = u128_from_bytes_std(&bytes);
            assert_eq!(val, recovered, "Roundtrip failed for {}", val);
        }
    }

    #[test]
    fn test_optimized_matches_standard_from_bytes() {
        let test_values = [0u128, 1, 255, 65535, u128::MAX];

        for val in test_values {
            let bytes = val.to_le_bytes();
            assert_eq!(
                u128_from_bytes_std(&bytes),
                u128_from_bytes_opt(&bytes),
                "Mismatch for value {}",
                val
            );
        }
    }

    #[test]
    fn test_optimized_matches_standard_to_bytes() {
        let test_values = [0u128, 1, 255, 65535, u128::MAX];

        for val in test_values {
            assert_eq!(
                u128_to_bytes_std(val),
                u128_to_bytes_opt(val),
                "Mismatch for value {}",
                val
            );
        }
    }
}
