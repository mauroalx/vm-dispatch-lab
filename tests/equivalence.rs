#[path = "../src/baseline.rs"]
mod baseline;
#[path = "../src/v1_immediates.rs"]
mod v1_immediates;
#[path = "../src/v2_fused_cmp.rs"]
mod v2_fused_cmp;
#[path = "../src/v3_combined.rs"]
mod v3_combined;
#[path = "../src/v4_super.rs"]
mod v4_super;
#[path = "../src/ablation.rs"]
mod ablation;

fn reference_accum(n: i64) -> i64 {
    let mut sum: i64 = 0;
    let mut i: i64 = 0;
    while i < n {
        sum = sum.wrapping_add(i);
        i += 1;
    }
    sum
}

fn reference_conditional(n: i64) -> i64 {
    let mut sum: i64 = 0;
    for i in 0..n {
        if i % 2 == 0 {
            sum = sum.wrapping_add(i);
        } else {
            sum = sum.wrapping_sub(1);
        }
    }
    sum
}

#[test]
fn accum_all_variants_match() {
    for n in [0, 1, 2, 5, 100, 1000] {
        let expected = reference_accum(n);
        assert_eq!(baseline::run_int_accum(n), expected, "V0 N={n}");
        assert_eq!(v1_immediates::run_int_accum(n), expected, "V1 N={n}");
        assert_eq!(v2_fused_cmp::run_int_accum(n), expected, "V2 N={n}");
        assert_eq!(v3_combined::run_int_accum(n), expected, "V3 N={n}");
        assert_eq!(v4_super::run_int_accum(n), expected, "V4 N={n}");
        assert_eq!(ablation::run_a_imm(n), expected, "A_imm N={n}");
        assert_eq!(ablation::run_a_bottom(n), expected, "A_bottom N={n}");
        assert_eq!(ablation::run_a_fused(n), expected, "A_fused N={n}");
        assert_eq!(ablation::run_a_imm_fused(n), expected, "A_imm_fused N={n}");
    }
}

#[test]
fn accum_overflow_all_variants_match() {
    // N=50M: sum = n*(n-1)/2 = 1_249_999_975_000_000 — fits in i64
    // This is below the overflow threshold but exercises a large iteration count
    let n = 50_000_000;
    let expected = reference_accum(n);
    assert_eq!(expected, 1_249_999_975_000_000);
    assert_eq!(baseline::run_int_accum(n), expected, "V0 N=50M");
    assert_eq!(v1_immediates::run_int_accum(n), expected, "V1 N=50M");
    assert_eq!(v2_fused_cmp::run_int_accum(n), expected, "V2 N=50M");
    assert_eq!(v3_combined::run_int_accum(n), expected, "V3 N=50M");
    assert_eq!(v4_super::run_int_accum(n), expected, "V4 N=50M");
    assert_eq!(ablation::run_a_imm(n), expected, "A_imm N=50M");
    assert_eq!(ablation::run_a_bottom(n), expected, "A_bottom N=50M");
    assert_eq!(ablation::run_a_fused(n), expected, "A_fused N=50M");
    assert_eq!(ablation::run_a_imm_fused(n), expected, "A_imm_fused N=50M");
}

#[test]
fn heavy_overflow_all_variants_match() {
    // N=50M: sum of (i*i + i/3) overflows i64 — wrapping arithmetic produces
    // -4529029176560433877, verified against Python arbitrary-precision reference
    let n = 50_000_000;
    let expected: i64 = -4529029176560433877;
    assert_eq!(ablation::expected_heavy(n), expected, "reference function");
    assert_eq!(ablation::run_heavy_v0(n), expected, "heavy-V0 N=50M");
    assert_eq!(ablation::run_heavy_v3(n), expected, "heavy-V3 N=50M");
}

#[test]
fn conditional_all_variants_match() {
    for n in [0, 1, 2, 5, 50] {
        let expected = reference_conditional(n);
        assert_eq!(baseline::run_conditional(n), expected, "V0-cond N={n}");
        assert_eq!(v3_combined::run_conditional(n), expected, "V3-cond N={n}");
        assert_eq!(v4_super::run_conditional(n), expected, "V4-cond N={n}");
    }
}

#[test]
fn heavy_small_n_match() {
    for n in [0, 1, 2, 5, 100] {
        let expected = ablation::expected_heavy(n);
        assert_eq!(ablation::run_heavy_v0(n), expected, "heavy-V0 N={n}");
        assert_eq!(ablation::run_heavy_v3(n), expected, "heavy-V3 N={n}");
    }
}
