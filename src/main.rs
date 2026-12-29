mod ablation;
mod baseline;
mod v1_immediates;
mod v2_fused_cmp;
mod v3_combined;
mod v4_super;

use std::hint::black_box;
use std::time::{Duration, Instant};

const WARMUP: usize = 3;
const RUNS: usize = 11;

fn median(times: &mut [Duration]) -> Duration {
    times.sort();
    times[times.len() / 2]
}

fn mad(times: &[Duration], med: Duration) -> Duration {
    let mut devs: Vec<Duration> = times
        .iter()
        .map(|t| {
            if *t > med {
                *t - med
            } else {
                med - *t
            }
        })
        .collect();
    devs.sort();
    devs[devs.len() / 2]
}

fn bench<F: Fn() -> i64>(name: &str, dispatches_per_iter: u32, n: i64, f: F) {
    let expected = (n - 1) * n / 2;

    // Warmup
    for _ in 0..WARMUP {
        let result = f();
        assert_eq!(result, expected, "{name}: wrong result {result}, expected {expected}");
    }

    let mut times = Vec::with_capacity(RUNS);
    for _ in 0..RUNS {
        let start = Instant::now();
        let result = black_box(f());
        let elapsed = start.elapsed();
        assert_eq!(result, expected);
        times.push(elapsed);
    }

    let med = median(&mut times);
    let deviation = mad(&times, med);
    let ns_per_iter = med.as_nanos() as f64 / n as f64;
    let total_dispatches = dispatches_per_iter as u64 * n as u64;

    println!(
        "{name:<28} {med:>12.3?}  ±{deviation:>8.3?}  {ns_per_iter:>6.2} ns/iter  {dispatches_per_iter} disp/iter  {total_dispatches:>13} dispatches",
    );
}

fn bench_workload(name: &str, n: i64) {
    println!("\n=== Workload: {name} (N = {n}) ===");
    println!(
        "{:<28} {:>12}  {:>9}  {:>13}  {:>10}  {:>13}",
        "Variant", "Median", "MAD", "ns/iter", "disp/iter", "dispatches"
    );
    println!("{}", "-".repeat(100));

    bench("V0: baseline", 5, n, || baseline::run_int_accum(n));
    bench("V1: inline immediates", 4, n, || {
        v1_immediates::run_int_accum(n)
    });
    bench("V2: fused compare-branch", 3, n, || {
        v2_fused_cmp::run_int_accum(n)
    });
    bench("V3: combined (V1+V2)", 3, n, || {
        v3_combined::run_int_accum(n)
    });
    bench("V4: superinstruction", 0, n, || v4_super::run_int_accum(n));
}

fn bench_cond<F: Fn() -> i64>(name: &str, dispatches_per_iter: u32, n: i64, expected: i64, f: F) {
    for _ in 0..WARMUP {
        let result = f();
        assert_eq!(result, expected, "{name}: wrong result {result}, expected {expected}");
    }

    let mut times = Vec::with_capacity(RUNS);
    for _ in 0..RUNS {
        let start = Instant::now();
        let result = black_box(f());
        let elapsed = start.elapsed();
        assert_eq!(result, expected);
        times.push(elapsed);
    }

    let med = median(&mut times);
    let deviation = mad(&times, med);
    let ns_per_iter = med.as_nanos() as f64 / n as f64;
    let total_dispatches = dispatches_per_iter as u64 * n as u64;

    println!(
        "{name:<28} {med:>12.3?}  ±{deviation:>8.3?}  {ns_per_iter:>6.2} ns/iter  {dispatches_per_iter} disp/iter  {total_dispatches:>13} dispatches",
    );
}

fn bench_conditional(name: &str, n: i64) {
    println!("\n=== Workload: {name} (N = {n}) ===");
    println!(
        "{:<28} {:>12}  {:>9}  {:>13}  {:>10}  {:>13}",
        "Variant", "Median", "MAD", "ns/iter", "disp/iter", "dispatches"
    );
    println!("{}", "-".repeat(100));

    let expected = baseline::expected_conditional(n);

    bench_cond("V0: baseline", 8, n, expected, || baseline::run_conditional(n));
    bench_cond("V3: combined", 5, n, expected, || v3_combined::run_conditional(n));
    bench_cond("V4: superinstruction", 0, n, expected, || {
        v4_super::run_conditional(n)
    });
}

fn bench_nested(name: &str, outer: i64, inner: i64) {
    let n_total = outer * inner;
    println!("\n=== Workload: {name} ({outer}×{inner} = {n_total} iterations) ===");
    println!(
        "{:<28} {:>12}  {:>9}  {:>13}  {:>10}",
        "Variant", "Median", "MAD", "ns/iter", "disp/iter"
    );
    println!("{}", "-".repeat(80));

    let expected = baseline::expected_nested(outer, inner);

    let run_and_check = |f: &dyn Fn() -> i64, variant: &str| {
        let r = f();
        assert_eq!(r, expected, "{variant}: wrong result {r}, expected {expected}");
    };

    // Baseline
    let f0 = || baseline::run_nested(outer, inner);
    run_and_check(&f0, "V0");
    let f3 = || v3_combined::run_nested(outer, inner);
    run_and_check(&f3, "V3");

    // Warmup and measure
    for _ in 0..WARMUP {
        black_box(f0());
    }
    let mut t0 = Vec::with_capacity(RUNS);
    for _ in 0..RUNS {
        let s = Instant::now();
        black_box(f0());
        t0.push(s.elapsed());
    }
    let m0 = median(&mut t0);
    let d0 = mad(&t0, m0);
    let ns0 = m0.as_nanos() as f64 / n_total as f64;
    println!(
        "{:<28} {:>12.3?}  ±{:>8.3?}  {:>6.2} ns/iter  {} disp/iter",
        "V0: baseline", m0, d0, ns0, "9+5/inner"
    );

    for _ in 0..WARMUP {
        black_box(f3());
    }
    let mut t3 = Vec::with_capacity(RUNS);
    for _ in 0..RUNS {
        let s = Instant::now();
        black_box(f3());
        t3.push(s.elapsed());
    }
    let m3 = median(&mut t3);
    let d3 = mad(&t3, m3);
    let ns3 = m3.as_nanos() as f64 / n_total as f64;
    println!(
        "{:<28} {:>12.3?}  ±{:>8.3?}  {:>6.2} ns/iter  {} disp/iter",
        "V3: combined", m3, d3, ns3, "6+3/inner"
    );
}

fn factorial_benchmark(n: i64) {
    let expected = (n - 1) * n / 2;

    struct Variant {
        name: &'static str,
        imm: bool,
        bottom: bool,
        fused: bool,
        disp: u32,
        func: fn(i64) -> i64,
    }

    let variants = [
        Variant { name: "V0: none",             imm: false, bottom: false, fused: false, disp: 5, func: baseline::run_int_accum },
        Variant { name: "A_imm: imm",           imm: true,  bottom: false, fused: false, disp: 5, func: ablation::run_a_imm },
        Variant { name: "A_bottom: bottom",      imm: false, bottom: true,  fused: false, disp: 4, func: ablation::run_a_bottom },
        Variant { name: "A_fused: fused",        imm: false, bottom: false, fused: true,  disp: 4, func: ablation::run_a_fused },
        Variant { name: "V1: imm+bottom",        imm: true,  bottom: true,  fused: false, disp: 4, func: v1_immediates::run_int_accum },
        Variant { name: "A_imm_fused: imm+fused",imm: true,  bottom: false, fused: true,  disp: 4, func: ablation::run_a_imm_fused },
        Variant { name: "V2: bottom+fused",      imm: false, bottom: true,  fused: true,  disp: 3, func: v2_fused_cmp::run_int_accum },
        Variant { name: "V3: all three",         imm: true,  bottom: true,  fused: true,  disp: 3, func: v3_combined::run_int_accum },
    ];

    let total_rounds = WARMUP + RUNS;
    let mut times: Vec<Vec<Duration>> = vec![Vec::with_capacity(RUNS); variants.len()];

    // Permutation order: rotate the starting index each round
    println!("\n=== Factorial: 2^3 combinations, interleaved (N = {n}) ===");
    println!("  {total_rounds} rounds ({WARMUP} warmup + {RUNS} measured), order rotated each round\n");

    for round in 0..total_rounds {
        let offset = round % variants.len();
        for step in 0..variants.len() {
            let idx = (step + offset) % variants.len();
            let v = &variants[idx];
            let start = Instant::now();
            let result = black_box((v.func)(n));
            let elapsed = start.elapsed();
            assert_eq!(result, expected, "{}: wrong result", v.name);
            if round >= WARMUP {
                times[idx].push(elapsed);
            }
        }
    }

    println!(
        "{:<30} {:>3} {:>3} {:>3} {:>5} {:>12}  {:>9}  {:>13}  {:>13}",
        "Variant", "imm", "bot", "fus", "d/it", "Median", "MAD", "ns/iter", "dispatches"
    );
    println!("{}", "-".repeat(110));

    for (i, v) in variants.iter().enumerate() {
        let med = median(&mut times[i]);
        let deviation = mad(&times[i], med);
        let ns_per_iter = med.as_nanos() as f64 / n as f64;
        let total_dispatches = v.disp as u64 * n as u64;
        println!(
            "{:<30}  {:>1}   {:>1}   {:>1}   {:>3} {:>12.3?}  ±{:>8.3?}  {:>6.2} ns/iter  {:>13} dispatches",
            v.name,
            if v.imm { "+" } else { "-" },
            if v.bottom { "+" } else { "-" },
            if v.fused { "+" } else { "-" },
            v.disp,
            med, deviation, ns_per_iter, total_dispatches
        );
    }
}

fn main() {
    println!("VM Dispatch Lab — Bytecode Interpreter Optimization Experiments");
    println!("================================================================");
    println!();
    println!("Rust {}", env!("CARGO_PKG_VERSION"));
    println!("Runs: {RUNS} (median reported), Warmup: {WARMUP}");

    // Primary workload: integer accumulation
    bench_workload("int_accum_100m", 100_000_000);

    // Full factorial: all 2^3 = 8 combinations, interleaved execution order
    factorial_benchmark(100_000_000);

    // Array-access workload
    let n_arr: i64 = 10_000_000;
    let array: Vec<i64> = (0..n_arr).collect();
    let expected_arr: i64 = (0..n_arr).sum();
    println!("\n=== Workload: array_access (N = {n_arr}) ===");
    println!(
        "{:<28} {:>12}  {:>9}  {:>13}  {:>10}",
        "Variant", "Median", "MAD", "ns/iter", "disp/iter"
    );
    println!("{}", "-".repeat(80));
    bench_cond("V0: baseline", 6, n_arr, expected_arr, || ablation::run_array_v0(&array, n_arr));
    bench_cond("V3: combined", 4, n_arr, expected_arr, || ablation::run_array_v3(&array, n_arr));

    // Heavy computation workload
    let n_heavy: i64 = 50_000_000;
    let expected_heavy = ablation::expected_heavy(n_heavy);
    println!("\n=== Workload: heavy_computation (N = {n_heavy}) ===");
    println!(
        "{:<28} {:>12}  {:>9}  {:>13}  {:>10}",
        "Variant", "Median", "MAD", "ns/iter", "disp/iter"
    );
    println!("{}", "-".repeat(80));
    bench_cond("V0: baseline", 8, n_heavy, expected_heavy, || ablation::run_heavy_v0(n_heavy));
    bench_cond("V3: combined", 6, n_heavy, expected_heavy, || ablation::run_heavy_v3(n_heavy));

    // Conditional workload
    bench_conditional("int_conditional_50m", 50_000_000);

    println!();
    println!("Done.");
}
