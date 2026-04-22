use crate::board::Board;
use crate::movegen::parse_uci_move;
use crate::search::iterative_deepening;
use std::io::{self, BufRead};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

pub fn run() {
    let stdin = io::stdin();
    let mut board = Board::startpos();
    let mut game_hashes: Vec<u64> = vec![board.hash];
    let stop = Arc::new(AtomicBool::new(false));

    println!("id name RustChess");
    println!("id author Claude");
    println!("uciok");

    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(_) => break,
        };
        let line = line.trim().to_string();
        if line.is_empty() { continue; }

        let mut tokens = line.split_whitespace();
        match tokens.next() {
            Some("uci") => {
                println!("id name RustChess");
                println!("id author Claude");
                println!("uciok");
            }
            Some("isready") => println!("readyok"),
            Some("ucinewgame") => {
                board = Board::startpos();
                game_hashes = vec![board.hash];
            }
            Some("position") => {
                let (b, gh) = parse_position(&line);
                board = b;
                game_hashes = gh;
            }
            Some("go") => {
                let params = parse_go_params(&line, board.side_to_move);

                // Fresh stop token per search — prevents old timer threads from
                // interfering with a new search.
                let search_stop = Arc::new(AtomicBool::new(false));
                let stop_for_search = Arc::clone(&search_stop);
                stop.store(false, Ordering::Relaxed);

                // Monitor thread: propagates explicit "stop" and enforces hard time limit
                let outer_stop = Arc::clone(&stop);
                let stop_for_timer = Arc::clone(&search_stop);
                let hard_ms = params.hard_ms;
                std::thread::spawn(move || {
                    let start = std::time::Instant::now();
                    loop {
                        if outer_stop.load(Ordering::Relaxed) {
                            stop_for_timer.store(true, Ordering::Relaxed);
                            break;
                        }
                        if let Some(hard) = hard_ms {
                            if start.elapsed().as_millis() as u64 >= hard {
                                stop_for_timer.store(true, Ordering::Relaxed);
                                break;
                            }
                        }
                        std::thread::sleep(Duration::from_millis(5));
                    }
                });

                // Check opening book first
                if let Some(book_mv) = crate::book::book_move(&board) {
                    println!("bestmove {}", book_mv.to_uci());
                    continue;
                }

                let max_depth = params.depth.unwrap_or(64);
                let board_clone = board.clone();
                let gh_clone = game_hashes.clone();

                let best = iterative_deepening(
                    &board_clone,
                    max_depth,
                    params.target_ms,
                    stop_for_search,
                    gh_clone,
                    &mut |depth, score, nodes, _mv| {
                        println!("info depth {} score cp {} nodes {}", depth, score, nodes);
                    },
                );

                let mv = best.or_else(|| {
                    crate::movegen::generate_moves(&board_clone).into_iter().next()
                });

                if let Some(mv) = mv {
                    println!("bestmove {}", mv.to_uci());
                } else {
                    println!("bestmove 0000");
                }
            }
            Some("stop") => {
                stop.store(true, Ordering::Relaxed);
            }
            Some("quit") => break,
            Some("d") => print_board(&board),
            Some("perft") => {
                if let Some(depth_str) = tokens.next() {
                    if let Ok(depth) = depth_str.parse::<u32>() {
                        let divided = crate::perft::perft_divided(&board, depth);
                        let total: u64 = divided.iter().map(|(_, c)| c).sum();
                        for (mv, count) in &divided {
                            println!("{}: {}", mv, count);
                        }
                        println!("Nodes searched: {}", total);
                    }
                }
            }
            _ => {}
        }
    }
}

fn parse_position(line: &str) -> (Board, Vec<u64>) {
    let mut tokens = line.split_whitespace().peekable();
    tokens.next(); // "position"

    let mut board = match tokens.next() {
        Some("startpos") => Board::startpos(),
        Some("fen") => {
            let fen_parts: Vec<&str> = tokens
                .by_ref()
                .take_while(|&t| t != "moves")
                .collect();
            let fen = fen_parts.join(" ");
            Board::from_fen(&fen).unwrap_or_else(Board::startpos)
        }
        _ => Board::startpos(),
    };

    let mut game_hashes = vec![board.hash];

    let rest: Vec<&str> = line.split_whitespace().collect();
    if let Some(moves_idx) = rest.iter().position(|&t| t == "moves") {
        for move_str in &rest[moves_idx + 1..] {
            if let Some(mv) = parse_uci_move(&board, move_str) {
                board.apply_move(mv);
                game_hashes.push(board.hash);
            }
        }
    }

    (board, game_hashes)
}

#[derive(Default)]
struct GoParams {
    depth:     Option<u32>,
    target_ms: Option<u64>,
    hard_ms:   Option<u64>,
    infinite:  bool,
}

fn parse_go_params(line: &str, side: crate::types::Color) -> GoParams {
    let tokens: Vec<&str> = line.split_whitespace().collect();
    let mut params = GoParams::default();

    let mut wtime: Option<u64> = None;
    let mut btime: Option<u64> = None;
    let mut winc: u64 = 0;
    let mut binc: u64 = 0;
    let mut movestogo: Option<u64> = None;

    let mut i = 1;
    while i < tokens.len() {
        match tokens[i] {
            "depth" => {
                if let Some(&v) = tokens.get(i + 1) {
                    params.depth = v.parse().ok();
                    i += 2;
                    continue;
                }
            }
            "movetime" => {
                if let Some(&v) = tokens.get(i + 1) {
                    if let Ok(ms) = v.parse::<u64>() {
                        params.target_ms = Some(ms);
                        params.hard_ms = Some(ms);
                    }
                    i += 2;
                    continue;
                }
            }
            "wtime" => {
                if let Some(&v) = tokens.get(i + 1) { wtime = v.parse().ok(); i += 2; continue; }
            }
            "btime" => {
                if let Some(&v) = tokens.get(i + 1) { btime = v.parse().ok(); i += 2; continue; }
            }
            "winc" => {
                if let Some(&v) = tokens.get(i + 1) { winc = v.parse().unwrap_or(0); i += 2; continue; }
            }
            "binc" => {
                if let Some(&v) = tokens.get(i + 1) { binc = v.parse().unwrap_or(0); i += 2; continue; }
            }
            "movestogo" => {
                if let Some(&v) = tokens.get(i + 1) { movestogo = v.parse().ok(); i += 2; continue; }
            }
            "infinite" => {
                params.infinite = true;
            }
            _ => {}
        }
        i += 1;
    }

    if params.infinite || params.target_ms.is_some() {
        return params;
    }

    let time = if side == crate::types::WHITE { wtime } else { btime };
    let inc  = if side == crate::types::WHITE { winc  } else { binc  };

    if let Some(t) = time {
        let overhead = 50u64;
        let available = t.saturating_sub(overhead);
        let divisor = movestogo.unwrap_or(30).max(1);
        let target = (available / divisor + inc * 2 / 3).max(10);
        // Hard limit: 4× target but no more than 80% of available time
        let hard = (target * 4).min(available * 4 / 5).max(target);
        params.target_ms = Some(target);
        params.hard_ms = Some(hard);
    } else {
        // Fallback when no time info given at all
        params.hard_ms = Some(5_000);
    }

    params
}

fn print_board(board: &Board) {
    use crate::board::{file_of, rank_of};
    eprintln!("  +---+---+---+---+---+---+---+---+");
    for rank in (0..8).rev() {
        eprint!("{} |", rank + 1);
        for file in 0..8u8 {
            let sq = rank * 8 + file;
            let _ = (file_of(sq), rank_of(sq));
            let c = match board.piece_at(sq) {
                None => '.',
                Some(cp) => {
                    let ch = match cp.piece {
                        crate::types::Piece::Pawn   => 'p',
                        crate::types::Piece::Knight => 'n',
                        crate::types::Piece::Bishop => 'b',
                        crate::types::Piece::Rook   => 'r',
                        crate::types::Piece::Queen  => 'q',
                        crate::types::Piece::King   => 'k',
                    };
                    if cp.color == crate::types::WHITE { ch.to_ascii_uppercase() } else { ch }
                }
            };
            eprint!(" {} |", c);
        }
        eprintln!();
        eprintln!("  +---+---+---+---+---+---+---+---+");
    }
    eprintln!("    a   b   c   d   e   f   g   h");
    eprintln!("FEN: {}", board.to_fen());
}
