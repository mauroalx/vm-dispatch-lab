# VM Dispatch Lab

Bytecode interpreter optimization experiments: measuring how inline immediates,
fused compare-and-branch, and loop inversion reduce dispatch overhead in a
register-based VM written in Rust.

Companion repository for the article:
[Optimizing Loop Execution in a Bytecode Interpreter Without a JIT Compiler](https://mauroalexandre.com.br/articles/optimizing-loop-execution-without-jit/)

All experimental results were collected on the hardware and software environment
documented in `results/consolidated.json`.

## 2³ Factorial Design

Three techniques — inline immediates (imm), test-at-bottom (bottom), fused
compare-and-branch (fused) — produce 2³ = 8 combinations:

| Variant | imm | bottom | fused | Dispatches/iter |
|---------|:---:|:------:|:-----:|-----------------|
| V0 (baseline) | — | — | — | 5 |
| A_imm | ✓ | — | — | 5 |
| A_bottom | — | ✓ | — | 4 |
| A_fused | — | — | ✓ | 4 |
| V1 | ✓ | ✓ | — | 4 |
| A_imm_fused | ✓ | — | ✓ | 4 |
| V2 | — | ✓ | ✓ | 3 |
| V3 | ✓ | ✓ | ✓ | 3 |

Additionally: V4 (native handler / superinstruction, 0 dispatches/iter).

Additional workloads: `heavy-v0`, `heavy-v3` (multiplication + division per
iteration, with wrapping overflow at N=50M).

The build uses `overflow-checks = false` (wrapping arithmetic, explicitly set in
`Cargo.toml`).

## Build

```sh
cargo build --release
```

Requires Rust stable (tested with 1.95.0).

## Run benchmarks

```sh
# Full timing suite (11 runs, median + MAD)
taskset -c <P-core> ./target/release/vm-lab

# Full 2³ factorial (interleaved execution order)
taskset -c <P-core> ./target/release/factorial

# Single variant with hardware counters
taskset -c <P-core> perf stat \
    -e cycles,instructions,branches,branch-misses,L1-dcache-loads,L1-dcache-load-misses \
    -r 5 -- ./target/release/single <variant> <N>
```

Pin to a performance core on hybrid processors (`lscpu -e` shows core types).

## Run equivalence tests

```sh
cargo test
```

Verifies all variants produce identical results for edge cases (N = 0, 1, 2, 5),
large inputs (N = 50M accumulation), and overflow scenarios (N = 50M heavy
computation, verified against an independent arbitrary-precision reference).

## Environment

Results in this repository were collected on:

- CPU: 13th Gen Intel Core i5-13500T (Raptor Lake), 6P + 8E cores
- Pinned core: CPU 4 (P-core, max 4600 MHz), `taskset -c 4`
- OS: Linux 7.0.0-48-generic (x86_64)
- Compiler: Rust 1.95.0 (LLVM 22.1.2)
- Build: `opt-level = 3`, `lto = "thin"`, `codegen-units = 1`
- Perf: 7.0.14, kernel PMU driver (`cpu_core` events)

Results will differ across hardware, kernel versions and compiler versions.

## Repository structure

```
src/              Interpreter variants and benchmark runner
src/bin/single.rs Single-variant runner for perf stat
src/bin/factorial.rs  Full 2³ factorial benchmark (interleaved)
scripts/          Perf runner and chart generation
results/          Raw benchmark data and hardware counter output
results/assembly/ Disassembly of key handlers
tests/            Semantic equivalence tests
```

## License

Apache-2.0. See [LICENSE](LICENSE).
