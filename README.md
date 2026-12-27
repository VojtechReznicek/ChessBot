# Chess Engine

A fast, zero-dependency UCI chess engine written from scratch in pure Rust.

This engine is built around bitboard representation, compile-time precomputed attack tables, and an alpha-beta Negamax search with iterative deepening. The search combines transposition tables, move ordering, and quiescence search. A dedicated search thread keeps UCI communication responsive during computation.

---

## Features

### Board Representation & Move Generation

- **Bitboards:** 12 `u64` bitboards and lightweight `Undo` structures for make/unmake operations.
- **Compile-time attack tables:** Knight, king, and sliding ray tables generated using `const fn`.
- **Move generation:** Pseudo-legal moves with king safety validation, including castling, en passant, double pawn pushes, and all four promotion types.
- **Move generation modes:** Normal and tactical move generation, with a shared move vector to reduce allocations.
- **FEN support:** Load custom positions and apply UCI move sequences.
- **Draw detection:** Stalemate, threefold repetition tracking, and the fifty-move rule.

### Search & Evaluation

- **Negamax with alpha-beta pruning** and iterative deepening.
- **Quiescence search:** Searches captures, promotions, and legal check evasions beyond the nominal search depth to reduce the horizon effect. Uses specialized tactical move generation, stand pat, and a safety depth limit.
- **Move ordering:** MVV-LVA captures, promotion priorities, transposition table moves, killer moves, the history heuristic, and previous root iteration scores. Uses insertion sort with stack-allocated move scores.
- **Static evaluation:** Material balance, middlegame/endgame piece-square tables (PST), and positional heuristics for pawn structure and piece coordination. Positional scores are blended using tapered evaluation with an incrementally maintained game phase. Evaluation uses compile-time precomputed bitboard masks.
- **Pawn structure:** Doubled, isolated, passed, pawn-supported, and horizontally connected pawns.
- **Piece evaluation:** Bishop pair, rooks on open and semi-open files, and pawn-supported knight outposts evaluated using potential enemy pawn attacks after a single or double push.

### Position Hashing & Transposition Table

- **Zobrist hashing:** Compile-time keys and incremental hash updates during search.
- **64 MB transposition table:** Stores scores, depths, bound types, and best moves, with age-aware replacement and reuse across searches.

### Time Management & UCI

- Dynamic time allocation based on remaining clock and increment.
- Dedicated search worker and atomic stop signal; the search itself is single-threaded.
- Fixed-depth, time-controlled, and infinite search modes, with interruption support.
- **UCI search statistics:** Reports `depth`, `seldepth`, `score cp`, `nodes`, `time`, and `nps` after each completed iterative deepening iteration. Selective depth includes quiescence search; mate scores are currently omitted.

---

## Playing strength

Estimated strength: **around 2170 Elo** relative to strength-limited Stockfish configurations in a time-controlled Cute Chess gauntlet.

The benchmark consisted of 150 games with two-sided adjudication.

| Opponent | Wins | Draws | Losses | Score |
| :--- | ---: | ---: | ---: | ---: |
| Stockfish 2100 | 26 | 10 | 14 | 62.0% |
| Stockfish 2200 | 22 | 5 | 23 | 49.0% |
| Stockfish 2300 | 12 | 4 | 34 | 28.0% |
| **Total** | **60** | **19** | **71** | **46.3%** |

> This is just an estimated ELO playing strength, NOT an official rating!

*Tested on December 27, 2026.*


---

## Project Architecture

```text
src/
├── main.rs            # Entry point, CLI flags, UCI loop, and worker state
├── uci.rs             # UCI commands, search worker lifecycle, and ASCII debug mode
├── board/             # GameState bitboards, FEN parser, make/unmake, attack detection
├── movegen/           # Normal and tactical move generation, attack tables, Perft tests
├── search/            # Negamax, quiescence, move ordering heuristics, time management
│   └── info.rs        # Search statistics and callback data
├── eval/              # Material, PST, tapered evaluation, positional heuristics
│   ├── pawns.rs       # Pawn structure evaluation
│   ├── pieces.rs      # Positional evaluation of non-pawn pieces
│   └── masks.rs       # Compile-time evaluation bitboard masks
├── tt.rs              # Zobrist-hash transposition table for caching search results
└── zobrist.rs         # Zobrist hashing and compile-time key generation
```

---

## Getting Started

### Option 1: Play in a Chess GUI (Recommended)

ChessBot can be used with compatible UCI chess GUIs. **[En Croissant](https://encroissant.org/)** is recommended for everyday play, while **CuteChess** is ideal for automated engine-vs-engine matches.

1. Download the latest pre-compiled binary (`ChessBot` for Linux or `ChessBot.exe` for Windows) from the **[Releases](https://github.com/VojtechReznicek/ChessBot/releases)** page.
   *(On Linux, grant execution permissions with `chmod +x ChessBot`.)*
2. Open your chess GUI and register the binary as a new UCI engine (e.g., *Engines → Add New* in En Croissant).
3. Start a game.

### Option 2: Build from Source

Requires the [Rust toolchain](https://rustup.rs/).

```bash
git clone https://github.com/VojtechReznicek/ChessBot.git
cd ChessBot
cargo build --release
```

The compiled executable will be generated at `target/release/ChessBot` (or `ChessBot.exe` on Windows).

### Running Tests

To run the unit tests, including positional evaluation tests, and Perft verification suite (release mode is recommended for speed):

```bash
cargo test --release
```

To run the search benchmark:

```bash
cargo test --release bench_move_ordering -- --nocapture
```

### Terminal / ASCII Mode

ChessBot includes a built-in `--ascii` flag for visual board inspection and manual UCI testing directly in the terminal. For exact CLI usage and example UCI commands, see the latest **[Release Notes](https://github.com/VojtechReznicek/ChessBot/releases)**.

---

## Supported UCI Commands

| Command | Description |
| :--- | :--- |
| `uci` | Let the engine identify itself|
| `isready` | Check engine readiness |
| `ucinewgame` | Clear search history and transposition table |
| `position startpos` | Load the starting position |
| `position fen <fenstring>` | Load a custom position |
| `position ... moves <moves>` | Apply a sequence of moves |
| `go depth <n>` | Search to a specified depth |
| `go wtime <ms> btime <ms> winc <ms> binc <ms>` | Search using clock and increment |
| `go infinite` | Search without a time limit |
| `stop` | Request search interruption and the best move |
| `quit` | Shut down the engine |


---

## Performance Profiling

ChessBot includes a reproducible CPU profiling workflow
for identifying performance bottlenecks and measuring
the impact of engine optimizations.

See [Profiling documentation](profiling/README.md)
for methodology and usage instructions. Historical measurements are stored in [profiling/results](profiling/results/).

---

## Roadmap

- [x] Piece-square tables (PST)
- [x] Tapered evaluation
- [x] Killer move heuristic
- [x] History heuristic
- [x] Basic pawn structure and piece evaluation
- [ ] Overall better evaluation
- [x] UCI search statistics (`depth`, `seldepth`, `score cp`, `nodes`, `time`, `nps`)
- [ ] UCI mate scores (`score mate`) and principal variation (`pv`)
- [x] Separate move generator for quiescence search
- [ ] Magic bitboards
- [ ] Further move ordering and search optimizations

> Note: This README was edited by AI