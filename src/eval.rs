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
    let mut phase = 0;
    for sq in 0..64u8 {
        if let Some(cp) = board.piece_at(sq) {
            phase += PHASE_INC[cp.piece as usize];
        }
    }
    phase.min(24)
}

// ── Pawn structure ───────────────────────────────────────────────────────────

fn pawn_structure_score(board: &Board, color: Color) -> i32 {
    let mut score = 0i32;

    let mut own_pawns = [0u8; 8];
    let mut opp_pawns = [0u8; 8];
    for sq in 0..64u8 {
        if let Some(cp) = board.piece_at(sq) {
            if cp.piece == Piece::Pawn {
                let f = file_of(sq) as usize;
                let r = rank_of(sq);
                if cp.color == color { own_pawns[f] |= 1 << r; }
                else                 { opp_pawns[f] |= 1 << r; }
            }
        }
    }

    for f in 0..8usize {
        if own_pawns[f] == 0 { continue; }
        let count = own_pawns[f].count_ones() as i32;

        if count > 1 { score -= 20 * (count - 1); }

        let has_neighbor = (f > 0 && own_pawns[f-1] != 0) || (f < 7 && own_pawns[f+1] != 0);
        if !has_neighbor { score -= 15 * count; }

        for r in 0..8u8 {
            if own_pawns[f] & (1 << r) == 0 { continue; }
            let is_passed = if color == WHITE {
                let ahead_mask: u8 = !((1u8 << (r + 1)).wrapping_sub(1) | (1u8 << (r + 1)).wrapping_sub(1)) & 0xFF;
                let ahead: u8 = !(((1u8 << r).wrapping_sub(1)) | (1u8 << r));
                let blockers = opp_pawns[f] & ahead;
                let left_blockers  = if f > 0 { opp_pawns[f-1] & ahead } else { 0 };
                let right_blockers = if f < 7 { opp_pawns[f+1] & ahead } else { 0 };
                let _ = ahead_mask;
                blockers == 0 && left_blockers == 0 && right_blockers == 0
            } else {
                let behind: u8 = (1u8 << r).wrapping_sub(1);
                let blockers       = opp_pawns[f] & behind;
                let left_blockers  = if f > 0 { opp_pawns[f-1] & behind } else { 0 };
                let right_blockers = if f < 7 { opp_pawns[f+1] & behind } else { 0 };
                blockers == 0 && left_blockers == 0 && right_blockers == 0
            };
            if is_passed {
                let advance = if color == WHITE { r } else { 7 - r };
                score += 10 + advance as i32 * 15;
            }
        }
    }
    score
}

// ── King safety (middlegame) ─────────────────────────────────────────────────

fn king_safety_mg(board: &Board, color: Color) -> i32 {
    let king_sq = match (0..64u8).find(|&sq| {
        board.piece_at(sq).map_or(false, |cp| cp.color == color && cp.piece == Piece::King)
    }) {
        Some(s) => s,
        None => return 0,
    };

    let kf = file_of(king_sq) as i32;
    let kr = rank_of(king_sq) as i32;
    let dir: i32 = if color == WHITE { 1 } else { -1 };
    let mut score = 0i32;

    // Pawn shield: check 3 files around king for own pawns on the 2 ranks ahead
    for df in [-1i32, 0, 1] {
        let sf = kf + df;
        if sf < 0 || sf > 7 { continue; }

        let r1 = kr + dir;
        let r2 = kr + dir * 2;

        let has_r1 = r1 >= 0 && r1 < 8 && {
            let sq = (r1 * 8 + sf) as u8;
            board.piece_at(sq).map_or(false, |cp| cp.color == color && cp.piece == Piece::Pawn)
        };
        let has_r2 = r2 >= 0 && r2 < 8 && {
            let sq = (r2 * 8 + sf) as u8;
            board.piece_at(sq).map_or(false, |cp| cp.color == color && cp.piece == Piece::Pawn)
        };

        if !has_r1 && !has_r2 { score -= 30; }
        else if !has_r1        { score -= 15; }
    }

    score
}

// ── Mobility ─────────────────────────────────────────────────────────────────

fn sliding_mobility(board: &Board, sq: Square, color: Color, dirs: &[(i32, i32)]) -> i32 {
    let f = file_of(sq) as i32;
    let r = rank_of(sq) as i32;
    let mut count = 0i32;
    for &(df, dr) in dirs {
        let (mut cf, mut cr) = (f + df, r + dr);
        while cf >= 0 && cf < 8 && cr >= 0 && cr < 8 {
            let csq = (cr * 8 + cf) as u8;
            match board.piece_at(csq) {
                None => { count += 1; cf += df; cr += dr; }
                Some(cp) => { if cp.color != color { count += 1; } break; }
            }
        }
    }
    count
}

fn piece_mobility(board: &Board, sq: Square, color: Color, piece: Piece) -> i32 {
    match piece {
        Piece::Knight => {
            let f = file_of(sq) as i32;
            let r = rank_of(sq) as i32;
            [(-2i32,-1i32),(-2,1),(-1,-2),(-1,2),(1,-2),(1,2),(2,-1),(2,1)]
                .iter()
                .filter(|&&(df, dr)| {
                    let (nf, nr) = (f + df, r + dr);
                    if nf < 0 || nf >= 8 || nr < 0 || nr >= 8 { return false; }
                    let nsq = (nr * 8 + nf) as u8;
                    board.piece_at(nsq).map_or(true, |cp| cp.color != color)
                })
                .count() as i32
        }
        Piece::Bishop => sliding_mobility(board, sq, color, &[(-1,-1),(-1,1),(1,-1),(1,1)]),
        Piece::Rook   => sliding_mobility(board, sq, color, &[(-1,0),(1,0),(0,-1),(0,1)]),
        Piece::Queen  => sliding_mobility(board, sq, color,
            &[(-1,-1),(-1,0),(-1,1),(0,-1),(0,1),(1,-1),(1,0),(1,1)]),
        _ => 0,
    }
}

fn mobility_score(board: &Board, color: Color) -> i32 {
    let mut score = 0i32;
    for sq in 0..64u8 {
        if let Some(cp) = board.piece_at(sq) {
            if cp.color != color { continue; }
            let mob = piece_mobility(board, sq, color, cp.piece);
            score += match cp.piece {
                Piece::Knight => mob * 4,
                Piece::Bishop => mob * 4,
                Piece::Rook   => mob * 3,
                Piece::Queen  => mob * 1,
                _ => 0,
            };
        }
    }
    score
}

// ── Rook on open / semi-open file ────────────────────────────────────────────

fn rook_file_bonus(board: &Board, color: Color) -> i32 {
    let mut score = 0i32;
    for sq in 0..64u8 {
        if let Some(cp) = board.piece_at(sq) {
            if cp.color != color || cp.piece != Piece::Rook { continue; }
            let f = file_of(sq);
            let own_pawn = (0..8u8).any(|r| {
                let s = r * 8 + f;
                board.piece_at(s).map_or(false, |p| p.color == color && p.piece == Piece::Pawn)
            });
            let opp_pawn = (0..8u8).any(|r| {
                let s = r * 8 + f;
                board.piece_at(s).map_or(false, |p| p.color != color && p.piece == Piece::Pawn)
            });
            if !own_pawn && !opp_pawn { score += 25; }
            else if !own_pawn         { score += 12; }
        }
    }
    score
}

// ── Main evaluation ───────────────────────────────────────────────────────────

pub fn evaluate(board: &Board) -> i32 {
    let phase = game_phase(board);

    let mut mg = [0i32; 2];
    let mut eg = [0i32; 2];

    for sq in 0..64u8 {
        if let Some(cp) = board.piece_at(sq) {
            let c = cp.color as usize;
            mg[c] += MG_VALUES[cp.piece as usize] + mg_pst(cp.piece, sq, cp.color);
            eg[c] += EG_VALUE[cp.piece as usize] + eg_pst(cp.piece, sq, cp.color);
        }
    }

    // Pawn structure
    let pawn_w = pawn_structure_score(board, WHITE);
    let pawn_b = pawn_structure_score(board, BLACK);
    mg[0] += pawn_w; eg[0] += pawn_w;
    mg[1] += pawn_b; eg[1] += pawn_b;

    // Bishop pair bonus
    let (mut wb, mut bb) = (0, 0);
    for sq in 0..64u8 {
        if let Some(cp) = board.piece_at(sq) {
            if cp.piece == Piece::Bishop {
                if cp.color == WHITE { wb += 1; } else { bb += 1; }
            }
        }
    }
    if wb >= 2 { mg[0] += 30; eg[0] += 50; }
    if bb >= 2 { mg[1] += 30; eg[1] += 50; }

    // King safety (MG only — open king is dangerous in middlegame)
    mg[0] += king_safety_mg(board, WHITE);
    mg[1] += king_safety_mg(board, BLACK);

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

    // Tapered score: interpolate between MG and EG
    let mg_score = mg[0] - mg[1];
    let eg_score = eg[0] - eg[1];
    let score = (mg_score * phase + eg_score * (24 - phase)) / 24;

    if board.side_to_move == WHITE { score } else { -score }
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
