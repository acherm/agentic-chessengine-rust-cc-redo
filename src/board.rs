use crate::types::*;
use crate::zobrist;

#[derive(Clone, Debug)]
pub struct Board {
    pub squares:         [Option<ColoredPiece>; 64],
    pub bb:              [[u64; 6]; 2],   // bb[color as usize][piece as usize]
    pub occupied:        u64,
    pub side_to_move:    Color,
    pub castling:        CastlingRights,
    pub en_passant:      Option<Square>,
    pub halfmove_clock:  u32,
    pub fullmove_number: u32,
    pub hash:            u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CastlingRights {
    pub white_kingside:  bool,
    pub white_queenside: bool,
    pub black_kingside:  bool,
    pub black_queenside: bool,
}

impl CastlingRights {
    pub fn none() -> Self {
        Self { white_kingside: false, white_queenside: false, black_kingside: false, black_queenside: false }
    }
}

// Square indices: a1=0, b1=1, …, h1=7, a2=8, …, h8=63
pub fn sq(file: u8, rank: u8) -> Square { rank * 8 + file }
pub fn file_of(s: Square) -> u8 { s % 8 }
pub fn rank_of(s: Square) -> u8 { s / 8 }

pub fn parse_square(s: &str) -> Option<Square> {
    let b = s.as_bytes();
    if b.len() < 2 { return None; }
    let file = b[0].checked_sub(b'a')?;
    let rank = b[1].checked_sub(b'1')?;
    if file > 7 || rank > 7 { return None; }
    Some(sq(file, rank))
}

impl Board {
    pub fn empty() -> Self {
        Self {
            squares: [None; 64],
            bb: [[0u64; 6]; 2],
            occupied: 0,
            side_to_move: WHITE,
            castling: CastlingRights::none(),
            en_passant: None,
            halfmove_clock: 0,
            fullmove_number: 1,
            hash: 0,
        }
    }

    pub fn startpos() -> Self {
        Self::from_fen("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1").unwrap()
    }

    pub fn from_fen(fen: &str) -> Option<Self> {
        let parts: Vec<&str> = fen.split_whitespace().collect();
        if parts.len() < 4 { return None; }

        let mut board = Board::empty();
        let mut rank: i32 = 7;
        let mut file: i32 = 0;

        for ch in parts[0].chars() {
            match ch {
                '/' => { rank -= 1; file = 0; }
                '1'..='8' => { file += (ch as i32) - ('0' as i32); }
                _ => {
                    let color = if ch.is_uppercase() { WHITE } else { BLACK };
                    let piece = match ch.to_ascii_lowercase() {
                        'p' => Piece::Pawn, 'n' => Piece::Knight, 'b' => Piece::Bishop,
                        'r' => Piece::Rook, 'q' => Piece::Queen, 'k' => Piece::King,
                        _ => return None,
                    };
                    board.squares[sq(file as u8, rank as u8) as usize] = Some(ColoredPiece::new(piece, color));
                    file += 1;
                }
            }
        }

        board.side_to_move = parts[1] == "b";
        let c = parts[2];
        board.castling.white_kingside  = c.contains('K');
        board.castling.white_queenside = c.contains('Q');
        board.castling.black_kingside  = c.contains('k');
        board.castling.black_queenside = c.contains('q');
        board.en_passant = if parts[3] == "-" { None } else { parse_square(parts[3]) };
        if parts.len() >= 5 { board.halfmove_clock  = parts[4].parse().unwrap_or(0); }
        if parts.len() >= 6 { board.fullmove_number = parts[5].parse().unwrap_or(1); }

        board.build_bitboards();
        board.hash = board.compute_hash();
        Some(board)
    }

    pub fn build_bitboards(&mut self) {
        self.bb = [[0u64; 6]; 2];
        self.occupied = 0;
        for i in 0..64u8 {
            if let Some(cp) = self.squares[i as usize] {
                self.bb[cp.color as usize][cp.piece as usize] |= 1u64 << i;
                self.occupied |= 1u64 << i;
            }
        }
    }

    fn compute_hash(&self) -> u64 {
        let z = zobrist::keys();
        let mut h = 0u64;
        for i in 0..64u8 {
            if let Some(cp) = self.squares[i as usize] {
                h ^= z.pieces[cp.color as usize][cp.piece as usize][i as usize];
            }
        }
        if self.side_to_move == BLACK { h ^= z.side; }
        h ^= z.castling[zobrist::castling_index(&self.castling)];
        if let Some(ep) = self.en_passant { h ^= z.ep[file_of(ep) as usize]; }
        h
    }

    pub fn to_fen(&self) -> String {
        let mut fen = String::new();
        for rank in (0..8).rev() {
            let mut empty = 0u8;
            for file in 0..8u8 {
                match self.squares[sq(file, rank) as usize] {
                    None => empty += 1,
                    Some(cp) => {
                        if empty > 0 { fen.push((b'0' + empty) as char); empty = 0; }
                        let c = match cp.piece {
                            Piece::Pawn => 'p', Piece::Knight => 'n', Piece::Bishop => 'b',
                            Piece::Rook => 'r', Piece::Queen => 'q', Piece::King => 'k',
                        };
                        fen.push(if cp.color == WHITE { c.to_ascii_uppercase() } else { c });
                    }
                }
            }
            if empty > 0 { fen.push((b'0' + empty) as char); }
            if rank > 0 { fen.push('/'); }
        }
        fen.push(' ');
        fen.push(if self.side_to_move == WHITE { 'w' } else { 'b' });
        fen.push(' ');
        let mut castle = String::new();
        if self.castling.white_kingside  { castle.push('K'); }
        if self.castling.white_queenside { castle.push('Q'); }
        if self.castling.black_kingside  { castle.push('k'); }
        if self.castling.black_queenside { castle.push('q'); }
        if castle.is_empty() { castle.push('-'); }
        fen.push_str(&castle);
        fen.push(' ');
        match self.en_passant {
            None => fen.push('-'),
            Some(ep) => { fen.push((b'a' + file_of(ep)) as char); fen.push((b'1' + rank_of(ep)) as char); }
        }
        fen.push_str(&format!(" {} {}", self.halfmove_clock, self.fullmove_number));
        fen
    }

    pub fn piece_at(&self, sq: Square) -> Option<ColoredPiece> { self.squares[sq as usize] }

    pub fn king_square(&self, color: Color) -> Square {
        self.bb[color as usize][Piece::King as usize].trailing_zeros() as Square
    }

    pub fn apply_move(&mut self, mv: Move) {
        let z = zobrist::keys();
        let moving = self.squares[mv.from as usize].unwrap();
        let old_ep = self.en_passant;
        let old_castling_idx = zobrist::castling_index(&self.castling);

        // Hash: remove moving piece from source
        self.hash ^= z.pieces[moving.color as usize][moving.piece as usize][mv.from as usize];
        // Hash: remove captured piece (if any); save for BB update
        let captured = self.squares[mv.to as usize];
        if let Some(cap) = captured {
            self.hash ^= z.pieces[cap.color as usize][cap.piece as usize][mv.to as usize];
        }
        // Hash: remove old castling and EP
        self.hash ^= z.castling[old_castling_idx];
        if let Some(ep) = old_ep { self.hash ^= z.ep[file_of(ep) as usize]; }

        self.halfmove_clock += 1;
        self.en_passant = None;
        if moving.piece == Piece::Pawn || mv.is_capture() { self.halfmove_clock = 0; }

        // BB: remove moving piece from source (common to all move kinds)
        let bit_from = 1u64 << mv.from;
        self.bb[moving.color as usize][moving.piece as usize] &= !bit_from;
        self.occupied &= !bit_from;

        // BB: remove captured piece from destination (non-EP only)
        if mv.kind != MoveKind::EnPassant {
            if let Some(cap) = captured {
                let bit_to = 1u64 << mv.to;
                self.bb[cap.color as usize][cap.piece as usize] &= !bit_to;
                self.occupied &= !bit_to;
            }
        }

        match mv.kind {
            MoveKind::Quiet | MoveKind::Capture => {
                self.squares[mv.to as usize] = self.squares[mv.from as usize];
                self.squares[mv.from as usize] = None;
                self.hash ^= z.pieces[moving.color as usize][moving.piece as usize][mv.to as usize];
                let bit_to = 1u64 << mv.to;
                self.bb[moving.color as usize][moving.piece as usize] |= bit_to;
                self.occupied |= bit_to;
            }
            MoveKind::DoublePush => {
                self.squares[mv.to as usize] = self.squares[mv.from as usize];
                self.squares[mv.from as usize] = None;
                self.hash ^= z.pieces[moving.color as usize][moving.piece as usize][mv.to as usize];
                let bit_to = 1u64 << mv.to;
                self.bb[moving.color as usize][moving.piece as usize] |= bit_to;
                self.occupied |= bit_to;
                let ep_rank = if moving.color == WHITE { rank_of(mv.from) + 1 } else { rank_of(mv.from) - 1 };
                self.en_passant = Some(sq(file_of(mv.from), ep_rank));
                self.hash ^= z.ep[file_of(mv.from) as usize];
            }
            MoveKind::KingsideCastle => {
                self.squares[mv.to as usize] = self.squares[mv.from as usize];
                self.squares[mv.from as usize] = None;
                self.hash ^= z.pieces[moving.color as usize][Piece::King as usize][mv.to as usize];
                let bit_to = 1u64 << mv.to;
                self.bb[moving.color as usize][Piece::King as usize] |= bit_to;
                self.occupied |= bit_to;
                let rook_from = mv.to + 1;
                let rook_to   = mv.to - 1;
                let rook = self.squares[rook_from as usize].unwrap();
                self.hash ^= z.pieces[rook.color as usize][Piece::Rook as usize][rook_from as usize];
                self.squares[rook_to as usize]   = self.squares[rook_from as usize];
                self.squares[rook_from as usize] = None;
                self.hash ^= z.pieces[rook.color as usize][Piece::Rook as usize][rook_to as usize];
                self.bb[moving.color as usize][Piece::Rook as usize] ^= (1u64 << rook_from) | (1u64 << rook_to);
                self.occupied ^= (1u64 << rook_from) | (1u64 << rook_to);
            }
            MoveKind::QueensideCastle => {
                self.squares[mv.to as usize] = self.squares[mv.from as usize];
                self.squares[mv.from as usize] = None;
                self.hash ^= z.pieces[moving.color as usize][Piece::King as usize][mv.to as usize];
                let bit_to = 1u64 << mv.to;
                self.bb[moving.color as usize][Piece::King as usize] |= bit_to;
                self.occupied |= bit_to;
                let rook_from = mv.to - 2;
                let rook_to   = mv.to + 1;
                let rook = self.squares[rook_from as usize].unwrap();
                self.hash ^= z.pieces[rook.color as usize][Piece::Rook as usize][rook_from as usize];
                self.squares[rook_to as usize]   = self.squares[rook_from as usize];
                self.squares[rook_from as usize] = None;
                self.hash ^= z.pieces[rook.color as usize][Piece::Rook as usize][rook_to as usize];
                self.bb[moving.color as usize][Piece::Rook as usize] ^= (1u64 << rook_from) | (1u64 << rook_to);
                self.occupied ^= (1u64 << rook_from) | (1u64 << rook_to);
            }
            MoveKind::EnPassant => {
                self.squares[mv.to as usize] = self.squares[mv.from as usize];
                self.squares[mv.from as usize] = None;
                self.hash ^= z.pieces[moving.color as usize][Piece::Pawn as usize][mv.to as usize];
                let bit_to = 1u64 << mv.to;
                self.bb[moving.color as usize][Piece::Pawn as usize] |= bit_to;
                self.occupied |= bit_to;
                let cap_sq = if moving.color == WHITE { old_ep.unwrap() - 8 } else { old_ep.unwrap() + 8 };
                let cap = self.squares[cap_sq as usize].unwrap();
                self.hash ^= z.pieces[cap.color as usize][Piece::Pawn as usize][cap_sq as usize];
                self.squares[cap_sq as usize] = None;
                self.bb[cap.color as usize][Piece::Pawn as usize] &= !(1u64 << cap_sq);
                self.occupied &= !(1u64 << cap_sq);
            }
            MoveKind::PromoteKnight | MoveKind::PromoteCaptureKnight => {
                self.squares[mv.to as usize] = Some(ColoredPiece::new(Piece::Knight, moving.color));
                self.squares[mv.from as usize] = None;
                self.hash ^= z.pieces[moving.color as usize][Piece::Knight as usize][mv.to as usize];
                let bit_to = 1u64 << mv.to;
                self.bb[moving.color as usize][Piece::Knight as usize] |= bit_to;
                self.occupied |= bit_to;
            }
            MoveKind::PromoteBishop | MoveKind::PromoteCaptureBishop => {
                self.squares[mv.to as usize] = Some(ColoredPiece::new(Piece::Bishop, moving.color));
                self.squares[mv.from as usize] = None;
                self.hash ^= z.pieces[moving.color as usize][Piece::Bishop as usize][mv.to as usize];
                let bit_to = 1u64 << mv.to;
                self.bb[moving.color as usize][Piece::Bishop as usize] |= bit_to;
                self.occupied |= bit_to;
            }
            MoveKind::PromoteRook | MoveKind::PromoteCaptureRook => {
                self.squares[mv.to as usize] = Some(ColoredPiece::new(Piece::Rook, moving.color));
                self.squares[mv.from as usize] = None;
                self.hash ^= z.pieces[moving.color as usize][Piece::Rook as usize][mv.to as usize];
                let bit_to = 1u64 << mv.to;
                self.bb[moving.color as usize][Piece::Rook as usize] |= bit_to;
                self.occupied |= bit_to;
            }
            MoveKind::PromoteQueen | MoveKind::PromoteCaptureQueen => {
                self.squares[mv.to as usize] = Some(ColoredPiece::new(Piece::Queen, moving.color));
                self.squares[mv.from as usize] = None;
                self.hash ^= z.pieces[moving.color as usize][Piece::Queen as usize][mv.to as usize];
                let bit_to = 1u64 << mv.to;
                self.bb[moving.color as usize][Piece::Queen as usize] |= bit_to;
                self.occupied |= bit_to;
            }
        }

        // Castling rights
        if moving.piece == Piece::King {
            if moving.color == WHITE { self.castling.white_kingside = false; self.castling.white_queenside = false; }
            else                     { self.castling.black_kingside = false; self.castling.black_queenside = false; }
        }
        if moving.piece == Piece::Rook {
            match mv.from {
                0  => self.castling.white_queenside = false,
                7  => self.castling.white_kingside  = false,
                56 => self.castling.black_queenside = false,
                63 => self.castling.black_kingside  = false,
                _  => {}
            }
        }
        match mv.to {
            0  => self.castling.white_queenside = false,
            7  => self.castling.white_kingside  = false,
            56 => self.castling.black_queenside = false,
            63 => self.castling.black_kingside  = false,
            _  => {}
        }

        self.hash ^= z.castling[zobrist::castling_index(&self.castling)];
        self.hash ^= z.side;

        if self.side_to_move == BLACK { self.fullmove_number += 1; }
        self.side_to_move = !self.side_to_move;
    }

    pub fn make_move(&self, mv: Move) -> Board {
        let mut b = self.clone();
        b.apply_move(mv);
        b
    }
}
