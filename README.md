# RustChess

A UCI-compatible chess engine written in Rust. Estimated strength ~1879 Elo (combined across Stockfish skill levels 5, 8, 10 at tc=10+0.1).

## Building

```bash
cargo build --release
./target/release/chess_engine
```

## Running

The engine communicates via the [UCI protocol](https://www.chessprogramming.org/UCI). Connect it to any UCI-compatible GUI (Arena, Cute Chess, etc.) or use it directly:

```bash
echo -e "uci\nisready\nposition startpos\ngo movetime 5000\nquit" | ./target/release/chess_engine
```

## Testing

35 perft tests covering all 6 CPW positions (depths 1–4 fast, up to 6 via `--ignored`):

```bash
cargo test
cargo test -- --include-ignored   # full suite including depth-5/6 perft
```

## Architecture

### Board Representation
- **Bitboards** — 6×2 bitboard array (`bb[color][piece]`) plus `occupied` mask
- Incremental **Zobrist hashing** for transposition table and repetition detection
- Square layout: index = `rank*8 + file` (a1=0, h8=63)

### Move Generation (`src/movegen.rs`)
- Legal move generation with post-move king-in-check filter
- Magic-number-free sliding attacks via **PEXT/PDEP** (`src/attacks.rs`)
- Generates: quiet moves, captures, promotions, en passant, castling

### Search (`src/search.rs`)
- **Iterative deepening** with aspiration windows (±50cp initial, widening)
- **Principal Variation Search** (PVS / negascout)
- **Transposition table**: 4M entries, two-tier (always-replace + depth-preferred)
- **Null move pruning**: R = 3 + depth/4 (zugzwang detection via null-move verification)
- **Late Move Reductions** (LMR): `ln(depth)*ln(moves)/2.25`, adjusted for history/countermoves
- **Late Move Pruning** (LMP): thresholds `[0,3,5,9,14]` at depth ≤ 4
- **Futility pruning** (depth ≤ 3, margin = depth×100+100)
- **Reverse futility pruning** (depth ≤ 8, margin = depth×80)
- **Check extensions**
- **Singular extensions** (depth ≥ 8, excluded-move re-search)
- **ProbCut** (depth ≥ 5, beta+180 with SEE filter)
- **SEE pruning**: skip captures with SEE < −depth×50 at depth ≤ 6
- **History pruning**: skip quiet moves with history < −3000 at depth ≤ 2
- **IID** (Internal Iterative Deepening) at depth ≥ 5 without TT move
- **Repetition detection**: game hashes + search path hashes

### Move Ordering
1. TT move
2. Good captures (SEE ≥ 0), ordered by SEE value
3. Killer moves (2 per ply)
4. Countermove heuristic
5. History heuristic + continuation history (CMH)
6. Bad captures (SEE < 0)

Continuation history: `Box<[[[i16; 64]; 12]; 768]>` — tracks `(prev_piece×prev_to, curr_piece×curr_to)` pairs. Uses `i16` (1.18 MB) to minimize cache pressure.

### Evaluation (`src/eval.rs`)
- **Tapered evaluation**: interpolates between MG and EG via game phase (0–24 based on remaining material)
- **Piece-square tables**: Pesto-style MG+EG tables for all 6 piece types
- **Material**: separate MG and EG values
- **Pawn structure**:
  - Doubled pawn penalty
  - Isolated pawn penalty
  - Backward pawn penalty (−12cp MG / −8cp EG when stop square attacked and no support)
  - Passed pawn bonus: MG `[0,10,15,20,30,45,70,0]`, EG `[0,20,35,60,100,155,220,0]` by rank
- **Bishop pair bonus**: +30cp MG / +50cp EG
- **King safety** (MG): pawn shield (3 files, 2 ranks) + attacker penalty (non-linear, ≥2 attackers)
- **Mobility**: N×4, B×4, R×3, Q×1 cp per available square; half weight in EG
- **Rook bonuses**: open file (+25), semi-open file (+12), 7th rank (+20), behind own passer (+20 EG)
- **Knight outpost**: bonus for advanced knight not attackable by enemy pawns
- **King proximity to passed pawns** (EG): `(opp_king_dist − own_king_dist) × 5cp` per passer
- **Tempo bonus**: ~10cp MG / ~5cp EG for side to move
- **SEE** (Static Exchange Evaluation): recursive bitboard LVA for accurate capture valuation

### Opening Book (`src/book.rs`)
~70 positions covering:
- **As White**: 1.e4, then Alapin (2.c3) vs Sicilian, Advance French (2.d4 3.e5), Advance Caro-Kann, 2.exd5 vs Scandinavian, 2.d4 vs Pirc/Modern, 2.e5 vs Alekhine
- **As Black vs 1.e4**: 1...e5, Morphy Defense (Ruy Lopez), Italian (Bc5), Scotch (exd4), Vienna (Nc6 + Bc5 vs Bb5)
- **As Black vs 1.d4**: 1...d5 (QGD), various White 2nd moves
- **As Black vs 1.Nf3/1.c4**: 1...d5 / 1...e5

## Elo Benchmarking

```bash
./elo_test.sh 100        # run gauntlet vs SF levels 5,8,10,13 (100 games each)
python3 compute_elo.py elo_results/sf_level*.pgn
```

### Measured Elo (tc=10+0.1, 100 games each)

| Version | vs SF-L5 | vs SF-L8 | vs SF-L10 | Combined |
|---------|----------|----------|-----------|---------|
| v1 (mailbox) | — | — | — | ~1728 |
| v2 (bitboards + search) | 74.5% / 1836 | 40.5% / 1833 | 15.0% / 1699 | 1789 |
| v3 (+opening book) | 78.5% / 1875 | 43.5% / 1855 | 23.0% / 1790 | 1840 |
| v4 (+book fixes + White responses) | **87.0% / 1980** | **49.5% / 1897** | 20.0% / 1759 | **1879** |
