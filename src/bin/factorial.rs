use std::hint::black_box;
use std::time::{Duration, Instant};

#[path = "../ablation.rs"]
mod ablation;
#[path = "../baseline.rs"]
mod baseline;
#[path = "../v1_immediates.rs"]
mod v1_immediates;
#[path = "../v2_fused_cmp.rs"]
mod v2_fused_cmp;
#[path = "../v3_combined.rs"]
mod v3_combined;

const WARMUP: usize = 3;
const RUNS: usize = 11;

fn median(times: &mut [Duration]) -> Duration {
    times.sort();
    times[times.len() / 2]
}

fn mad(times: &[Duration], med: Duration) -> Duration {
    let mut devs: Vec<Duration> = times
        .iter()
        .map(|t| if *t > med { *t - med } else { med - *t })
        .collect();
    devs.sort();
    devs[devs.len() / 2]
}

fn main() {
    let n: i64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(100_000_000);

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
        Variant { name: "V0: none",              imm: false, bottom: false, fused: false, disp: 5, func: baseline::run_int_accum },
        Variant { name: "A_imm: imm",            imm: true,  bottom: false, fused: false, disp: 5, func: ablation::run_a_imm },
        Variant { name: "A_bottom: bottom",       imm: false, bottom: true,  fused: false, disp: 4, func: ablation::run_a_bottom },
        Variant { name: "A_fused: fused",         imm: false, bottom: false, fused: true,  disp: 4, func: ablation::run_a_fused },
        Variant { name: "V1: imm+bottom",         imm: true,  bottom: true,  fused: false, disp: 4, func: v1_immediates::run_int_accum },
        Variant { name: "A_imm_fused: imm+fused", imm: true,  bottom: false, fused: true,  disp: 4, func: ablation::run_a_imm_fused },
        Variant { name: "V2: bottom+fused",       imm: false, bottom: true,  fused: true,  disp: 3, func: v2_fused_cmp::run_int_accum },
        Variant { name: "V3: all three",          imm: true,  bottom: true,  fused: true,  disp: 3, func: v3_combined::run_int_accum },
    ];

    let total_rounds = WARMUP + RUNS;
    let mut times: Vec<Vec<Duration>> = vec![Vec::with_capacity(RUNS); variants.len()];

    println!("Factorial: 2^3 = 8 combinations, interleaved (N = {n})");
    println!("{total_rounds} rounds ({WARMUP} warmup + {RUNS} measured), order rotated each round");
    println!("overflow-checks = false (wrapping arithmetic)");
    println!();

    for round in 0..total_rounds {
        let offset = round % variants.len();
        for step in 0..variants.len() {
            let idx = (step + offset) % variants.len();
            let v = &variants[idx];
            let start = Instant::now();
            let result = black_box((v.func)(n));
            let elapsed = start.elapsed();
            assert_eq!(result, expected, "{}: wrong result {result}, expected {expected}", v.name);
            if round >= WARMUP {
                times[idx].push(elapsed);
            }
        }
    }

    println!(
        "{:<30} {:>3} {:>3} {:>3} {:>5} {:>12}  {:>9}  {:>13}",
        "Variant", "imm", "bot", "fus", "d/it", "Median", "MAD", "ns/iter"
    );
    println!("{}", "-".repeat(95));

    let v0_med = median(&mut times[0].clone());

    for (i, v) in variants.iter().enumerate() {
        let med = median(&mut times[i]);
        let deviation = mad(&times[i], med);
        let ns_per_iter = med.as_nanos() as f64 / n as f64;
        let pct = if i == 0 {
            "—".to_string()
        } else {
            let reduction = (v0_med.as_nanos() as f64 - med.as_nanos() as f64) / v0_med.as_nanos() as f64 * 100.0;
            format!("{reduction:+.1}%")
        };
        println!(
            "{:<30}  {:>1}   {:>1}   {:>1}   {:>3} {:>12.3?}  ±{:>8.3?}  {:>6.2} ns/iter  {pct}",
            v.name,
            if v.imm { "+" } else { "-" },
            if v.bottom { "+" } else { "-" },
            if v.fused { "+" } else { "-" },
            v.disp,
            med, deviation, ns_per_iter
        );
    }
}
