#!/usr/bin/env python3
"""
Parse cutechess-cli PGN output and compute Elo estimate for RustChess.

Usage:
    python3 compute_elo.py elo_results/sf_level*.pgn
    python3 compute_elo.py elo_results/sf_level0.pgn  # single file
"""

import sys
import re
import math

# Stockfish Skill Level → approximate published Elo
SF_LEVEL_ELO = {
    0:  1100,
    1:  1350,
    2:  1450,
    3:  1500,
    4:  1575,
    5:  1650,
    6:  1750,
    7:  1825,
    8:  1900,
    9:  1950,
    10: 2000,
    15: 2500,
    20: 3600,
}


def parse_pgn_results(path: str):
    """Return (white_name, black_name, result) for each game in a PGN file."""
    games = []
    white = black = result = None
    with open(path) as f:
        for line in f:
            line = line.strip()
            m = re.match(r'\[White "(.+?)"\]', line)
            if m:
                white = m.group(1)
            m = re.match(r'\[Black "(.+?)"\]', line)
            if m:
                black = m.group(1)
            m = re.match(r'\[Result "(.+?)"\]', line)
            if m:
                result = m.group(1)
            if white and black and result:
                games.append((white, black, result))
                white = black = result = None
    return games


def score_for(name: str, games: list) -> tuple[int, int, int]:
    """Return (wins, draws, losses) for `name` in `games`."""
    wins = draws = losses = 0
    for white, black, result in games:
        if white == name:
            if result == "1-0":
                wins += 1
            elif result == "1/2-1/2":
                draws += 1
            elif result == "0-1":
                losses += 1
        elif black == name:
            if result == "0-1":
                wins += 1
            elif result == "1/2-1/2":
                draws += 1
            elif result == "1-0":
                losses += 1
    return wins, draws, losses


def elo_diff(score: float, n: int) -> float:
    """Elo difference from actual score `score` out of `n` games."""
    if score <= 0 or score >= n:
        return float("nan")
    p = score / n
    # -400 * log10(1/p - 1)
    return -400.0 * math.log10(1.0 / p - 1.0)


def elo_error_margin(score: float, n: int, z: float = 1.96) -> float:
    """95% confidence interval half-width for the Elo estimate."""
    if score <= 0 or score >= n:
        return float("nan")
    p = score / n
    stderr = math.sqrt(p * (1 - p) / n)
    # propagate through elo_diff
    dp = -400.0 / (math.log(10) * p * (1 - p))
    return z * abs(dp) * stderr


def main():
    if len(sys.argv) < 2:
        print(f"Usage: {sys.argv[0]} <pgn_file> [pgn_file ...]")
        sys.exit(1)

    print("\n" + "=" * 60)
    print("RustChess Elo estimate vs Stockfish skill levels")
    print("=" * 60)

    weighted_elo_sum = 0.0
    total_weight = 0.0
    all_rows = []

    for path in sys.argv[1:]:
        # Extract skill level from filename (e.g. sf_level0.pgn → 0)
        m = re.search(r'level(\d+)', path)
        if not m:
            print(f"Warning: could not parse skill level from {path}")
            continue
        level = int(m.group(1))
        ref_elo = SF_LEVEL_ELO.get(level)
        if ref_elo is None:
            print(f"Warning: unknown skill level {level}, skipping")
            continue

        games = parse_pgn_results(path)
        if not games:
            print(f"Warning: no games found in {path}")
            continue

        wins, draws, losses = score_for("RustChess", games)
        n = wins + draws + losses
        if n == 0:
            continue

        score = wins + 0.5 * draws
        diff = elo_diff(score, n)
        margin = elo_error_margin(score, n)
        estimated = ref_elo + diff

        all_rows.append((level, ref_elo, n, wins, draws, losses, score, diff, estimated, margin))

        # Weight by number of games for the combined estimate
        if not math.isnan(diff):
            weighted_elo_sum += estimated * n
            total_weight += n

    if not all_rows:
        print("No valid results found.")
        return

    print(f"\n{'Level':>6}  {'SF Elo':>7}  {'Games':>6}  {'W/D/L':>12}  {'Score%':>7}  {'Elo diff':>9}  {'Estimated':>10}  {'±95%CI':>7}")
    print("-" * 78)

    for level, ref_elo, n, wins, draws, losses, score, diff, estimated, margin in all_rows:
        pct = 100 * score / n
        diff_str = f"{diff:+.0f}" if not math.isnan(diff) else "  N/A"
        est_str  = f"{estimated:.0f}" if not math.isnan(estimated) else "  N/A"
        ci_str   = f"±{margin:.0f}" if not math.isnan(margin) else " N/A"
        print(f"{level:>6}  {ref_elo:>7}  {n:>6}  {wins:>4}/{draws:>3}/{losses:>4}  {pct:>6.1f}%  {diff_str:>9}  {est_str:>10}  {ci_str:>7}")

    if total_weight > 0:
        combined = weighted_elo_sum / total_weight
        print("-" * 78)
        print(f"\nCombined Elo estimate: {combined:.0f}")

    print("=" * 60 + "\n")


if __name__ == "__main__":
    main()
