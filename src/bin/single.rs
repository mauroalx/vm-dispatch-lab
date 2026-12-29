use std::hint::black_box;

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
#[path = "../v4_super.rs"]
mod v4_super;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 3 {
        eprintln!("Usage: single <variant> <n>");
        std::process::exit(1);
    }
    let variant = &args[1];
    let n: i64 = args[2].parse().unwrap();

    let result = match variant.as_str() {
        "v0" => baseline::run_int_accum(n),
        "v1" => v1_immediates::run_int_accum(n),
        "v2" => v2_fused_cmp::run_int_accum(n),
        "v3" => v3_combined::run_int_accum(n),
        "v4" => v4_super::run_int_accum(n),
        "v0-cond" => baseline::run_conditional(n),
        "v3-cond" => v3_combined::run_conditional(n),
        "v4-cond" => v4_super::run_conditional(n),
        "a-imm" => ablation::run_a_imm(n),
        "a-bottom" => ablation::run_a_bottom(n),
        "a-fused" => ablation::run_a_fused(n),
        "a-imm-fused" => ablation::run_a_imm_fused(n),
        "heavy-v0" => ablation::run_heavy_v0(n),
        "heavy-v3" => ablation::run_heavy_v3(n),
        _ => {
            eprintln!("Unknown variant: {variant}");
            std::process::exit(1);
        }
    };
    println!("{}", black_box(result));
}
