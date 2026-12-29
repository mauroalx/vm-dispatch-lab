#!/bin/bash
set -euo pipefail

BIN="./target/release/single"
N=100000000
CPU=4
EVENTS="cycles,instructions,branches,branch-misses,L1-dcache-loads,L1-dcache-load-misses"
RESULTS="results/perf_data.txt"

echo "=== VM Dispatch Lab — perf stat ==="
echo "N = $N, pinned to CPU $CPU"
echo "Events: $EVENTS"
echo ""

> "$RESULTS"

for variant in v0 v1 v2 v3 v4; do
    echo "--- $variant ---"
    echo "--- $variant ---" >> "$RESULTS"
    taskset -c "$CPU" perf stat -e "$EVENTS" -r 5 -- "$BIN" "$variant" "$N" 2>&1 | tee -a "$RESULTS"
    echo "" >> "$RESULTS"
    echo ""
done

echo "=== Conditional workload (N=50000000) ==="
echo "=== Conditional workload (N=50000000) ===" >> "$RESULTS"
for variant in v0-cond v3-cond v4-cond; do
    echo "--- $variant ---"
    echo "--- $variant ---" >> "$RESULTS"
    taskset -c "$CPU" perf stat -e "$EVENTS" -r 5 -- "$BIN" "$variant" 50000000 2>&1 | tee -a "$RESULTS"
    echo "" >> "$RESULTS"
    echo ""
done

echo "Done. Results in $RESULTS"
