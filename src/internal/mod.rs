
/// Logs data to Solana runtime (for benchmarking/debugging).
///
/// This is a safe wrapper around the `sol_log_data` syscall.
#[cfg(target_arch = "bpf")]
#[inline(always)]
pub fn sol_log_data(data: &[&[u8]]) {
    // Note: This is for internal use only during benchmarking
    extern "C" {
        fn sol_log_data_(data: *const u8, len: u64);
    }

    unsafe {
        sol_log_data_(data.as_ptr() as *const u8, data.len() as u64);
    }
}


#[cfg(not(target_arch = "bpf"))]
#[inline(always)]
pub fn sol_log_data(_data: &[&[u8]]) {
}
