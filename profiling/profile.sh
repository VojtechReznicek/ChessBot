#!/usr/bin/env bash

set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."

NAME="${1:-$(date +%Y%m%d-%H%M%S)}"
OUTPUT="profiling/results/$NAME"

mkdir -p profiling/results

echo "Generating flamegraph..."

RUSTFLAGS="-Clink-arg=-Wl,--no-rosegment -Cforce-frame-pointers=yes" \
cargo flamegraph --profile profiling \
    --output "$OUTPUT.svg" \
    -c "record -e cpu-clock:u -F 997 --call-graph fp --all-user --user-callchains" \
    --unit-test -- \
    search::tests::profile_search --exact --ignored --nocapture

echo "Generating performance report..."

perf report --stdio --no-children \
    --call-graph=none --percent-limit 0.1 \
    > "$OUTPUT-report.txt"

echo "Profiling completed successfully."
echo "Flamegraph: $OUTPUT.svg"
echo "Report: $OUTPUT-report.txt"