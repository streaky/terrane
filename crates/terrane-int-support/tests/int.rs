use num_bigint::BigInt;
use terrane_int_support::{
    ArithmeticError, FixedWidthArithmetic, Int, Tier, checked_coerce, coerce, coerce_f64_to_f32,
    coerce_fixed_to_f32, coerce_to_f32, coerce_to_f64, exact_fixed_f32, exact_fixed_f64,
    saturating_coerce, wrapping_coerce,
};

#[test]
fn arithmetic_promotes_and_normalizes_exactly() {
    let wide = Int::from(i64::MAX) + Int::from(1_i64);
    assert_eq!(wide.tier(), Tier::I128);
    assert_eq!(wide.to_string(), "9223372036854775808");

    let big = Int::from(i128::MAX) + Int::from(1_i64);
    assert_eq!(big.tier(), Tier::Arbitrary);
    assert_eq!(big, Int::from_big(BigInt::from(i128::MAX) + 1));

    let normalized = big - Int::from_big(BigInt::from(i128::MAX));
    assert_eq!(normalized, Int::from(1_i64));
    assert_eq!(normalized.tier(), Tier::I64);
}

#[test]
fn mixed_compact_tiers_compute_without_arbitrary_promotion() {
    let wide = Int::from(i128::from(i64::MAX) + 1);
    assert_eq!((wide.clone() + Int::from(-1_i64)).tier(), Tier::I64);
    assert_eq!((Int::from(-1_i64) + wide.clone()).tier(), Tier::I64);
    assert_eq!((wide.clone() * Int::from(2_i64)).tier(), Tier::I128);
    assert_eq!(wide.clone() & Int::from(i64::MAX), Int::from(0_i64));
    assert_eq!((!wide.clone()).tier(), Tier::I128);
    assert!(wide > Int::from(i64::MAX));
}

#[test]
fn signed_minimum_negation_promotes_without_overflow() {
    assert_eq!((-Int::from(i64::MIN)).tier(), Tier::I128);
    assert_eq!((-Int::from(i128::MIN)).tier(), Tier::Arbitrary);
}

#[test]
fn bitwise_operations_use_infinite_twos_complement() {
    assert_eq!((!Int::from(0_i64)).to_string(), "-1");
    assert_eq!((Int::from(-1_i64) & Int::from(255_i64)).to_string(), "255");
}

#[test]
fn division_and_modulo_follow_euclidean_semantics() {
    let cases = [
        (-7_i64, 3_i64, "-3", "2"),
        (7, -3, "-2", "1"),
        (-7, -3, "3", "2"),
        (7, 3, "2", "1"),
    ];
    for (left, right, quotient, remainder) in cases {
        assert_eq!(
            Int::from(left)
                .euclidean_div(&Int::from(right))
                .unwrap()
                .to_string(),
            quotient
        );
        assert_eq!(
            Int::from(left)
                .modulo(&Int::from(right))
                .unwrap()
                .to_string(),
            remainder
        );
    }
    assert_eq!(
        Int::from(1_i64).euclidean_div(&Int::from(0_i64)),
        Err(ArithmeticError::DivisionByZero)
    );
}

#[test]
fn shifts_are_exact_and_reject_negative_counts() {
    let shifted = Int::from(1_i64).shift_left(&Int::from(130_i64)).unwrap();
    assert_eq!(shifted.tier(), Tier::Arbitrary);
    assert_eq!(
        shifted.shift_right(&Int::from(129_i64)).unwrap(),
        Int::from(2_i64)
    );
    assert_eq!(
        Int::from(-3_i64).shift_right(&Int::from(1_i64)).unwrap(),
        Int::from(-2_i64)
    );
    assert_eq!(
        Int::from(1_i64).shift_left(&Int::from(-1_i64)),
        Err(ArithmeticError::NegativeShiftCount)
    );
}

#[test]
fn shifts_bound_materialization_and_collapse_oversized_right_counts() {
    let limit = Int::from(1_048_576_i64);
    let value = Int::from(-3_i64);
    let shifted = value.shift_left(&limit).unwrap();
    assert_eq!(shifted.shift_right(&limit), Ok(value.clone()));
    assert_eq!(
        value.shift_left(&Int::from(1_048_577_i64)),
        Err(ArithmeticError::ShiftCountTooLarge)
    );
    let huge = Int::from_decimal("100000000000000000000000000000000000");
    assert_eq!(
        Int::from(1_i64).shift_left(&huge),
        Err(ArithmeticError::ShiftCountTooLarge)
    );
    assert_eq!(Int::from(0_i64).shift_left(&huge), Ok(Int::from(0_i64)));
    assert_eq!(Int::from(9_i64).shift_right(&huge), Ok(Int::from(0_i64)));
    assert_eq!(Int::from(-9_i64).shift_right(&huge), Ok(Int::from(-1_i64)));
}

#[test]
fn fixed_width_operation_families_pin_overflow_modes() {
    assert_eq!(i8::MAX.checked_addition(1), None);
    assert_eq!(i8::MAX.wrapping_addition(1), i8::MIN);
    assert_eq!(i8::MAX.saturating_addition(1), i8::MAX);
    assert_eq!(i8::MAX.overflowing_addition(1), (i8::MIN, true));

    assert_eq!(i8::MIN.checked_division(-1), Ok(None));
    assert_eq!(i8::MIN.wrapping_division(-1), Ok(i8::MIN));
    assert_eq!(i8::MIN.saturating_division(-1), Ok(i8::MAX));
    assert_eq!(i8::MIN.overflowing_division(-1), Ok((i8::MIN, true)));
    assert_eq!(
        1_u8.checked_division(0),
        Err(ArithmeticError::DivisionByZero)
    );
    assert_eq!(
        1_u8.wrapping_remainder(0),
        Err(ArithmeticError::DivisionByZero)
    );
}

#[test]
fn fixed_width_default_operations_report_failures() {
    assert_eq!(
        terrane_int_support::fixed_addition(i8::MAX, 1),
        Err(ArithmeticError::ArithmeticOverflow)
    );
    assert_eq!(
        terrane_int_support::fixed_division(1_i8, 0),
        Err(ArithmeticError::DivisionByZero)
    );
    assert_eq!(terrane_int_support::fixed_remainder(7_u8, 4), Ok(3));
    assert_eq!(terrane_int_support::fixed_shift_left(3_i8, &2_i8), Ok(12));
    assert_eq!(
        terrane_int_support::fixed_shift_left(120_i8, &1_i8),
        Err(ArithmeticError::ArithmeticOverflow)
    );
    assert_eq!(
        terrane_int_support::fixed_shift_right(1_u8, &8_u8),
        Err(ArithmeticError::ShiftCountTooLarge)
    );
    assert_eq!(
        terrane_int_support::fixed_shift_left(1_i8, &-1_i8),
        Err(ArithmeticError::NegativeShiftCount)
    );
}

#[test]
fn integer_coercion_families_cover_signed_unsigned_and_adaptive_values() {
    assert_eq!(coerce::<i8>(&127_i128), Ok(127));
    assert_eq!(
        coerce::<i8>(&128_i128),
        Err(ArithmeticError::conversion_overflow(
            &128,
            "int128",
            "int8",
            "the value is outside the destination range",
        ))
    );
    assert_eq!(checked_coerce::<u8>(&-1_i16), None);
    assert_eq!(wrapping_coerce::<i8>(&255_u16), -1);
    assert_eq!(wrapping_coerce::<u8>(&-1_i16), 255);
    assert_eq!(saturating_coerce::<i8>(&1000_i128), i8::MAX);
    assert_eq!(saturating_coerce::<u8>(&-1000_i128), 0);

    let arbitrary = Int::from_big(BigInt::from(u128::MAX) + 1);
    assert_eq!(wrapping_coerce::<u8>(&arbitrary), 0);
    assert_eq!(coerce::<Int>(&arbitrary), Ok(arbitrary));
}

#[test]
fn pointer_sized_conversion_errors_name_native_destinations() {
    assert_eq!(
        coerce::<usize>(&Int::from(-1_i64)),
        Err(ArithmeticError::conversion_overflow(
            &-1,
            "int",
            "native usize",
            "the value is outside the destination range",
        ))
    );
    let too_large = Int::from_big(BigInt::from(isize::MAX) + 1);
    assert_eq!(
        coerce::<isize>(&too_large),
        Err(ArithmeticError::conversion_overflow(
            &too_large,
            "int",
            "native isize",
            "the value is outside the destination range",
        ))
    );
}

#[test]
fn fixed_integer_float_conversions_preserve_exactness_without_adaptive_integers() {
    assert_eq!(
        exact_fixed_f64(9_007_199_254_740_992_i64),
        Ok(9_007_199_254_740_992.0)
    );
    assert_eq!(
        exact_fixed_f64(i64::MIN),
        Ok(-9_223_372_036_854_775_808.0_f64)
    );
    assert_eq!(
        exact_fixed_f64(9_007_199_254_740_993_i64),
        Err(ArithmeticError::conversion_overflow(
            &9_007_199_254_740_993_i64,
            "int64",
            "float64",
            "the integer is not exactly representable",
        ))
    );
    assert_eq!(
        exact_fixed_f64(-9_007_199_254_740_993_i64),
        Err(ArithmeticError::conversion_overflow(
            &-9_007_199_254_740_993_i64,
            "int64",
            "float64",
            "the integer is not exactly representable",
        ))
    );
    assert_eq!(
        exact_fixed_f64(u64::MAX),
        Err(ArithmeticError::conversion_overflow(
            &u64::MAX,
            "uint64",
            "float64",
            "the integer is not exactly representable",
        ))
    );

    assert_eq!(exact_fixed_f32(16_777_216_i32), Ok(16_777_216.0));
    assert_eq!(
        exact_fixed_f32(16_777_217_i32),
        Err(ArithmeticError::conversion_overflow(
            &16_777_217_i32,
            "int32",
            "float32",
            "the integer is not exactly representable",
        ))
    );
    let largest_finite_f32_integer = u128::MAX - ((1_u128 << 104) - 1);
    assert_eq!(exact_fixed_f32(largest_finite_f32_integer), Ok(f32::MAX));
    assert_eq!(
        exact_fixed_f32(u128::MAX),
        Err(ArithmeticError::conversion_overflow(
            &u128::MAX,
            "uint128",
            "float32",
            "the integer is not exactly representable",
        ))
    );
}

#[test]
fn written_float_coercions_round_and_reject_finite_overflow() {
    let inexact = Int::from(9_007_199_254_740_993_i64);
    assert_eq!(coerce_to_f64(&inexact), Ok(9_007_199_254_740_992.0));
    assert_eq!(coerce_to_f32(&inexact), Ok(9_007_199_000_000_000.0));
    let too_large = Int::from_big(BigInt::from(1_u8) << 2_048);
    assert!(coerce_to_f64(&too_large).is_err());
    assert!(coerce_to_f32(&too_large).is_err());
    assert_eq!(coerce_fixed_to_f32(-7_i8), Ok(-7.0));
    assert!(coerce_fixed_to_f32(u128::MAX).is_err());
    assert_eq!(coerce_f64_to_f32(16_777_217.0), Ok(16_777_216.0));
    assert!(coerce_f64_to_f32(65_536.0_f64.powi(8)).is_err());
    assert_eq!(coerce_f64_to_f32(f64::INFINITY), Ok(f32::INFINITY));
    assert!(coerce_f64_to_f32(f64::NAN).unwrap().is_nan());
}

#[test]
fn mixed_tier_ordering_handles_normalized_and_direct_big_values() {
    let huge_positive = Int::from_big(BigInt::from(i128::MAX) + 1);
    let huge_negative = Int::from_big(BigInt::from(i128::MIN) - 1);
    let small = Int::from(-2_i64);
    let wide = Int::from(i128::MAX);

    assert!(huge_negative < small);
    assert!(small < wide);
    assert!(wide < huge_positive);
    assert_eq!(
        Int::Big(BigInt::from(7_i8)).cmp(&Int::from(7_i64)),
        std::cmp::Ordering::Equal
    );

    let mut mixed = [huge_positive, small, wide, huge_negative];
    mixed.sort();
    assert!(mixed.windows(2).all(|pair| pair[0] <= pair[1]));
}
