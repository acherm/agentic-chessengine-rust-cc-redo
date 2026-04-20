pub type Square = u8; // 0..63
pub type Color = bool;

pub const WHITE: Color = false;
pub const BLACK: Color = true;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Piece {
    Pawn,
    Knight,
    Bishop,
    Rook,
    Queen,
    King,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct ColoredPiece {
    pub piece: Piece,
    pub color: Color,
}

impl ColoredPiece {
    pub fn new(piece: Piece, color: Color) -> Self {
        Self { piece, color }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum MoveKind {
    Quiet,
    DoublePush,
    KingsideCastle,
    QueensideCastle,
    Capture,
    EnPassant,
    PromoteKnight,
    PromoteBishop,
    PromoteRook,
    PromoteQueen,
    PromoteCaptureKnight,
    PromoteCaptureBishop,
    PromoteCaptureRook,
    PromoteCaptureQueen,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Move {
    pub from: Square,
    pub to: Square,
    pub kind: MoveKind,
}

impl Move {
    pub fn new(from: Square, to: Square, kind: MoveKind) -> Self {
        Self { from, to, kind }
    }

    pub fn is_capture(&self) -> bool {
        matches!(
            self.kind,
            MoveKind::Capture
                | MoveKind::EnPassant
                | MoveKind::PromoteCaptureKnight
                | MoveKind::PromoteCaptureBishop
                | MoveKind::PromoteCaptureRook
                | MoveKind::PromoteCaptureQueen
        )
    }

    pub fn promotion_piece(&self) -> Option<Piece> {
        match self.kind {
            MoveKind::PromoteKnight | MoveKind::PromoteCaptureKnight => Some(Piece::Knight),
            MoveKind::PromoteBishop | MoveKind::PromoteCaptureBishop => Some(Piece::Bishop),
            MoveKind::PromoteRook | MoveKind::PromoteCaptureRook => Some(Piece::Rook),
            MoveKind::PromoteQueen | MoveKind::PromoteCaptureQueen => Some(Piece::Queen),
            _ => None,
        }
    }

    pub fn to_uci(&self) -> String {
        let from_file = (self.from % 8) as u8 + b'a';
        let from_rank = (self.from / 8) as u8 + b'1';
        let to_file = (self.to % 8) as u8 + b'a';
        let to_rank = (self.to / 8) as u8 + b'1';
        let promo = match self.kind {
            MoveKind::PromoteKnight | MoveKind::PromoteCaptureKnight => "n",
            MoveKind::PromoteBishop | MoveKind::PromoteCaptureBishop => "b",
            MoveKind::PromoteRook | MoveKind::PromoteCaptureRook => "r",
            MoveKind::PromoteQueen | MoveKind::PromoteCaptureQueen => "q",
            _ => "",
        };
        format!(
            "{}{}{}{}{}",
            from_file as char, from_rank as char, to_file as char, to_rank as char, promo
        )
    }
}
