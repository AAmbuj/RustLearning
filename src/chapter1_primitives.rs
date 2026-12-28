// ============================================================================
// CHAPTER 1: Bindings, Primitive Types, Memory Layout & Expression Semantics
// Target Audience: Experienced C/C++ Systems Engineers
//
// Run binary:  bazel run //:chapter1_primitives
// Run tests:   bazel test //:chapter1_primitives_test
// ============================================================================

use std::mem::{align_of, size_of};

/// Demonstrates expression-oriented blocks, lossless widening (`u32::from`),
/// and hardware-friendly saturating arithmetic (`saturating_add`).
pub fn compute_packet_size(header_len: u16, payload_len: u16, is_encrypted: bool) -> u32 {
    // In Rust, `if` is an expression—no ternary `?:` or C++ IIFE `[&](){}()` needed
    let padding: u32 = if is_encrypted {
        let align = 16;
        align // Final expression (no semicolon) yields the block's value
    } else {
        0
    };

    // Zero implicit integer promotions: widen explicitly with `u32::from`
    let total = u32::from(header_len) + u32::from(payload_len);

    // Explicit saturating addition (clamps at u32::MAX instead of UB or silent wrap)
    total.saturating_add(padding)
}

/// Demonstrates definite assignment (compile-time guaranteed initialization)
/// and shadowing to freeze mutability after setup.
pub fn parse_register(raw_input: u32, override_flag: bool) -> u32 {
    // Definite assignment: uninitialized declaration, but compiler proves every
    // control-flow path initializes `base_val` before use—without needing `mut`.
    let base_val: u32;

    if override_flag {
        base_val = 0xDEAD_BEEF;
    } else {
        base_val = raw_input & 0xFFFF_0000;
    }

    // Temporarily mutable during bit manipulation, then shadowed as immutable:
    let mut working = base_val;
    working |= 0x0000_0001;
    let working = working; // Frozen! Any mutation below would fail to compile.

    working
}

// ============================================================================
// CHAPTER 1 MINI-CHALLENGE
// ============================================================================
// Requirements:
// 1. Shift `raw_adc` left by `gain_shift` bits (`<<`), clamping/saturating
//    to `u16::MAX` (65535) if `gain_shift >= 16` or if shifting overflows `u16`.
// 2. Apply `calibration_offset` (signed `i16`) to the amplified `u16` value,
//    clamping the result to `[0, u16::MAX]`.
// 3. Do NOT use `let mut` or the `return` keyword.
pub fn calculate_sensor_mv(raw_adc: u16, calibration_offset: i16, gain_shift: u8) -> u16 {
    let amplified: u16 = if gain_shift >= 16 {
        if raw_adc == 0 { 0 } else { u16::MAX }
    } else {
        // Widen to u32 so `<< gain_shift` (0..=15) never overflows u32,
        // then clamp to u16::MAX before narrowing.
        let shifted = u32::from(raw_adc) << gain_shift;
        if shifted > u32::from(u16::MAX) {
            u16::MAX
        } else {
            shifted as u16
        }
    };

    // `saturating_add_signed` adds a signed `i16` to an unsigned `u16`
    // and clamps to `[0, u16::MAX]` in a single intrinsic operation.
    amplified.saturating_add_signed(calibration_offset)
}

fn main() {
    println!("=== Chapter 1: Bindings, Primitives, Memory Layout & Expressions ===\n");

    // 1. Memory layout vs. C/C++
    println!("--- 1. Memory Layout & Zero-Sized Types (ZST) ---");
    println!(
        "size_of::<()>()   = {} bytes, align = {} (C++ empty struct is 1 byte; Rust unit `()` is 0 bytes!)",
        size_of::<()>(),
        align_of::<()>()
    );
    println!(
        "size_of::<bool>() = {} byte,  align = {} (Strictly 0x00 or 0x01; other bit patterns are UB)",
        size_of::<bool>(),
        align_of::<bool>()
    );
    println!(
        "size_of::<char>() = {} bytes, align = {} (Unicode Scalar Value, not a 1-byte C char!)",
        size_of::<char>(),
        align_of::<char>()
    );
    println!(
        "size_of::<usize>()= {} bytes, align = {} (Pointer-sized unsigned, like C++ size_t / uintptr_t)",
        size_of::<usize>(),
        align_of::<usize>()
    );

    // 2. Explicit Overflow Semantics (No Signed Overflow UB!)
    println!("\n--- 2. Explicit Integer Overflow Semantics ---");
    let max_i8: i8 = i8::MAX; // 127
    println!("i8::MAX                      = {}", max_i8);
    println!("max_i8.wrapping_add(1)       = {} (Explicit two's complement wrap)", max_i8.wrapping_add(1));
    println!("max_i8.saturating_add(1)     = {} (Clamped at i8::MAX)", max_i8.saturating_add(1));
    println!("max_i8.checked_add(1)        = {:?} (Returns Option<i8>)", max_i8.checked_add(1));
    println!("max_i8.overflowing_add(1)    = {:?} (Returns (wrapped, did_overflow))", max_i8.overflowing_add(1));

    // 3. Expression-oriented functions
    println!("\n--- 3. Expression Semantics & Definite Assignment ---");
    let pkt_size = compute_packet_size(20, 1400, true);
    println!("compute_packet_size(20, 1400, true) = {} bytes", pkt_size);

    let reg = parse_register(0x1234_5678, false);
    println!("parse_register(0x1234_5678, false)  = 0x{:08X}", reg);

    // 4. Mini-Challenge Verification
    println!("\n--- 4. Mini-Challenge: calculate_sensor_mv ---");
    println!(
        "Normal gain & offset:   calculate_sensor_mv(500, -50, 2)    = {} mV (expected 1950)",
        calculate_sensor_mv(500, -50, 2)
    );
    println!(
        "Shift saturation:       calculate_sensor_mv(10_000, 100, 4) = {} mV (expected 65535)",
        calculate_sensor_mv(10_000, 100, 4)
    );
    println!(
        "Underflow clamp to 0:   calculate_sensor_mv(10, -500, 1)    = {} mV (expected 0)",
        calculate_sensor_mv(10, -500, 1)
    );
    println!(
        "Large shift (>= 16):    calculate_sensor_mv(1, 0, 20)       = {} mV (expected 65535)",
        calculate_sensor_mv(1, 0, 20)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compute_packet_size() {
        assert_eq!(compute_packet_size(20, 100, false), 120);
        assert_eq!(compute_packet_size(20, 100, true), 136);
    }

    #[test]
    fn test_parse_register() {
        assert_eq!(parse_register(0xABCD_1234, false), 0xABCD_0001);
        assert_eq!(parse_register(0xABCD_1234, true), 0xDEAD_BEEF);
    }

    #[test]
    fn test_calculate_sensor_mv_nominal() {
        // (500 << 2) - 50 = 2000 - 50 = 1950
        assert_eq!(calculate_sensor_mv(500, -50, 2), 1950);
        // (100 << 0) + 25 = 125
        assert_eq!(calculate_sensor_mv(100, 25, 0), 125);
    }

    #[test]
    fn test_calculate_sensor_mv_shift_overflow_saturates() {
        // 10_000 << 4 = 160_000 -> saturates to 65_535, + 100 -> 65_535
        assert_eq!(calculate_sensor_mv(10_000, 100, 4), u16::MAX);
        // 10_000 << 4 -> saturates to 65_535, - 535 -> 65_000
        assert_eq!(calculate_sensor_mv(10_000, -535, 4), 65_000);
        // Shift >= 16 on non-zero value saturates to u16::MAX
        assert_eq!(calculate_sensor_mv(1, 0, 16), u16::MAX);
        assert_eq!(calculate_sensor_mv(1, -100, 32), u16::MAX - 100);
        // Shift >= 16 on zero remains 0
        assert_eq!(calculate_sensor_mv(0, 50, 20), 50);
    }

    #[test]
    fn test_calculate_sensor_mv_offset_clamping() {
        // Underflow below 0 clamps to 0
        assert_eq!(calculate_sensor_mv(10, -500, 1), 0);
        // Overflow above u16::MAX clamps to u16::MAX
        assert_eq!(calculate_sensor_mv(65_000, 1_000, 0), u16::MAX);
    }
}
