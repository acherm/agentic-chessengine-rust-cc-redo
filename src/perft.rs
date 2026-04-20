use crate::board::Board;
use crate::movegen::generate_moves;

pub fn perft(board: &Board, depth: u32) -> u64 {
    if depth == 0 {
        return 1;
    }
    let moves = generate_moves(board);
    if depth == 1 {
        return moves.len() as u64;
    }
    let mut count = 0u64;
    for mv in moves {
        let child = board.make_move(mv);
        count += perft(&child, depth - 1);
    }
    count
}

pub fn perft_divided(board: &Board, depth: u32) -> Vec<(String, u64)> {
    let moves = generate_moves(board);
    let mut result = Vec::new();
    for mv in moves {
        let child = board.make_move(mv);
        let count = perft(&child, depth - 1);
        result.push((mv.to_uci(), count));
    }
    result.sort_by(|a, b| a.0.cmp(&b.0));
    result
}
