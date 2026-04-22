use crate::attacks::{KNIGHT_ATTACKS, KING_ATTACKS, rook_attacks, bishop_attacks};
use crate::board::{Board, file_of, rank_of};
use crate::movegen::generate_moves;
use crate::types::*;

pub const INFINITY: i32  = 1_000_000;
pub const MATE_SCORE: i32 = 900_000;

// ── Material values (middlegame / endgame) ───────────────────────────────────

pub const MG_VALUES: [i32; 6] = [82, 337, 365, 477, 1025, 20000];
const EG_VALUE: [i32; 6] = [94, 281, 297, 512, 936,  20000];

// ── Piece-square tables (from White's perspective, rank 0 = rank 1) ──────────
// Format: rank 7 down to rank 0, file a–h.

#[rustfmt::skip]
const MG_PAWN_PST: [i32; 64] = [
     0,  0,  0,  0,  0,  0,  0,  0,
    98,134, 61, 95, 68,126, 34,-11,
    -6,  7, 26, 31, 65, 56, 25,-20,
   -14, 13,  6, 21, 23, 12, 17,-23,
   -27, -2, -5, 12, 17,  6, 10,-25,
   -26, -4, -4,-10,  3,  3, 33,-12,
   -35, -1,-20,-23,-15, 24, 38,-22,
     0,  0,  0,  0,  0,  0,  0,  0,
];

#[rustfmt::skip]
const EG_PAWN_PST: [i32; 64] = [
     0,  0,  0,  0,  0,  0,  0,  0,
   178,173,158,134,147,132,165,187,
    94,100, 85, 67, 56, 53, 82, 84,
    32, 24, 13,  5, -2,  4, 17, 17,
    13,  9,-3, -7, -7, -8,  3, -1,
     4,  7,-6,  1,  0, -5, -1, -8,
    13,  8,  8, 10, 13,  0,  2,-7,
     0,  0,  0,  0,  0,  0,  0,  0,
];

#[rustfmt::skip]
const MG_KNIGHT_PST: [i32; 64] = [
   -167,-89,-34,-49, 61,-97,-15,-107,
    -73,-41, 72, 36, 23, 62,  7, -17,
    -47, 60, 37, 65, 84,129, 73,  44,
     -9, 17, 19, 53, 37, 69, 18,  22,
    -13,  4, 16, 13, 28, 19, 21,  -8,
    -23, -9, 12, 10, 19, 17, 25, -16,
    -29,-53,-12, -3, -1, 18,-14, -19,
   -105,-21,-58,-33,-17,-28,-19, -23,
];

#[rustfmt::skip]
const EG_KNIGHT_PST: [i32; 64] = [
    -58,-38,-13,-28,-31,-27,-63,-99,
    -25, -8,-25, -2, -9,-25,-24,-52,
    -24,-20, 10,  9, -1, -9,-19,-41,
    -17,  3, 22, 22, 22, 11,  8,-18,
    -18, -6, 16, 25, 16, 17,  4,-18,
    -23,-3, -1, 15, 10, -3,-20,-22,
    -42,-20,-10, -5, -2,-20,-23,-44,
    -29,-51,-23,-15,-22,-18,-50,-64,
];

#[rustfmt::skip]
const MG_BISHOP_PST: [i32; 64] = [
    -29,  4,-82,-37,-25,-42,  7, -8,
    -26, 16,-18,-13, 30, 59, 18,-47,
    -16, 37, 43, 40, 35, 50, 37, -2,
     -4,  5, 19, 50, 37, 37,  7, -2,
     -6, 13, 13, 26, 34, 12, 10,  4,
      0, 15, 15, 15, 14, 27, 18, 10,
      4, 15, 16,  0,  7, 21, 33,  1,
    -33, -3,-14,-21,-13,-12,-39,-21,
];

#[rustfmt::skip]
const EG_BISHOP_PST: [i32; 64] = [
    -14,-21,-11, -8, -7, -9,-17,-24,
     -8, -4,  7,-12, -3,-13, -4,-14,
      2, -8,  0, -1, -2,  6,  0,  4,
     -3,  9, 12,  9, 14, 10,  3,  2,
     -6,  3, 13, 19,  7, 10, -3, -9,
    -12, -3,  8, 10, 13,  3, -7,-15,
    -14,-18, -7, -1,  4, -9,-15,-27,
    -23, -9,-23, -5, -9,-16, -5,-17,
];

#[rustfmt::skip]
const MG_ROOK_PST: [i32; 64] = [
     32, 42, 32, 51, 63,  9, 31, 43,
     27, 32, 58, 62, 80, 67, 26, 44,
     -5, 19, 26, 36, 17, 45, 61, 16,
    -24,-11,  7, 26, 24, 35, -8,-20,
    -36,-26,-12, -1,  9, -7,  6,-23,
    -45,-25,-16,-17,  3,  0, -5,-33,
    -44,-16,-20, -9, -1, 11, -6,-71,
    -19,-13,  1, 17, 16,  7,-37,-26,
];

#[rustfmt::skip]
const EG_ROOK_PST: [i32; 64] = [
     13, 10, 18, 15, 12, 12,  8,  5,
     11, 13, 13, 11, -3,  3,  8,  3,
      7,  7,  7,  5,  4, -3, -5, -3,
      4,  3, 13,  1,  2,  1, -1,  2,
      3,  5,  8,  4, -5, -6, -8,-11,
     -4,  0, -5, -1, -7,-12, -8,-16,
     -6, -6,  0,  2, -9, -9,-11, -3,
     -9,  2,  3, -1, -5,-13,  4,-20,
];

#[rustfmt::skip]
const MG_QUEEN_PST: [i32; 64] = [
    -28,  0, 29, 12, 59, 44, 43, 45,
    -24,-39, -5,  1,-16, 57, 28, 54,
    -13,-17,  7,  8, 29, 56, 47, 57,
    -27,-27,-16,-16, -1, 17, -2,  1,
     -9,-26, -9,-10, -2, -4,  3, -3,
    -14,  2,-11, -2, -5,  2, 14,  5,
    -35, -8, 11,  2,  8, 15, -3,  1,
     -1,-18, -9, 10,-15,-25,-31,-50,
];

#[rustfmt::skip]
const EG_QUEEN_PST: [i32; 64] = [
     -9, 22, 22, 27, 27, 19, 10, 20,
    -17, 20, 32, 41, 58, 25, 30,  0,
    -20,  6,  9, 49, 47, 35, 19,  9,
      3, 22, 24, 45, 57, 40, 57, 36,
    -18, 28, 19, 47, 31, 34, 39, 23,
    -16,-27, 15,  6,  9, 17, 10,  5,
    -22,-23,-30,-16,-16,-23,-36,-32,
    -33,-28,-22,-43, -5,-32,-20,-41,
];

#[rustfmt::skip]
const MG_KING_PST: [i32; 64] = [
    -65, 23, 16,-15,-56,-34,  2, 13,
     29, -1,-20, -7, -8, -4,-38,-29,
     -9, 24,  2,-16,-20,  6, 22,-22,
    -17,-20,-12,-27,-30,-25,-14,-36,
    -49, -1,-27,-39,-46,-44,-33,-51,
    -14,-14,-22,-46,-44,-30,-15,-27,
      1,  7, -8,-64,-43,-16,  9,  8,
    -15, 36, 12,-54,  8,-28, 24, 14,
];

#[rustfmt::skip]
const EG_KING_PST: [i32; 64] = [
    -74,-35,-18,-18,-11, 15,  4,-17,
    -12, 17, 14, 17, 17, 38, 23, 11,
     10, 17, 23, 15, 20, 45, 44, 13,
     -8, 22, 24, 27, 26, 33, 26,  3,
    -18, -4, 21, 24, 27, 23,  9,-11,
    -19, -3, 11, 21, 23, 16,  7, -9,
    -27,-11,  4, 13, 14,  4, -5,-17,
    -53,-34,-21,-11,-28,-14,-24,-43,
];

fn pst_index(sq: Square, color: Color) -> usize {
    if color == WHITE { (7 - rank_of(sq)) as usize * 8 + file_of(sq) as usize }
    else              { rank_of(sq) as usize * 8 + file_of(sq) as usize }
}

fn mg_pst(piece: Piece, sq: Square, color: Color) -> i32 {
    let i = pst_index(sq, color);
    match piece {
        Piece::Pawn   => MG_PAWN_PST[i],   Piece::Knight => MG_KNIGHT_PST[i],
        Piece::Bishop => MG_BISHOP_PST[i], Piece::Rook   => MG_ROOK_PST[i],
        Piece::Queen  => MG_QUEEN_PST[i],  Piece::King   => MG_KING_PST[i],
    }
}

fn eg_pst(piece: Piece, sq: Square, color: Color) -> i32 {
    let i = pst_index(sq, color);
    match piece {
        Piece::Pawn   => EG_PAWN_PST[i],   Piece::Knight => EG_KNIGHT_PST[i],
        Piece::Bishop => EG_BISHOP_PST[i], Piece::Rook   => EG_ROOK_PST[i],
        Piece::Queen  => EG_QUEEN_PST[i],  Piece::King   => EG_KING_PST[i],
    }
}

// Game phase: 0 = endgame, 24 = midgame
const PHASE_INC: [i32; 6] = [0, 1, 1, 2, 4, 0];

fn game_phase(board: &Board) -> i32 {
    let mut phase = 0i32;
    for c in 0..2 {
        phase += board.bb[c][Piece::Knight as usize].count_ones() as i32 * PHASE_INC[1];
        phase += board.bb[c][Piece::Bishop as usize].count_ones() as i32 * PHASE_INC[2];
        phase += board.bb[c][Piece::Rook   as usize].count_ones() as i32 * PHASE_INC[3];
        phase += board.bb[c][Piece::Queen  as usize].count_ones() as i32 * PHASE_INC[4];
    }
    phase.min(24)
}

// ── Pawn structure ───────────────────────────────────────────────────────────

// Passed pawn MG/EG bonuses by advancement rank (0=start, 5=one-step-from-promo)
const PASSED_MG: [i32; 8] = [0, 10, 15, 20, 30, 45, 70, 0];
const PASSED_EG: [i32; 8] = [0, 20, 35, 60, 100, 155, 220, 0];

fn pawn_structure_score(board: &Board, color: Color) -> (i32, i32) {
    let mut mg = 0i32;
    let mut eg = 0i32;

    let mut own_pawns = [0u8; 8];
    let mut opp_pawns = [0u8; 8];
    let mut own_bb = board.bb[color as usize][Piece::Pawn as usize];
    while own_bb != 0 {
        let sq = own_bb.trailing_zeros() as u8;
        own_bb &= own_bb - 1;
        own_pawns[file_of(sq) as usize] |= 1u8 << rank_of(sq);
    }
    let mut opp_bb = board.bb[(!color) as usize][Piece::Pawn as usize];
    while opp_bb != 0 {
        let sq = opp_bb.trailing_zeros() as u8;
        opp_bb &= opp_bb - 1;
        opp_pawns[file_of(sq) as usize] |= 1u8 << rank_of(sq);
    }

    for f in 0..8usize {
        if own_pawns[f] == 0 { continue; }
        let count = own_pawns[f].count_ones() as i32;

        // Doubled pawns
        if count > 1 { let pen = 20 * (count - 1); mg -= pen; eg -= pen * 3 / 2; }

        // Isolated pawns
        let has_neighbor = (f > 0 && own_pawns[f-1] != 0) || (f < 7 && own_pawns[f+1] != 0);
        if !has_neighbor { let pen = 15 * count; mg -= pen; eg -= pen; }

        // Backward pawn: no friendly pawn behind on adjacent files and stop square
        // is controlled by an enemy pawn.
        let mut pawns_on_file = own_pawns[f];
        while pawns_on_file != 0 {
            let r = pawns_on_file.trailing_zeros() as u8;
            pawns_on_file &= pawns_on_file - 1;

            let (behind_mask, stop_r) = if color == WHITE {
                ((1u8 << r).wrapping_sub(1), r.saturating_add(1))
            } else {
                (!((1u8 << (r + 1)).wrapping_sub(1)), r.saturating_sub(1))
            };
            // Backward: no friendly pawn on adjacent file at rank ≤ r (for white) / ≥ r (for black)
            let has_support = (f > 0 && own_pawns[f-1] & behind_mask != 0)
                           || (f < 7 && own_pawns[f+1] & behind_mask != 0);
            if !has_support && stop_r < 8 {
                // Only penalise if stop square attacked by enemy pawn
                let stop_attacked = (f > 0 && opp_pawns[f-1] & (1 << stop_r) != 0)
                                 || (f < 7 && opp_pawns[f+1] & (1 << stop_r) != 0);
                if stop_attacked {
                    mg -= 12;
                    eg -= 8;
                }
            }
        }

        for r in 0..8u8 {
            if own_pawns[f] & (1 << r) == 0 { continue; }
            let is_passed = if color == WHITE {
                let ahead: u8 = !(((1u8 << r).wrapping_sub(1)) | (1u8 << r));
                let blockers       = opp_pawns[f] & ahead;
                let left_blockers  = if f > 0 { opp_pawns[f-1] & ahead } else { 0 };
                let right_blockers = if f < 7 { opp_pawns[f+1] & ahead } else { 0 };
                blockers == 0 && left_blockers == 0 && right_blockers == 0
            } else {
                let behind: u8 = (1u8 << r).wrapping_sub(1);
                let blockers       = opp_pawns[f] & behind;
                let left_blockers  = if f > 0 { opp_pawns[f-1] & behind } else { 0 };
                let right_blockers = if f < 7 { opp_pawns[f+1] & behind } else { 0 };
                blockers == 0 && left_blockers == 0 && right_blockers == 0
            };
            if is_passed {
                let advance = if color == WHITE { r as usize } else { (7 - r) as usize };
                mg += PASSED_MG[advance];
                eg += PASSED_EG[advance];
            }
        }
    }
    (mg, eg)
}

// ── King safety (middlegame) ─────────────────────────────────────────────────

fn king_safety_mg(board: &Board, color: Color) -> i32 {
    let king_sq = board.king_square(color);
    let kf = file_of(king_sq);
    let kr = rank_of(king_sq);
    let own_pawns = board.bb[color as usize][Piece::Pawn as usize];
    let mut score = 0i32;

    let (r1, r2) = if color == WHITE {
        (kr.saturating_add(1), kr.saturating_add(2))
    } else {
        (kr.saturating_sub(1), kr.saturating_sub(2))
    };

    for df in [0u8, 1, 7] { // offsets 0, +1, -1 (wrapping handled by file check)
        let sf = match df {
            0 => kf,
            1 => if kf < 7 { kf + 1 } else { continue },
            _ => if kf > 0 { kf - 1 } else { continue },
        };
        let has_r1 = r1 != kr && own_pawns & (1u64 << (r1 * 8 + sf)) != 0;
        let has_r2 = r2 != kr && r2 < 8 && own_pawns & (1u64 << (r2 * 8 + sf)) != 0;
        if !has_r1 && !has_r2 { score -= 30; }
        else if !has_r1        { score -= 15; }
    }

    score
}

// ── Mobility (O(1) via attack bitboards) ─────────────────────────────────────

fn mobility_score(board: &Board, color: Color) -> i32 {
    let c = color as usize;
    let occ = board.occupied;
    // Squares occupied by own pieces — can't move there
    let own = board.bb[c][0] | board.bb[c][1] | board.bb[c][2]
            | board.bb[c][3] | board.bb[c][4] | board.bb[c][5];

    let mut score = 0i32;

    let mut knights = board.bb[c][Piece::Knight as usize];
    while knights != 0 {
        let sq = knights.trailing_zeros() as u8;
        knights &= knights - 1;
        let mob = (KNIGHT_ATTACKS[sq as usize] & !own).count_ones() as i32;
        score += mob * 4;
    }

    let mut bishops = board.bb[c][Piece::Bishop as usize];
    while bishops != 0 {
        let sq = bishops.trailing_zeros() as u8;
        bishops &= bishops - 1;
        let mob = (bishop_attacks(sq, occ) & !own).count_ones() as i32;
        score += mob * 4;
    }

    let mut rooks = board.bb[c][Piece::Rook as usize];
    while rooks != 0 {
        let sq = rooks.trailing_zeros() as u8;
        rooks &= rooks - 1;
        let mob = (rook_attacks(sq, occ) & !own).count_ones() as i32;
        score += mob * 3;
    }

    let mut queens = board.bb[c][Piece::Queen as usize];
    while queens != 0 {
        let sq = queens.trailing_zeros() as u8;
        queens &= queens - 1;
        let mob = (bishop_attacks(sq, occ) | rook_attacks(sq, occ)) & !own;
        score += mob.count_ones() as i32;
    }

    score
}

// ── Rook on open / semi-open file ────────────────────────────────────────────

const FILE_BB: [u64; 8] = {
    let mut t = [0u64; 8];
    let mut f = 0usize;
    while f < 8 {
        let mut r = 0usize;
        while r < 8 { t[f] |= 1u64 << (r * 8 + f); r += 1; }
        f += 1;
    }
    t
};

fn rook_file_bonus(board: &Board, color: Color) -> i32 {
    let c = color as usize;
    let own_pawns_bb  = board.bb[c][Piece::Pawn as usize];
    let opp_pawns_bb  = board.bb[c ^ 1][Piece::Pawn as usize];
    let mut score = 0i32;
    let mut rooks = board.bb[c][Piece::Rook as usize];
    while rooks != 0 {
        let sq = rooks.trailing_zeros() as u8;
        rooks &= rooks - 1;
        let file_mask = FILE_BB[file_of(sq) as usize];
        let own_pawn = own_pawns_bb & file_mask != 0;
        let opp_pawn = opp_pawns_bb & file_mask != 0;
        if !own_pawn && !opp_pawn { score += 25; }
        else if !own_pawn         { score += 12; }
    }
    score
}

// ── King attack scoring ───────────────────────────────────────────────────────
// Count enemy pieces attacking the zone around our king; penalize heavily when
// multiple attackers converge (danger grows non-linearly).

fn king_attack_score(board: &Board, color: Color) -> i32 {
    let king_sq = board.king_square(color);
    // King zone: the 8 squares around the king plus the king square itself
    let zone = KING_ATTACKS[king_sq as usize] | (1u64 << king_sq);

    let opp = (!color) as usize;
    let occ = board.occupied;
    let mut attack_units = 0i32;
    let mut num_attackers = 0i32;

    let mut knights = board.bb[opp][Piece::Knight as usize];
    while knights != 0 {
        let sq = knights.trailing_zeros() as u8;
        knights &= knights - 1;
        if KNIGHT_ATTACKS[sq as usize] & zone != 0 { attack_units += 2; num_attackers += 1; }
    }
    let mut bishops = board.bb[opp][Piece::Bishop as usize];
    while bishops != 0 {
        let sq = bishops.trailing_zeros() as u8;
        bishops &= bishops - 1;
        if bishop_attacks(sq, occ) & zone != 0 { attack_units += 2; num_attackers += 1; }
    }
    let mut rooks = board.bb[opp][Piece::Rook as usize];
    while rooks != 0 {
        let sq = rooks.trailing_zeros() as u8;
        rooks &= rooks - 1;
        if rook_attacks(sq, occ) & zone != 0 { attack_units += 3; num_attackers += 1; }
    }
    let mut queens = board.bb[opp][Piece::Queen as usize];
    while queens != 0 {
        let sq = queens.trailing_zeros() as u8;
        queens &= queens - 1;
        if (bishop_attacks(sq, occ) | rook_attacks(sq, occ)) & zone != 0 {
            attack_units += 5; num_attackers += 1;
        }
    }

    if num_attackers < 2 { return 0; }
    -(attack_units * attack_units / 4)
}

// ── Rook on 7th rank ─────────────────────────────────────────────────────────

fn rook_seventh_bonus(board: &Board, color: Color) -> i32 {
    let rank7 = if color == WHITE { 6u8 } else { 1u8 };
    let rank7_mask: u64 = 0xFFu64 << (rank7 * 8);
    let c = color as usize;
    let count = (board.bb[c][Piece::Rook as usize] & rank7_mask).count_ones() as i32;
    count * 20
}

// ── Knight outpost ────────────────────────────────────────────────────────────
// A knight on an advanced square that cannot be attacked by an enemy pawn.

fn knight_outpost_score(board: &Board, color: Color) -> i32 {
    use crate::attacks::PAWN_ATTACKS;
    let c = color as usize;
    let opp_pawns = board.bb[c ^ 1][Piece::Pawn as usize];
    let mut score = 0i32;
    let mut knights = board.bb[c][Piece::Knight as usize];
    while knights != 0 {
        let sq = knights.trailing_zeros() as u8;
        knights &= knights - 1;
        let rank = rank_of(sq);
        // Outpost ranks: 4-6 (indices 3-5) for white, 2-4 (indices 2-4) for black
        let on_outpost_rank = if color == WHITE { rank >= 3 && rank <= 5 }
                              else              { rank >= 2 && rank <= 4 };
        if !on_outpost_rank { continue; }
        // PAWN_ATTACKS[c][sq] = squares that a pawn of `color` on sq would attack;
        // these are exactly the squares enemy pawns must occupy to attack sq.
        if PAWN_ATTACKS[c][sq as usize] & opp_pawns == 0 {
            let advance = if color == WHITE { rank.saturating_sub(3) } else { 5u8.saturating_sub(rank) };
            score += 10 + advance as i32 * 5;
        }
    }
    score
}

// ── Main evaluation ───────────────────────────────────────────────────────────

pub fn evaluate(board: &Board) -> i32 {
    let phase = game_phase(board);

    let mut mg = [0i32; 2];
    let mut eg = [0i32; 2];

    // Iterate pieces via bitboard pop_lsb — avoids scanning 64 empty squares
    for c in 0..2usize {
        let color: Color = c != 0;
        for p in 0..6usize {
            let piece = [Piece::Pawn, Piece::Knight, Piece::Bishop,
                         Piece::Rook, Piece::Queen,  Piece::King][p];
            let mut bb = board.bb[c][p];
            while bb != 0 {
                let sq = bb.trailing_zeros() as u8;
                bb &= bb - 1;
                mg[c] += MG_VALUES[p] + mg_pst(piece, sq, color);
                eg[c] += EG_VALUE[p]  + eg_pst(piece, sq, color);
            }
        }
    }

    // Pawn structure
    let (pawn_mg_w, pawn_eg_w) = pawn_structure_score(board, WHITE);
    let (pawn_mg_b, pawn_eg_b) = pawn_structure_score(board, BLACK);
    mg[0] += pawn_mg_w; eg[0] += pawn_eg_w;
    mg[1] += pawn_mg_b; eg[1] += pawn_eg_b;

    // Bishop pair bonus (O(1) via count_ones)
    if board.bb[0][Piece::Bishop as usize].count_ones() >= 2 { mg[0] += 30; eg[0] += 50; }
    if board.bb[1][Piece::Bishop as usize].count_ones() >= 2 { mg[1] += 30; eg[1] += 50; }

    // King safety: pawn shield (MG) + king attack penalty (MG)
    mg[0] += king_safety_mg(board, WHITE) + king_attack_score(board, WHITE);
    mg[1] += king_safety_mg(board, BLACK) + king_attack_score(board, BLACK);

    // Mobility (more important in MG)
    let mob_w = mobility_score(board, WHITE);
    let mob_b = mobility_score(board, BLACK);
    mg[0] += mob_w;
    mg[1] += mob_b;
    eg[0] += mob_w / 2;
    eg[1] += mob_b / 2;

    // Rook on open/semi-open file
    let rook_w = rook_file_bonus(board, WHITE);
    let rook_b = rook_file_bonus(board, BLACK);
    mg[0] += rook_w; eg[0] += rook_w;
    mg[1] += rook_b; eg[1] += rook_b;

    // Rook on 7th rank (MG bonus)
    mg[0] += rook_seventh_bonus(board, WHITE);
    mg[1] += rook_seventh_bonus(board, BLACK);

    // Knight outpost (MG + EG)
    let out_w = knight_outpost_score(board, WHITE);
    let out_b = knight_outpost_score(board, BLACK);
    mg[0] += out_w; eg[0] += out_w / 2;
    mg[1] += out_b; eg[1] += out_b / 2;

    // Rook behind passed pawn (EG bonus)
    eg[0] += rook_behind_passer(board, WHITE);
    eg[1] += rook_behind_passer(board, BLACK);

    // King proximity to passed pawns (EG only)
    eg[0] += king_passer_distance(board, WHITE);
    eg[1] += king_passer_distance(board, BLACK);

    // Tapered score: interpolate between MG and EG
    let mg_score = mg[0] - mg[1];
    let eg_score = eg[0] - eg[1];
    let mut score = (mg_score * phase + eg_score * (24 - phase)) / 24;

    // Small tempo bonus for the side to move (having the move is worth ~10cp in MG)
    score += (10 * phase + 5 * (24 - phase)) / 24;

    if board.side_to_move == WHITE { score } else { -score }
}

// ── King proximity to passed pawns (EG) ──────────────────────────────────────
// Reward our king being close to our passed pawns (escort them to promotion).
// Penalise our king being far from enemy passed pawns (fail to stop them).

fn king_passer_distance(board: &Board, color: Color) -> i32 {
    let c = color as usize;
    let opp_c = c ^ 1;
    let our_king  = board.king_square(color);
    let their_king = board.king_square(!color);
    let ok_f = file_of(our_king)   as i32;
    let ok_r = rank_of(our_king)   as i32;
    let tk_f = file_of(their_king) as i32;
    let tk_r = rank_of(their_king) as i32;

    let mut score = 0i32;
    let opp_pawns_bb = board.bb[opp_c][Piece::Pawn as usize];

    // For each own passed pawn: bonus for our king being close, penalty for their king being close
    let mut own_pawns_bb = board.bb[c][Piece::Pawn as usize];
    while own_pawns_bb != 0 {
        let sq = own_pawns_bb.trailing_zeros() as u8;
        own_pawns_bb &= own_pawns_bb - 1;
        let f = file_of(sq) as usize;
        let r = rank_of(sq);
        // Quick passed pawn check (same logic as pawn_structure_score)
        let (ahead_mask, left_mask, right_mask) = if color == WHITE {
            let am: u8 = !((1u8 << r).wrapping_sub(1) | (1u8 << r));
            let lm: u8 = if f > 0 { am } else { 0 };
            let rm: u8 = if f < 7 { am } else { 0 };
            let opp_f  = |ff: usize| (opp_pawns_bb >> (ff * 8)) as u8;
            let blocked = opp_f(f) & am != 0
                       || (f > 0 && opp_f(f-1) & lm != 0)
                       || (f < 7 && opp_f(f+1) & rm != 0);
            if blocked { continue; }
            (am, lm, rm)
        } else {
            let am: u8 = (1u8 << r).wrapping_sub(1);
            let lm: u8 = if f > 0 { am } else { 0 };
            let rm: u8 = if f < 7 { am } else { 0 };
            let opp_f  = |ff: usize| (opp_pawns_bb >> (ff * 8)) as u8;
            let blocked = opp_f(f) & am != 0
                       || (f > 0 && opp_f(f-1) & lm != 0)
                       || (f < 7 && opp_f(f+1) & rm != 0);
            if blocked { continue; }
            (am, lm, rm)
        };
        let _ = (ahead_mask, left_mask, right_mask); // silence unused warnings

        let pf = f as i32;
        let pr = r as i32;
        // Our king distance to pawn
        let our_dist   = (ok_f - pf).abs() + (ok_r - pr).abs();
        // Their king distance to pawn
        let their_dist = (tk_f - pf).abs() + (tk_r - pr).abs();

        // Reward our king being near our passed pawn, penalise their king being nearer
        score += (their_dist - our_dist) * 5;
    }
    score
}

// ── Rook behind passed pawn ───────────────────────────────────────────────────

fn rook_behind_passer(board: &Board, color: Color) -> i32 {
    let c = color as usize;
    let rooks = board.bb[c][Piece::Rook as usize];
    if rooks == 0 { return 0; }
    let opp_pawns_bb = board.bb[c ^ 1][Piece::Pawn as usize];
    let own_pawns_bb = board.bb[c][Piece::Pawn as usize];
    let mut score = 0i32;
    // Recompute passed pawns quickly
    let mut pawns = own_pawns_bb;
    while pawns != 0 {
        let sq = pawns.trailing_zeros() as u8;
        pawns &= pawns - 1;
        let f = file_of(sq);
        let r = rank_of(sq);
        let is_passed = if color == WHITE {
            let ahead: u8 = !(((1u8 << r).wrapping_sub(1)) | (1u8 << r));
            let opp_file  = (opp_pawns_bb >> (f * 8)) as u8; // not correct — pawns are row-major
            // Use bitboard file mask approach
            let file_mask = FILE_BB[f as usize];
            let left_mask  = if f > 0 { FILE_BB[(f-1) as usize] } else { 0 };
            let right_mask = if f < 7 { FILE_BB[(f+1) as usize] } else { 0 };
            let ahead_rank_mask: u64 = !((1u64 << ((r as u64 + 1) * 8)).wrapping_sub(1));
            let blockers = opp_pawns_bb & (file_mask | left_mask | right_mask) & ahead_rank_mask;
            let _ = opp_file; let _ = ahead;
            blockers == 0
        } else {
            let behind_rank_mask: u64 = (1u64 << (r as u64 * 8)).wrapping_sub(1);
            let file_mask  = FILE_BB[f as usize];
            let left_mask  = if f > 0 { FILE_BB[(f-1) as usize] } else { 0 };
            let right_mask = if f < 7 { FILE_BB[(f+1) as usize] } else { 0 };
            let blockers = opp_pawns_bb & (file_mask | left_mask | right_mask) & behind_rank_mask;
            blockers == 0
        };
        if !is_passed { continue; }
        // Check if own rook is behind this passer (same file, "behind" = lower rank for white)
        let file_rooks = rooks & FILE_BB[f as usize];
        if file_rooks == 0 { continue; }
        let has_rook_behind = if color == WHITE {
            let below_mask: u64 = (1u64 << (r as u64 * 8)).wrapping_sub(1);
            file_rooks & below_mask != 0
        } else {
            let above_mask: u64 = !((1u64 << ((r as u64 + 1) * 8)).wrapping_sub(1));
            file_rooks & above_mask != 0
        };
        if has_rook_behind { score += 20; }
    }
    score
}

// ── Static Exchange Evaluation ────────────────────────────────────────────────

pub fn see(board: &Board, mv: crate::types::Move) -> i32 {
    use crate::attacks::{KNIGHT_ATTACKS, KING_ATTACKS, PAWN_ATTACKS, rook_attacks, bishop_attacks};
    use crate::types::MoveKind;

    let to   = mv.to;
    let from = mv.from;

    let moving = match board.piece_at(from) { Some(cp) => cp, None => return 0 };
    let init_val = mv.promotion_piece()
        .map_or(MG_VALUES[moving.piece as usize], |p| MG_VALUES[p as usize]);
    let target_val = if mv.kind == MoveKind::EnPassant {
        MG_VALUES[Piece::Pawn as usize]
    } else {
        match board.piece_at(to) { Some(cp) => MG_VALUES[cp.piece as usize], None => return 0 }
    };

    let mut occ = board.occupied & !(1u64 << from);
    if mv.kind == MoveKind::EnPassant {
        let ep_sq = if moving.color == WHITE { to - 8 } else { to + 8 };
        occ &= !(1u64 << ep_sq);
    }

    let bb = &board.bb;
    let find_lva = |sq: u8, side: usize, occ: u64| -> Option<(u8, i32)> {
        let diag = bishop_attacks(sq, occ);
        let orth = rook_attacks(sq, occ);
        let atts = (PAWN_ATTACKS[side ^ 1][sq as usize] & bb[side][Piece::Pawn as usize])
                 | (KNIGHT_ATTACKS[sq as usize]          & bb[side][Piece::Knight as usize])
                 | (diag                                  & bb[side][Piece::Bishop as usize])
                 | (orth                                  & bb[side][Piece::Rook as usize])
                 | ((diag | orth)                         & bb[side][Piece::Queen as usize])
                 | (KING_ATTACKS[sq as usize]             & bb[side][Piece::King as usize]);
        let avail = atts & occ;
        for p in [Piece::Pawn, Piece::Knight, Piece::Bishop, Piece::Rook, Piece::Queen, Piece::King] {
            let mask = bb[side][p as usize] & avail;
            if mask != 0 { return Some((mask.trailing_zeros() as u8, MG_VALUES[p as usize])); }
        }
        None
    };

    // Recursive SEE with bitboard LVA (same logic as old recursive version)
    fn rec(sq: u8, on_sq_val: i32, side: usize, occ: u64,
           find_lva: &dyn Fn(u8, usize, u64) -> Option<(u8, i32)>) -> i32 {
        match find_lva(sq, side, occ) {
            None => 0,
            Some((lva_sq, lva_val)) => {
                let new_occ = occ & !(1u64 << lva_sq);
                let gain = on_sq_val - rec(sq, lva_val, side ^ 1, new_occ, find_lva);
                gain.max(0)
            }
        }
    }

    let recapture = rec(to, init_val, (!moving.color) as usize, occ, &find_lva);
    target_val - recapture
}

pub fn is_game_over(board: &Board) -> Option<GameResult> {
    let moves = generate_moves(board);
    if moves.is_empty() {
        if crate::movegen::is_in_check(board) {
            Some(GameResult::Checkmate)
        } else {
            Some(GameResult::Stalemate)
        }
    } else if board.halfmove_clock >= 100 {
        Some(GameResult::FiftyMoveRule)
    } else {
        None
    }
}

pub enum GameResult { Checkmate, Stalemate, FiftyMoveRule }
