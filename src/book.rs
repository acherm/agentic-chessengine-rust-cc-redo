use std::collections::HashMap;
use std::sync::OnceLock;
use crate::board::Board;
use crate::movegen::parse_uci_move;
use crate::types::Move;

static BOOK: OnceLock<HashMap<u64, &'static str>> = OnceLock::new();

fn get_book() -> &'static HashMap<u64, &'static str> {
    BOOK.get_or_init(build_book)
}

fn pos(moves: &[&str]) -> Board {
    let mut b = Board::startpos();
    for mv_str in moves {
        if let Some(mv) = parse_uci_move(&b, mv_str) {
            b = b.make_move(mv);
        }
        // silently skip bad entries — will be caught in tests
    }
    b
}

fn build_book() -> HashMap<u64, &'static str> {
    let mut t: HashMap<u64, &'static str> = HashMap::new();

    macro_rules! add {
        ($moves:expr, $reply:expr) => {
            t.insert(pos($moves).hash, $reply);
        };
    }

    // ── As White: 1.e4 ──────────────────────────────────────────────────────
    add!(&[], "e2e4");

    // ── As White vs Sicilian (1...c5): Alapin 2.c3 ──────────────────────────
    add!(&["e2e4","c7c5"], "c2c3");
    add!(&["e2e4","c7c5","c2c3","d7d5"], "e4d5");
    add!(&["e2e4","c7c5","c2c3","d7d5","e4d5","d8d5"], "d2d4");
    add!(&["e2e4","c7c5","c2c3","d7d5","e4d5","g8f6"], "d2d4");
    add!(&["e2e4","c7c5","c2c3","g8f6"], "e4e5");
    add!(&["e2e4","c7c5","c2c3","g8f6","e4e5","f6d5"], "d2d4");
    add!(&["e2e4","c7c5","c2c3","e7e6"], "d2d4");
    add!(&["e2e4","c7c5","c2c3","e7e6","d2d4","d7d5"], "e4d5");
    add!(&["e2e4","c7c5","c2c3","b8c6"], "d2d4");

    // ── As White vs French (1...e6): Advance 2.d4 3.e5 ─────────────────────
    add!(&["e2e4","e7e6"], "d2d4");
    add!(&["e2e4","e7e6","d2d4","d7d5"], "e4e5");
    add!(&["e2e4","e7e6","d2d4","d7d5","e4e5","c7c5"], "c2c3");
    add!(&["e2e4","e7e6","d2d4","d7d5","e4e5","c7c5","c2c3","b8c6"], "g1f3");
    add!(&["e2e4","e7e6","d2d4","d7d5","e4e5","c7c5","c2c3","b8c6","g1f3","d8b6"], "a2a3");
    add!(&["e2e4","e7e6","d2d4","d7d5","e4e5","g8e7"], "g1f3");
    add!(&["e2e4","e7e6","d2d4","d7d5","e4e5","c8d7"], "g1f3");

    // ── As White vs Caro-Kann (1...c6): Advance 2.d4 3.e5 ──────────────────
    add!(&["e2e4","c7c6"], "d2d4");
    add!(&["e2e4","c7c6","d2d4","d7d5"], "e4e5");
    add!(&["e2e4","c7c6","d2d4","d7d5","e4e5","c8f5"], "g1f3");
    add!(&["e2e4","c7c6","d2d4","d7d5","e4e5","c8f5","g1f3","e7e6"], "f1e2");

    // ── As White vs Scandinavian (1...d5): 2.exd5 ───────────────────────────
    add!(&["e2e4","d7d5"], "e4d5");
    add!(&["e2e4","d7d5","e4d5","d8d5"], "b1c3");
    add!(&["e2e4","d7d5","e4d5","d8d5","b1c3","d5d6"], "d2d4");
    add!(&["e2e4","d7d5","e4d5","d8d5","b1c3","d5a5"], "d2d4");
    add!(&["e2e4","d7d5","e4d5","g8f6"], "d2d4");

    // ── As White vs Pirc / Modern (1...d6 or 1...g6): 2.d4 ─────────────────
    add!(&["e2e4","d7d6"], "d2d4");
    add!(&["e2e4","g7g6"], "d2d4");

    // ── As White vs Alekhine (1...Nf6): 2.e5 ────────────────────────────────
    add!(&["e2e4","g8f6"], "e4e5");
    add!(&["e2e4","g8f6","e4e5","f6d5"], "d2d4");

    // ── As Black vs 1.e4 → 1...e5 ───────────────────────────────────────────
    add!(&["e2e4"], "e7e5");

    // 1.e4 e5 2.Nf3 → Nc6
    add!(&["e2e4","e7e5","g1f3"], "b8c6");

    // 1.e4 e5 2.Nf3 Nc6 3.Bb5 (Ruy Lopez) → a6
    add!(&["e2e4","e7e5","g1f3","b8c6","f1b5"], "a7a6");
    // 1.e4 e5 2.Nf3 Nc6 3.Bb5 a6 4.Ba4 → Nf6
    add!(&["e2e4","e7e5","g1f3","b8c6","f1b5","a7a6","b5a4"], "g8f6");
    // 1.e4 e5 2.Nf3 Nc6 3.Bb5 a6 4.Bxc6 (Exchange Ruy) → dxc6
    add!(&["e2e4","e7e5","g1f3","b8c6","f1b5","a7a6","b5c6"], "d7c6");

    // 1.e4 e5 2.Nf3 Nc6 3.Bc4 (Italian) → Bc5
    add!(&["e2e4","e7e5","g1f3","b8c6","f1c4"], "f8c5");
    // 1.e4 e5 2.Nf3 Nc6 3.Bc4 Bc5 4.c3 → Nf6
    add!(&["e2e4","e7e5","g1f3","b8c6","f1c4","f8c5","c2c3"], "g8f6");

    // 1.e4 e5 2.Nf3 Nc6 3.d4 (Scotch) → exd4
    add!(&["e2e4","e7e5","g1f3","b8c6","d2d4"], "e5d4");

    // 1.e4 e5 2.Nc3 (Vienna) → Nc6
    add!(&["e2e4","e7e5","b1c3"], "b8c6");
    // 1.e4 e5 2.Nc3 Nc6 3.Bb5 (Vienna with Bb5) → Bc5 (Bishop Variation)
    add!(&["e2e4","e7e5","b1c3","b8c6","f1b5"], "f8c5");
    // 1.e4 e5 2.Nc3 Nc6 3.Bc4 → Bc5
    add!(&["e2e4","e7e5","b1c3","b8c6","f1c4"], "f8c5");
    // 1.e4 e5 2.Nc3 Nc6 3.Nf3 → Nf6
    add!(&["e2e4","e7e5","b1c3","b8c6","g1f3"], "g8f6");

    // 1.e4 e5 2.Bc4 → Nf6
    add!(&["e2e4","e7e5","f1c4"], "g8f6");

    // 1.e4 e5 2.f4 (King's Gambit) → d5
    add!(&["e2e4","e7e5","f2f4"], "d7d5");

    // ── As Black vs 1.d4 → 1...d5 ───────────────────────────────────────────
    add!(&["d2d4"], "d7d5");
    add!(&["d2d4","d7d5","c2c4"], "e7e6");
    add!(&["d2d4","d7d5","c2c4","e7e6","b1c3"], "g8f6");
    add!(&["d2d4","d7d5","c2c4","e7e6","g1f3"], "g8f6");
    add!(&["d2d4","d7d5","g1f3"], "g8f6");
    add!(&["d2d4","d7d5","c1f4"], "g8f6");
    add!(&["d2d4","d7d5","e2e3"], "g8f6");
    add!(&["d2d4","d7d5","b1c3"], "g8f6");

    // ── As Black vs 1.Nf3 → 1...d5 ──────────────────────────────────────────
    add!(&["g1f3"], "d7d5");
    add!(&["g1f3","d7d5","d2d4"], "g8f6");
    add!(&["g1f3","d7d5","c2c4"], "e7e6");
    add!(&["g1f3","d7d5","g2g3"], "g8f6");

    // ── As Black vs 1.c4 (English) → 1...e5 ─────────────────────────────────
    add!(&["c2c4"], "e7e5");
    add!(&["c2c4","e7e5","b1c3"], "b8c6");
    add!(&["c2c4","e7e5","g1f3"], "b8c6");

    // ── As Black vs other first moves → 1...d5 ──────────────────────────────
    add!(&["b2b3"], "d7d5");
    add!(&["b2b4"], "d7d5");
    add!(&["g2g3"], "d7d5");
    add!(&["f2f4"], "d7d5");
    add!(&["e2e3"], "d7d5");
    add!(&["d2d3"], "d7d5");
    add!(&["b1c3"], "d7d5");

    t
}

pub fn book_move(board: &Board) -> Option<Move> {
    let mv_str = get_book().get(&board.hash)?;
    parse_uci_move(board, mv_str)
}
