#!/usr/bin/env bash
# Run a gauntlet against Stockfish at multiple skill levels and save results.
# Usage: ./elo_test.sh [games_per_match]
# Example: ./elo_test.sh 100

set -euo pipefail

GAMES=${1:-50}
ENGINE=./target/release/chess_engine
RESULTS_DIR=elo_results
SF=$(which stockfish)

mkdir -p "$RESULTS_DIR"

echo "Building chess engine (release)..."
cargo build --release --quiet

echo "Running $GAMES games per skill level..."
echo ""

# Stockfish skill level → approximate Elo reference
# Level 0  ≈ 1100,  Level 1  ≈ 1350,  Level 3  ≈ 1500
# Level 5  ≈ 1650,  Level 8  ≈ 1900,  Level 10 ≈ 2000
# Level 15 ≈ 2500,  Level 20 ≈ 3600

for LEVEL in 5 8 10 13; do
    OUT="$RESULTS_DIR/sf_level${LEVEL}.pgn"
    echo "▶ Stockfish Skill Level $LEVEL  ($GAMES games)..."

    cutechess-cli \
        -engine name=RustChess cmd="$ENGINE" \
        -engine name="SF-L${LEVEL}" cmd="$SF" \
            option."Skill Level"="$LEVEL" \
            option.Hash=32 \
        -each tc=10+0.1 proto=uci \
        -games "$GAMES" \
        -repeat \
        -pgnout "$OUT" \
        -resign movecount=5 score=900 \
        -draw movenumber=40 movecount=8 score=10 \
        2>/dev/null

    echo "   Saved → $OUT"
done

echo ""
echo "Computing Elo ratings..."
python3 compute_elo.py "$RESULTS_DIR"/sf_level*.pgn
