set -euo pipefail

cd "$(dirname "${BASH_SOURCE[0]}")/.."


NAME="${1:-baseline-pst}"
OUTPUT="profiling/$NAME"

mkdir -p profiling

echo "Generating flamegraph..."

RUSTFLAGS="-Clink-arg=-Wl,--no-rosegment" \
cargo flamegraph --profile profiling \
    --output "$OUTPUT.svg" \
    -c "record -e cpu-clock:u -F 997 --call-graph dwarf,16384 --all-user --user-callchains" \
    --unit-test -- \
    search::tests::profile_search --exact --ignored --nocapture

echo "Generating performance report..."

perf report --stdio --no-children \
    --call-graph=none --percent-limit 0.1 \
    > "$OUTPUT-report.txt"

echo "Profiling completed successfully."
echo "Flamegraph: $OUTPUT.svg"
echo "Report: $OUTPUT-report.txt"
