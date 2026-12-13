# Performance Profiling

ChessBot uses CPU sampling to identify performance bottlenecks and evaluate the impact of engine optimizations.

## Requirements

- Linux
- Rust and Cargo
- Linux `perf`
- `cargo-flamegraph`
- Bash

On Fedora-based distributions:

```bash
sudo dnf install perf
cargo install flamegraph --locked
```

## Usage

Run the profiling script from the project root:

```bash
./profiling/profile.sh <name>
```

The script generates two files in `profiling/results/`:

- `<name>.svg` — interactive flamegraph.
- `<name>-report.txt` — function-level CPU sampling report.

Flamegraphs can be opened in a web browser.

## Profiling Configuration

The dedicated Cargo `profiling` profile inherits release optimizations while preserving debug information.

- Event: `cpu-clock:u`
- Sampling frequency: 997 Hz
- Call stack unwinding: frame pointers
- Userspace-only profiling

Frame pointers are explicitly enabled using `-Cforce-frame-pointers=yes`. Earlier measurements used DWARF unwinding, which was replaced due to missing call stacks.

These settings do not affect regular release builds.

## Profiling Workload

The `profile_search()` function in `src/search/tests.rs` runs a fixed-depth search benchmark 25 times.

Each iteration searches three positions at depth 5:

- Starting position
- Kiwipete tactical position
- Middlegame position

A fresh transposition table is used for each position.

The workload is marked with `#[ignore]` to exclude it from regular unit testing.

## Benchmarking Without Profiling

Raw search performance can be measured without profiling overhead:

```bash
cargo test --release search::tests::profile_search -- --exact --ignored --nocapture
```

When comparing engine versions, use consistent hardware, workloads, build configurations and profiling methods. Consider execution time, node count, evaluation scores and NPS together.

## Results and Limitations

Historical profiling results are stored in the `results/` directory.

Reported percentages represent sampled CPU activity rather than exact function execution times. The benchmark covers a limited set of positions and is not intended to measure playing strength.

## References

- [The Rust Performance Book](https://nnethercote.github.io/perf-book/profiling.html)
- [Cargo Profiles](https://doc.rust-lang.org/cargo/reference/profiles.html)
- [Cargo Flamegraph](https://github.com/flamegraph-rs/flamegraph)
- [Linux perf report](https://man7.org/linux/man-pages/man1/perf-report.1.html)


> Note: This README was edited by AI