use crate::board::{Board, file_of, rank_of, sq};
use crate::types::*;

pub fn generate_moves(board: &Board) -> Vec<Move> {
    let mut moves = Vec::with_capacity(64);
    let us = board.side_to_move;

    for from in 0..64u8 {
        if let Some(cp) = board.piece_at(from) {
            if cp.color != us {
                continue;
            }
            match cp.piece {
                Piece::Pawn => gen_pawn_moves(board, from, us, &mut moves),
                Piece::Knight => gen_knight_moves(board, from, us, &mut moves),
                Piece::Bishop => gen_sliding_moves(board, from, us, &BISHOP_DIRS, &mut moves),
                Piece::Rook => gen_sliding_moves(board, from, us, &ROOK_DIRS, &mut moves),
                Piece::Queen => {
                    gen_sliding_moves(board, from, us, &BISHOP_DIRS, &mut moves);
                    gen_sliding_moves(board, from, us, &ROOK_DIRS, &mut moves);
                }
                Piece::King => gen_king_moves(board, from, us, &mut moves),
            }
        }
    }

    // Filter out moves that leave our king in check
    moves.retain(|&mv| {
        let after = board.make_move(mv);
        let king_sq = after.king_square(us);
        !is_attacked(&after, king_sq, !us)
    });

    moves
}

pub fn is_attacked(board: &Board, sq_idx: Square, by: Color) -> bool {
    // Pawn attacks
    let rank = rank_of(sq_idx);
    let file = file_of(sq_idx);
    if by == WHITE {
        // White pawns attack upward: check if there's a white pawn at (file±1, rank-1)
        if rank > 0 {
            if file > 0 {
                let s = sq(file - 1, rank - 1);
                if let Some(cp) = board.piece_at(s) {
                    if cp.color == WHITE && cp.piece == Piece::Pawn {
                        return true;
                    }
                }
            }
            if file < 7 {
                let s = sq(file + 1, rank - 1);
                if let Some(cp) = board.piece_at(s) {
                    if cp.color == WHITE && cp.piece == Piece::Pawn {
                        return true;
                    }
                }
            }
        }
    } else {
        // Black pawns attack downward
        if rank < 7 {
            if file > 0 {
                let s = sq(file - 1, rank + 1);
                if let Some(cp) = board.piece_at(s) {
                    if cp.color == BLACK && cp.piece == Piece::Pawn {
                        return true;
                    }
                }
            }
            if file < 7 {
                let s = sq(file + 1, rank + 1);
                if let Some(cp) = board.piece_at(s) {
                    if cp.color == BLACK && cp.piece == Piece::Pawn {
                        return true;
                    }
                }
            }
        }
    }

    // Knight attacks
    for &(df, dr) in &KNIGHT_MOVES {
        let nf = file as i8 + df;
        let nr = rank as i8 + dr;
        if nf >= 0 && nf < 8 && nr >= 0 && nr < 8 {
            if let Some(cp) = board.piece_at(sq(nf as u8, nr as u8)) {
                if cp.color == by && cp.piece == Piece::Knight {
                    return true;
                }
            }
        }
    }

    // Bishop/Queen diagonal attacks
    for &(df, dr) in &BISHOP_DIRS {
        let mut f = file as i8 + df;
        let mut r = rank as i8 + dr;
        while f >= 0 && f < 8 && r >= 0 && r < 8 {
            if let Some(cp) = board.piece_at(sq(f as u8, r as u8)) {
                if cp.color == by && (cp.piece == Piece::Bishop || cp.piece == Piece::Queen) {
                    return true;
                }
                break;
            }
            f += df;
            r += dr;
        }
    }

    // Rook/Queen straight attacks
    for &(df, dr) in &ROOK_DIRS {
        let mut f = file as i8 + df;
        let mut r = rank as i8 + dr;
        while f >= 0 && f < 8 && r >= 0 && r < 8 {
            if let Some(cp) = board.piece_at(sq(f as u8, r as u8)) {
                if cp.color == by && (cp.piece == Piece::Rook || cp.piece == Piece::Queen) {
                    return true;
                }
                break;
            }
            f += df;
            r += dr;
        }
    }

    // King attacks
    for &(df, dr) in &KING_DIRS {
        let nf = file as i8 + df;
        let nr = rank as i8 + dr;
        if nf >= 0 && nf < 8 && nr >= 0 && nr < 8 {
            if let Some(cp) = board.piece_at(sq(nf as u8, nr as u8)) {
                if cp.color == by && cp.piece == Piece::King {
                    return true;
                }
            }
        }
    }

    false
}

pub fn is_in_check(board: &Board) -> bool {
    let king_sq = board.king_square(board.side_to_move);
    is_attacked(board, king_sq, !board.side_to_move)
}

fn gen_pawn_moves(board: &Board, from: Square, color: Color, moves: &mut Vec<Move>) {
    let file = file_of(from);
    let rank = rank_of(from);

    let (dir, start_rank, promo_rank): (i8, u8, u8) = if color == WHITE {
        (1, 1, 6)
    } else {
        (-1, 6, 1)
    };

    let one_ahead_rank = rank as i8 + dir;
    if one_ahead_rank < 0 || one_ahead_rank > 7 {
        return;
    }
    let one_ahead = sq(file, one_ahead_rank as u8);

    if board.piece_at(one_ahead).is_none() {
        if rank == promo_rank {
            moves.push(Move::new(from, one_ahead, MoveKind::PromoteQueen));
            moves.push(Move::new(from, one_ahead, MoveKind::PromoteRook));
            moves.push(Move::new(from, one_ahead, MoveKind::PromoteBishop));
            moves.push(Move::new(from, one_ahead, MoveKind::PromoteKnight));
        } else {
            moves.push(Move::new(from, one_ahead, MoveKind::Quiet));
            if rank == start_rank {
                let two_ahead = sq(file, (rank as i8 + 2 * dir) as u8);
                if board.piece_at(two_ahead).is_none() {
                    moves.push(Move::new(from, two_ahead, MoveKind::DoublePush));
                }
            }
        }
    }

    // Captures
    for df in [-1i8, 1] {
        let cf = file as i8 + df;
        if cf < 0 || cf > 7 {
            continue;
        }
        let cap_sq = sq(cf as u8, one_ahead_rank as u8);
        if let Some(cp) = board.piece_at(cap_sq) {
            if cp.color != color {
                if rank == promo_rank {
                    moves.push(Move::new(from, cap_sq, MoveKind::PromoteCaptureQueen));
                    moves.push(Move::new(from, cap_sq, MoveKind::PromoteCaptureRook));
                    moves.push(Move::new(from, cap_sq, MoveKind::PromoteCaptureBishop));
                    moves.push(Move::new(from, cap_sq, MoveKind::PromoteCaptureKnight));
                } else {
                    moves.push(Move::new(from, cap_sq, MoveKind::Capture));
                }
            }
        }
        // En passant
        if let Some(ep) = board.en_passant {
            if cap_sq == ep {
                moves.push(Move::new(from, cap_sq, MoveKind::EnPassant));
            }
        }
    }
}

fn gen_knight_moves(board: &Board, from: Square, color: Color, moves: &mut Vec<Move>) {
    let file = file_of(from) as i8;
    let rank = rank_of(from) as i8;

    for &(df, dr) in &KNIGHT_MOVES {
        let nf = file + df;
        let nr = rank + dr;
        if nf < 0 || nf > 7 || nr < 0 || nr > 7 {
            continue;
        }
        let to = sq(nf as u8, nr as u8);
        match board.piece_at(to) {
            None => moves.push(Move::new(from, to, MoveKind::Quiet)),
            Some(cp) if cp.color != color => moves.push(Move::new(from, to, MoveKind::Capture)),
            _ => {}
        }
    }
}

fn gen_sliding_moves(
    board: &Board,
    from: Square,
    color: Color,
    dirs: &[(i8, i8)],
    moves: &mut Vec<Move>,
) {
    let file = file_of(from) as i8;
    let rank = rank_of(from) as i8;

    for &(df, dr) in dirs {
        let mut f = file + df;
        let mut r = rank + dr;
        while f >= 0 && f < 8 && r >= 0 && r < 8 {
            let to = sq(f as u8, r as u8);
            match board.piece_at(to) {
                None => {
                    moves.push(Move::new(from, to, MoveKind::Quiet));
                }
                Some(cp) => {
                    if cp.color != color {
                        moves.push(Move::new(from, to, MoveKind::Capture));
                    }
                    break;
                }
            }
            f += df;
            r += dr;
        }
    }
}

fn gen_king_moves(board: &Board, from: Square, color: Color, moves: &mut Vec<Move>) {
    let file = file_of(from) as i8;
    let rank = rank_of(from) as i8;

    for &(df, dr) in &KING_DIRS {
        let nf = file + df;
        let nr = rank + dr;
        if nf < 0 || nf > 7 || nr < 0 || nr > 7 {
            continue;
        }
        let to = sq(nf as u8, nr as u8);
        match board.piece_at(to) {
            None => moves.push(Move::new(from, to, MoveKind::Quiet)),
            Some(cp) if cp.color != color => moves.push(Move::new(from, to, MoveKind::Capture)),
            _ => {}
        }
    }

    // Castling — only if king is not currently in check
    if is_attacked(board, from, !color) {
        return;
    }

    if color == WHITE {
        // Kingside: e1=4, f1=5, g1=6, h1=7
        if board.castling.white_kingside
            && board.piece_at(5).is_none()
            && board.piece_at(6).is_none()
            && !is_attacked(board, 5, BLACK)
            && !is_attacked(board, 6, BLACK)
        {
            moves.push(Move::new(4, 6, MoveKind::KingsideCastle));
        }
        // Queenside: e1=4, d1=3, c1=2, b1=1, a1=0
        if board.castling.white_queenside
            && board.piece_at(3).is_none()
            && board.piece_at(2).is_none()
            && board.piece_at(1).is_none()
            && !is_attacked(board, 3, BLACK)
            && !is_attacked(board, 2, BLACK)
        {
            moves.push(Move::new(4, 2, MoveKind::QueensideCastle));
        }
    } else {
        // Kingside: e8=60, f8=61, g8=62, h8=63
        if board.castling.black_kingside
            && board.piece_at(61).is_none()
            && board.piece_at(62).is_none()
            && !is_attacked(board, 61, WHITE)
            && !is_attacked(board, 62, WHITE)
        {
            moves.push(Move::new(60, 62, MoveKind::KingsideCastle));
        }
        // Queenside: e8=60, d8=59, c8=58, b8=57, a8=56
        if board.castling.black_queenside
            && board.piece_at(59).is_none()
            && board.piece_at(58).is_none()
            && board.piece_at(57).is_none()
            && !is_attacked(board, 59, WHITE)
            && !is_attacked(board, 58, WHITE)
        {
            moves.push(Move::new(60, 58, MoveKind::QueensideCastle));
        }
    }
}

pub fn parse_uci_move(board: &Board, s: &str) -> Option<Move> {
    if s.len() < 4 {
        return None;
    }
    let from = crate::board::parse_square(&s[0..2])?;
    let to = crate::board::parse_square(&s[2..4])?;
    let promo_char = s.chars().nth(4);

    let legal = generate_moves(board);
    for mv in legal {
        if mv.from != from || mv.to != to {
            continue;
        }
        match promo_char {
            None => {
                if mv.promotion_piece().is_none() {
                    return Some(mv);
                }
            }
            Some('q') => {
                if matches!(mv.kind, MoveKind::PromoteQueen | MoveKind::PromoteCaptureQueen) {
                    return Some(mv);
                }
            }
            Some('r') => {
                if matches!(mv.kind, MoveKind::PromoteRook | MoveKind::PromoteCaptureRook) {
                    return Some(mv);
                }
            }
            Some('b') => {
                if matches!(mv.kind, MoveKind::PromoteBishop | MoveKind::PromoteCaptureBishop) {
                    return Some(mv);
                }
            }
            Some('n') => {
                if matches!(mv.kind, MoveKind::PromoteKnight | MoveKind::PromoteCaptureKnight) {
                    return Some(mv);
                }
            }
            _ => {}
        }
    }
    None
}

const BISHOP_DIRS: [(i8, i8); 4] = [(1, 1), (1, -1), (-1, 1), (-1, -1)];
const ROOK_DIRS: [(i8, i8); 4] = [(1, 0), (-1, 0), (0, 1), (0, -1)];
const KING_DIRS: [(i8, i8); 8] = [
    (1, 0), (-1, 0), (0, 1), (0, -1),
    (1, 1), (1, -1), (-1, 1), (-1, -1),
];
const KNIGHT_MOVES: [(i8, i8); 8] = [
    (1, 2), (2, 1), (2, -1), (1, -2),
    (-1, -2), (-2, -1), (-2, 1), (-1, 2),
];
