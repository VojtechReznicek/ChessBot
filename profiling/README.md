# Performance Profiling

ChessBot uses CPU sampling to identify performance bottlenecks and evaluate the impact of future optimizations.

Profiling is performed using Linux `perf` and `cargo-flamegraph`.

## Requirements

- Rust and Cargo
- Linux perf
- cargo-flamegraph
- Bash

On Fedora-based distributions:

```bash
sudo dnf install perf
cargo install flamegraph --locked
```

## Build Profile

A dedicated `profiling` Cargo profile inherits release optimizations while preserving debug symbols.

This allows profiling optimized code without affecting regular Linux or Windows release builds.

## Usage

Run the profiling script from the project root:

```bash
./profiling/profile.sh baseline-pst
```

A custom name can be provided to distinguish different engine versions and optimization experiments.

The script generates:

- An interactive SVG flamegraph
- A text report containing function-level CPU sample percentages

The SVG can be opened in a web browser.

## Profiling Workload

The `profile_search()` function in `search.rs` runs the existing search benchmark 25 times.

Each iteration searches three positions at depth 5:

- Starting position
- Kiwipete tactical position
- Middlegame position

A fresh transposition table is used for each position.

The workload is marked with `#[ignore]` to prevent it from running during regular unit testing.

### Sampling Configuration

- Event: `cpu-clock:u`
- Sampling frequency: 997 Hz
- Call stack unwinding: DWARF
- Stack dump size: 16384 bytes
- Userspace-only profiling

The custom perf configuration avoids permission issues encountered with the default configuration on Nobara Linux.

The linker flag `--no-rosegment` is used to improve call stack reconstruction.

## Initial Baseline — PST and Tapered Evaluation

Recorded on December 9, 2026.

The extended workload takes approximately 14 seconds and produces around 13,000 CPU samples. No lost samples were reported in the corrected profiling run.

### Main Hotspots

| Function | Self overhead |
|---|---:|
| generate_moves | 9.65% |
| realloc | 8.93% |
| is_attacked | 6.99% |
| quiescence_search | 6.35% |
| make_move | 6.12% |
| rays_to_moves | 5.50% |
| _int_malloc | 5.20% |
| _int_free_chunk | 5.07% |

### Findings

Memory management represents a significant portion of the recorded CPU samples.

Potential sources of unnecessary allocations include separate move vectors created during move generation, vector growth, and temporary allocations during move ordering.

These findings identify candidates for further investigation rather than confirmed individual causes.

### Planned Optimizations

- Reduce the number of temporary move vectors.
- Preallocate move list capacity.
- Reduce temporary allocations during move ordering.
- Investigate reusable or fixed-capacity move lists.
- Compare performance before and after each optimization.

## Benchmarking Without Profiling

Profiling introduces additional overhead. Raw search performance should therefore also be measured without the profiler:

```bash
cargo test --release search::tests::profile_search -- --exact --ignored --nocapture
```

When comparing engine versions, use the same workload, hardware, search depth, and transposition table configuration.

## Limitations

The initial workload contains only three positions and is dominated by tactical search. Future profiling workloads should include a wider range of middlegame and endgame positions.

Reported percentages represent sampled userspace CPU activity rather than exact function execution times.

## References

- [The Rust Performance Book](https://nnethercote.github.io/perf-book/profiling.html)
- [Cargo Profiles](https://doc.rust-lang.org/cargo/reference/profiles.html)
- [Cargo Flamegraph](https://github.com/flamegraph-rs/flamegraph)
- [Linux perf report](https://man7.org/linux/man-pages/man1/perf-report.1.html)


> Note: This README was edited by AI