//! Modified ultra-bench to support instruction-based invocation
//! This allows the runtime benchmark to invoke specific functions

#![no_std]
#![no_main]

use core::panic::PanicInfo;

#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

// Test values (same for both functions)
const TEST_A: u128 = 1_000_000_000;
const TEST_B: u128 = 123_456;

// Standard u128 multiplication
#[inline(never)]
#[no_mangle]
pub fn mul_std(a: u128, b: u128) -> u128 {
    a.wrapping_mul(b)
}

// Optimized u128 multiplication with BPF assembly
#[inline(never)]
#[no_mangle]
pub fn mul_opt(a: u128, b: u128) -> u128 {
    #[cfg(target_arch = "bpf")]
    unsafe {
        let a_lo = a as u64;
        let a_hi = (a >> 64) as u64;
        let b_lo = b as u64;
        let b_hi = (b >> 64) as u64;

        if (a_hi | b_hi) == 0 {
            let res_lo: u64;
            let res_hi: u64;
            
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
                "mov {res_lo}, r0",
                "mov {res_hi}, r1",
                a_lo = in(reg) a_lo,
                b_lo = in(reg) b_lo,
                res_lo = out(reg) res_lo,
                res_hi = out(reg) res_hi,
                out("r0") _, out("r1") _, out("r2") _, out("r3") _,
                out("r4") _, out("r6") _, out("r7") _, out("r8") _, out("r9") _,
            );
            
            ((res_hi as u128) << 64) | (res_lo as u128)
        } else {
            a.wrapping_mul(b)
        }
    }

    #[cfg(not(target_arch = "bpf"))]
    a.wrapping_mul(b)
}

// Entrypoint that dispatches to correct function based on instruction data
#[no_mangle]
pub unsafe extern "C" fn entrypoint(input: *mut u8) -> u64 {
    // Parse instruction data (first byte is operation ID)
    let instruction_data = if !input.is_null() {
        // Skip 8 bytes for account data, read next bytes for instruction
        let len = core::ptr::read(input as *const u64) as usize;
        if len > 0 {
            core::slice::from_raw_parts(input.add(8), len.min(10))
        } else {
            &[0u8] as &[u8]
        }
    } else {
        &[0u8] as &[u8]
    };
    
    let operation_id = if instruction_data.len() > 0 {
        instruction_data[0]
    } else {
        0
    };
    
    // Do multiple iterations to make the work measurable
    // Use volatile to prevent optimization
    let iterations = 100;
    let mut result: u128 = 0;
    
    match operation_id {
        0 => {
            // Invoke mul_std multiple times
            for i in 0..iterations {
                let a = TEST_A.wrapping_add(i as u128);
                let b = TEST_B;
                result = result.wrapping_add(mul_std(a, b));
            }
        },
        1 => {
            // Invoke mul_opt multiple times
            for i in 0..iterations {
                let a = TEST_A.wrapping_add(i as u128);
                let b = TEST_B;
                result = result.wrapping_add(mul_opt(a, b));
            }
        },
        _ => {
            // Default: run opt version
            for i in 0..iterations {
                let a = TEST_A.wrapping_add(i as u128);
                let b = TEST_B;
                result = result.wrapping_add(mul_opt(a, b));
            }
        }
    }
    
    // Return low bits of result to prevent optimization
    (result & 0xFF) as u64
}
