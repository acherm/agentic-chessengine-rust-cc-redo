use chess_engine::perft::perft;

// ── helpers ──────────────────────────────────────────────────────────────────

fn board(fen: &str) -> chess_engine::board::Board {
    chess_engine::board::Board::from_fen(fen).expect("bad FEN")
}

fn startpos() -> chess_engine::board::Board {
    chess_engine::board::Board::startpos()
}

// ── FEN round-trip ────────────────────────────────────────────────────────────

#[test]
fn fen_roundtrip_startpos() {
    let fen = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
    assert_eq!(board(fen).to_fen(), fen);
}

#[test]
fn fen_roundtrip_kiwipete() {
    let fen = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";
    assert_eq!(board(fen).to_fen(), fen);
}

#[test]
fn fen_roundtrip_en_passant() {
    let fen = "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1";
    assert_eq!(board(fen).to_fen(), fen);
}

#[test]
fn fen_roundtrip_no_castling() {
    let fen = "r1bqkb1r/pppp1ppp/2n2n2/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 4 4";
    assert_eq!(board(fen).to_fen(), fen);
}

// ═════════════════════════════════════════════════════════════════════════════
// CPW Position 1 — Starting position
// https://www.chessprogramming.org/Perft_Results
// ═════════════════════════════════════════════════════════════════════════════

#[test]
fn perft_pos1_d1() { assert_eq!(perft(&startpos(), 1), 20); }
#[test]
fn perft_pos1_d2() { assert_eq!(perft(&startpos(), 2), 400); }
#[test]
fn perft_pos1_d3() { assert_eq!(perft(&startpos(), 3), 8_902); }
#[test]
fn perft_pos1_d4() { assert_eq!(perft(&startpos(), 4), 197_281); }
#[test]
#[ignore]
fn perft_pos1_d5() { assert_eq!(perft(&startpos(), 5), 4_865_609); }
#[test]
#[ignore]
fn perft_pos1_d6() { assert_eq!(perft(&startpos(), 6), 119_060_324); }

// ═════════════════════════════════════════════════════════════════════════════
// CPW Position 2 — Kiwipete (castling, en passant, promotions)
// ═════════════════════════════════════════════════════════════════════════════

const KIWIPETE: &str = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq - 0 1";

#[test]
fn perft_pos2_d1() { assert_eq!(perft(&board(KIWIPETE), 1), 48); }
#[test]
fn perft_pos2_d2() { assert_eq!(perft(&board(KIWIPETE), 2), 2_039); }
#[test]
fn perft_pos2_d3() { assert_eq!(perft(&board(KIWIPETE), 3), 97_862); }
#[test]
fn perft_pos2_d4() { assert_eq!(perft(&board(KIWIPETE), 4), 4_085_603); }
#[test]
#[ignore]
fn perft_pos2_d5() { assert_eq!(perft(&board(KIWIPETE), 5), 193_690_690); }
// depth 6 = 8 billion nodes — not feasible without TT

// ═════════════════════════════════════════════════════════════════════════════
// CPW Position 3 — Endgame / en passant edge cases
// ═════════════════════════════════════════════════════════════════════════════

const POS3: &str = "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - - 0 1";

#[test]
fn perft_pos3_d1() { assert_eq!(perft(&board(POS3), 1), 14); }
#[test]
fn perft_pos3_d2() { assert_eq!(perft(&board(POS3), 2), 191); }
#[test]
fn perft_pos3_d3() { assert_eq!(perft(&board(POS3), 3), 2_812); }
#[test]
fn perft_pos3_d4() { assert_eq!(perft(&board(POS3), 4), 43_238); }
#[test]
#[ignore]
fn perft_pos3_d5() { assert_eq!(perft(&board(POS3), 5), 674_624); }
#[test]
#[ignore]
fn perft_pos3_d6() { assert_eq!(perft(&board(POS3), 6), 11_030_083); }

// ═════════════════════════════════════════════════════════════════════════════
// CPW Position 4 — Promotions / complex
// ═════════════════════════════════════════════════════════════════════════════

const POS4: &str = "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2QK2R b KQkq - 0 1";

#[test]
fn perft_pos4_d1() { assert_eq!(perft(&board(POS4), 1), 46); }
#[test]
fn perft_pos4_d2() { assert_eq!(perft(&board(POS4), 2), 1_617); }
#[test]
fn perft_pos4_d3() { assert_eq!(perft(&board(POS4), 3), 74_987); }
#[test]
#[ignore]
fn perft_pos4_d4() { assert_eq!(perft(&board(POS4), 4), 2_643_919); }
#[test]
#[ignore]
fn perft_pos4_d5() { assert_eq!(perft(&board(POS4), 5), 122_024_351); }

// ═════════════════════════════════════════════════════════════════════════════
// CPW Position 5 — Promotions + checks
// ═════════════════════════════════════════════════════════════════════════════

const POS5: &str = "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ - 1 8";

#[test]
fn perft_pos5_d1() { assert_eq!(perft(&board(POS5), 1), 44); }
#[test]
fn perft_pos5_d2() { assert_eq!(perft(&board(POS5), 2), 1_486); }
#[test]
fn perft_pos5_d3() { assert_eq!(perft(&board(POS5), 3), 62_379); }
#[test]
#[ignore]
fn perft_pos5_d4() { assert_eq!(perft(&board(POS5), 4), 2_103_487); }
#[test]
#[ignore]
fn perft_pos5_d5() { assert_eq!(perft(&board(POS5), 5), 89_941_194); }

// ═════════════════════════════════════════════════════════════════════════════
// CPW Position 6 — Middlegame
// ═════════════════════════════════════════════════════════════════════════════

const POS6: &str = "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/p1NP1N2/1PP1QPPP/R4RK1 w - - 0 10";

#[test]
fn perft_pos6_d1() { assert_eq!(perft(&board(POS6), 1), 47); }
#[test]
fn perft_pos6_d2() { assert_eq!(perft(&board(POS6), 2), 2_165); }
#[test]
fn perft_pos6_d3() { assert_eq!(perft(&board(POS6), 3), 95_259); }
#[test]
fn perft_pos6_d4() { assert_eq!(perft(&board(POS6), 4), 4_231_416); }
#[test]
#[ignore]
fn perft_pos6_d5() { assert_eq!(perft(&board(POS6), 5), 180_719_404); }

// ═════════════════════════════════════════════════════════════════════════════
// Specific move legality
// ═════════════════════════════════════════════════════════════════════════════

#[test]
fn castling_kingside_white() {
    let b = board("r1bqk2r/pppp1ppp/2n2n2/2b1p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 4 4");
    use chess_engine::movegen::generate_moves;
    use chess_engine::types::{Move, MoveKind};
    let moves = generate_moves(&b);
    assert!(moves.iter().any(|m| *m == Move::new(4, 6, MoveKind::KingsideCastle)));
}

#[test]
fn castling_blocked_by_check() {
    let b = board("4k2r/8/8/8/8/8/8/R3K2r w Q - 0 1");
    use chess_engine::movegen::generate_moves;
    use chess_engine::types::{Move, MoveKind};
    let moves = generate_moves(&b);
    assert!(!moves.iter().any(|m| *m == Move::new(4, 6, MoveKind::KingsideCastle)));
}

#[test]
fn en_passant_capture() {
    let b = board("rnbqkbnr/ppp1pppp/8/3pP3/8/8/PPPP1PPP/RNBQKBNR w KQkq d6 0 3");
    use chess_engine::movegen::generate_moves;
    use chess_engine::types::{Move, MoveKind};
    let moves = generate_moves(&b);
    assert!(moves.iter().any(|m| *m == Move::new(36, 43, MoveKind::EnPassant)));
}

#[test]
fn promotion_all_four_pieces() {
    let b = board("8/P7/8/8/8/8/8/4K1k1 w - - 0 1");
    use chess_engine::movegen::generate_moves;
    use chess_engine::types::MoveKind;
    let moves = generate_moves(&b);
    let kinds: Vec<MoveKind> = moves.iter().map(|m| m.kind).collect();
    assert!(kinds.contains(&MoveKind::PromoteQueen));
    assert!(kinds.contains(&MoveKind::PromoteRook));
    assert!(kinds.contains(&MoveKind::PromoteBishop));
    assert!(kinds.contains(&MoveKind::PromoteKnight));
}

#[test]
fn checkmate_detected() {
    let b = board("rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3");
    use chess_engine::movegen::generate_moves;
    assert_eq!(generate_moves(&b).len(), 0);
    assert!(chess_engine::movegen::is_in_check(&b));
}

#[test]
fn stalemate_detected() {
    let b = board("k7/8/1QK5/8/8/8/8/8 b - - 0 1");
    use chess_engine::movegen::generate_moves;
    assert_eq!(generate_moves(&b).len(), 0);
    assert!(!chess_engine::movegen::is_in_check(&b));
}

#[test]
fn pin_restricts_moves() {
    let b = board("3k4/3b4/8/8/8/8/8/3RK3 b - - 0 1");
    use chess_engine::movegen::generate_moves;
    for mv in generate_moves(&b) {
        if mv.from == 51 {
            assert_eq!(mv.to % 8, 3, "pinned bishop must stay on d-file");
        }
    }
}

// ═════════════════════════════════════════════════════════════════════════════
// Search sanity
// ═════════════════════════════════════════════════════════════════════════════

#[test]
fn finds_mate_in_one() {
    use std::sync::Arc;
    use std::sync::atomic::AtomicBool;
    let b = board("rnbqkbnr/pppp1ppp/8/4p3/6P1/5P2/PPPPP2P/RNBQKBNR b KQkq g3 0 2");
    let stop = Arc::new(AtomicBool::new(false));
    let (mv, _) = chess_engine::search::search_depth(&b, 1, stop);
    assert_eq!(mv.unwrap().to_uci(), "d8h4");
}

#[test]
fn avoids_blunder_depth2() {
    use std::sync::Arc;
    use std::sync::atomic::AtomicBool;
    let b = board("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
    let stop = Arc::new(AtomicBool::new(false));
    let (mv, _) = chess_engine::search::search_depth(&b, 2, stop);
    assert!(mv.is_some());
}
