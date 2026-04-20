use crate::board::Board;
use crate::eval::{evaluate, is_game_over, GameResult, INFINITY, MATE_SCORE};
use crate::movegen::{generate_moves, is_in_check};
use crate::tt::{score_from_tt, score_to_tt, Bound, TranspositionTable};
use crate::types::{Move, Piece, Color};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

pub const MAX_PLY: usize = 128;

// ── LMR table: lmr_table()[depth][move_index] ────────────────────────────────

static LMR_TABLE: OnceLock<[[i32; 64]; 64]> = OnceLock::new();

fn lmr_table() -> &'static [[i32; 64]; 64] {
    LMR_TABLE.get_or_init(|| {
        let mut t = [[0i32; 64]; 64];
        for d in 2..64usize {
            for m in 1..64usize {
                t[d][m] = (0.75 + (d as f64).ln() * (m as f64).ln() / 2.25) as i32;
            }
        }
        t
    })
}

// ── Move ordering ─────────────────────────────────────────────────────────────

const MVV_LVA: [[i32; 6]; 6] = {
    let v = [100, 200, 200, 300, 400, 0];
    let a = [  6,   5,   5,   4,   3, 1];
    let mut t = [[0i32; 6]; 6];
    let mut vi = 0;
    while vi < 6 { let mut ai = 0; while ai < 6 { t[vi][ai] = v[vi]*10 - a[ai]; ai+=1; } vi+=1; }
    t
};

fn piece_index(color: Color, piece: Piece) -> usize {
    (color as usize) * 6 + piece as usize
}

fn score_move(mv: Move, board: &Board, tt_move: Option<Move>, killers: &[Option<Move>; 2], history: &[[i32; 64]; 12]) -> i32 {
    if Some(mv) == tt_move { return 10_000_000; }
    if mv.is_capture() {
        let victim  = board.piece_at(mv.to).map(|cp| cp.piece).unwrap_or(Piece::Pawn);
        let atk     = board.piece_at(mv.from).unwrap().piece;
        let mvvlva  = MVV_LVA[victim as usize][atk as usize];
        // Good capture (victim >= attacker) vs bad capture
        let bonus = if crate::eval::MG_VALUES[victim as usize] >= crate::eval::MG_VALUES[atk as usize] { 2_000_000 } else { 500_000 };
        return bonus + mvvlva;
    }
    if mv.promotion_piece().is_some() { return 900_000; }
    if Some(mv) == killers[0] { return 800_000; }
    if Some(mv) == killers[1] { return 700_000; }
    let cp = board.piece_at(mv.from).unwrap();
    history[piece_index(cp.color, cp.piece)][mv.to as usize]
}

fn sort_moves(moves: &mut Vec<Move>, board: &Board, tt_move: Option<Move>, killers: &[Option<Move>; 2], history: &[[i32; 64]; 12]) {
    moves.sort_unstable_by(|a, b|
        score_move(*b, board, tt_move, killers, history)
            .cmp(&score_move(*a, board, tt_move, killers, history)));
}

// ── Search context ────────────────────────────────────────────────────────────

pub struct SearchContext {
    pub tt:       TranspositionTable,
    pub killers:  [[Option<Move>; 2]; MAX_PLY],
    pub history:  [[i32; 64]; 12],
    /// Hashes from the game played before the search root
    pub game_hashes: Vec<u64>,
    /// Hashes along the current search path (index = ply)
    pub path_hashes: [u64; MAX_PLY],
    pub nodes:    u64,
    pub stop:     Arc<AtomicBool>,
}

impl SearchContext {
    pub fn new(stop: Arc<AtomicBool>, game_hashes: Vec<u64>) -> Self {
        Self {
            tt: TranspositionTable::new(),
            killers: [[None; 2]; MAX_PLY],
            history: [[0; 64]; 12],
            game_hashes,
            path_hashes: [0; MAX_PLY],
            nodes: 0,
            stop,
        }
    }

    pub fn should_stop(&self) -> bool { self.stop.load(Ordering::Relaxed) }

    fn is_repetition(&self, hash: u64, ply: usize) -> bool {
        // Zobrist includes side-to-move, so different-parity matches are impossible.
        // Simply scan all prior hashes.
        if self.game_hashes.iter().any(|&h| h == hash) { return true; }
        for p in 0..ply {
            if self.path_hashes[p] == hash { return true; }
        }
        false
    }

    fn update_history(&mut self, color: Color, piece: Piece, to: u8, depth: i32, good: bool) {
        let idx = piece_index(color, piece);
        let bonus = if good { depth * depth } else { -(depth * depth) };
        self.history[idx][to as usize] += bonus;
        // Cap to prevent overflow
        self.history[idx][to as usize] = self.history[idx][to as usize].clamp(-16384, 16384);
    }
}

// ── Public entry points ───────────────────────────────────────────────────────

pub fn search_depth(board: &Board, depth: u32, stop: Arc<AtomicBool>) -> (Option<Move>, i32) {
    let mut ctx = SearchContext::new(stop, Vec::new());
    root_search(board, depth as i32, -INFINITY, INFINITY, 0, &mut ctx)
}

pub fn iterative_deepening(
    board:      &Board,
    max_depth:  u32,
    target_ms:  Option<u64>,
    stop:       Arc<AtomicBool>,
    game_hashes: Vec<u64>,
    on_info:    &mut dyn FnMut(u32, i32, u64, Option<Move>),
) -> Option<Move> {
    let start = std::time::Instant::now();
    let mut ctx = SearchContext::new(Arc::clone(&stop), game_hashes);
    let mut best_move: Option<Move> = None;
    let mut prev_score = 0i32;

    for depth in 1..=max_depth {
        if ctx.should_stop() { break; }

        let (mv, score) = if depth >= 4 {
            let mut alpha = prev_score - 50;
            let mut beta  = prev_score + 50;
            let mut result: (Option<Move>, i32) = (None, 0);
            loop {
                result = root_search(board, depth as i32, alpha, beta, 0, &mut ctx);
                if ctx.should_stop() { break; }
                if result.1 <= alpha      { alpha = (alpha - 100).max(-INFINITY); }
                else if result.1 >= beta  { beta  = (beta  + 100).min( INFINITY); }
                else { break; }
            }
            result
        } else {
            root_search(board, depth as i32, -INFINITY, INFINITY, 0, &mut ctx)
        };

        if !ctx.should_stop() {
            best_move  = mv;
            prev_score = score;
            on_info(depth, score, ctx.nodes, mv);
        }

        // Stop if we've used the target time
        if let Some(target) = target_ms {
            if start.elapsed().as_millis() as u64 >= target {
                break;
            }
        }
    }
    best_move
}

// ── Root search ───────────────────────────────────────────────────────────────

fn root_search(
    board:  &Board,
    depth:  i32,
    mut alpha: i32,
    beta:   i32,
    ply:    usize,
    ctx:    &mut SearchContext,
) -> (Option<Move>, i32) {
    let tt_move = ctx.tt.probe(board.hash).and_then(|e| e.best_move);
    let mut moves = generate_moves(board);
    if moves.is_empty() { return (None, 0); }

    let ply_idx = ply.min(MAX_PLY - 1);
    sort_moves(&mut moves, board, tt_move, &ctx.killers[ply_idx], &ctx.history);

    let mut best_move  = None;
    let mut best_score = -INFINITY;
    let mut quiet_tried: Vec<Move> = Vec::new();

    ctx.path_hashes[ply_idx] = board.hash;

    for mv in &moves {
        if ctx.should_stop() { break; }
        let child = board.make_move(*mv);
        ctx.nodes += 1;
        let score = -negamax(&child, depth - 1, -beta, -alpha, ply + 1, ctx);
        if score > best_score {
            best_score = score;
            best_move  = Some(*mv);
        }
        if score > alpha {
            alpha = score;
        }
        if !mv.is_capture() && mv.promotion_piece().is_none() {
            quiet_tried.push(*mv);
        }
    }

    // History updates at root
    if let Some(bm) = best_move {
        if !bm.is_capture() && bm.promotion_piece().is_none() {
            let cp = board.piece_at(bm.from).unwrap();
            ctx.update_history(cp.color, cp.piece, bm.to, depth, true);
            for &qm in &quiet_tried {
                if qm != bm {
                    let cp2 = board.piece_at(qm.from).unwrap();
                    ctx.update_history(cp2.color, cp2.piece, qm.to, depth, false);
                }
            }
        }
    }
    (best_move, best_score)
}

// ── Core negamax ──────────────────────────────────────────────────────────────

fn negamax(
    board:     &Board,
    mut depth: i32,
    mut alpha: i32,
    beta:      i32,
    ply:       usize,
    ctx:       &mut SearchContext,
) -> i32 {
    ctx.nodes += 1;
    if ctx.should_stop() { return 0; }

    let ply_idx = ply.min(MAX_PLY - 1);
    ctx.path_hashes[ply_idx] = board.hash;

    // Repetition detection → draw
    if ply > 0 && ctx.is_repetition(board.hash, ply) { return 0; }

    // Mate distance pruning
    let mate_val = MATE_SCORE - ply as i32;
    if -mate_val >= beta { return -mate_val; }
    if  mate_val <= alpha { return alpha; }

    // Terminal / 50-move
    if let Some(result) = is_game_over(board) {
        return match result {
            GameResult::Checkmate   => -(MATE_SCORE - ply as i32),
            GameResult::Stalemate | GameResult::FiftyMoveRule => 0,
        };
    }

    if depth <= 0 { return quiescence(board, alpha, beta, ply, ctx); }

    let in_check = is_in_check(board);

    // Check extension
    if in_check { depth += 1; }

    // TT probe
    let tt_move = if let Some(e) = ctx.tt.probe(board.hash) {
        let ts = score_from_tt(e.score, ply as i32);
        if e.depth >= depth as i8 {
            match e.bound {
                Bound::Exact => return ts,
                Bound::Lower => if ts >= beta  { return ts; }
                Bound::Upper => if ts <= alpha { return ts; }
                Bound::None  => {}
            }
        }
        e.best_move
    } else { None };

    let static_eval = evaluate(board);

    // Reverse futility pruning (static null move)
    if !in_check && depth <= 8 && tt_move.is_none() || !in_check && depth <= 3 {
        let rfp_margin = depth * 80;
        if static_eval - rfp_margin >= beta {
            return static_eval - rfp_margin;
        }
    }

    // Null move pruning
    if !in_check && depth >= 3 && has_non_pawn_material(board, board.side_to_move)
        && static_eval >= beta
    {
        let r = if depth >= 6 { 3 } else { 2 };
        let null_board = make_null_move(board);
        let null_score = -negamax(&null_board, depth - 1 - r, -beta, -beta + 1, ply + 1, ctx);
        if null_score >= beta && !ctx.should_stop() { return beta; }
    }

    // IID: if no TT move at high depth, do a quick search to seed one
    let tt_move = if tt_move.is_none() && depth >= 5 {
        let (iid_mv, _) = root_search(board, depth / 2, -INFINITY, INFINITY, ply, ctx);
        iid_mv
    } else { tt_move };

    let mut moves = generate_moves(board);
    sort_moves(&mut moves, board, tt_move, &ctx.killers[ply_idx], &ctx.history);

    let mut best_score  = -INFINITY;
    let mut best_move:   Option<Move> = None;
    let mut bound       = Bound::Upper;
    let orig_alpha      = alpha;
    let mut quiet_tried: Vec<Move> = Vec::new();

    // Futility pruning flag
    let can_futility = !in_check && depth <= 3
        && static_eval + depth * 100 + 100 < alpha;

    for (i, &mv) in moves.iter().enumerate() {
        if ctx.should_stop() { break; }

        let is_quiet = !mv.is_capture() && mv.promotion_piece().is_none();

        // Futility pruning: skip quiet moves that can't raise alpha
        if can_futility && is_quiet && best_score > -(MATE_SCORE - 200) { continue; }

        let child = board.make_move(mv);
        let gives_check = is_in_check(&child);

        // LMR
        let reduction = if depth >= 3 && i >= 2 && is_quiet && !in_check && !gives_check {
            let d = (depth as usize).min(63);
            let m = i.min(63);
            let r = lmr_table()[d][m];
            // Reduce less for moves with good history
            let cp = board.piece_at(mv.from).unwrap();
            let hist = ctx.history[piece_index(cp.color, cp.piece)][mv.to as usize];
            (r - (hist > 4000) as i32).max(0)
        } else { 0 };

        let score = if reduction > 0 {
            let s = -negamax(&child, depth - 1 - reduction, -alpha - 1, -alpha, ply + 1, ctx);
            if s > alpha { -negamax(&child, depth - 1, -beta, -alpha, ply + 1, ctx) }
            else { s }
        } else if i > 0 {
            let s = -negamax(&child, depth - 1, -alpha - 1, -alpha, ply + 1, ctx);
            if s > alpha && s < beta { -negamax(&child, depth - 1, -beta, -alpha, ply + 1, ctx) }
            else { s }
        } else {
            -negamax(&child, depth - 1, -beta, -alpha, ply + 1, ctx)
        };

        if score > best_score {
            best_score = score;
            best_move  = Some(mv);
        }
        if score >= beta {
            // Beta cutoff — update killers and history
            if is_quiet {
                ctx.killers[ply_idx][1] = ctx.killers[ply_idx][0];
                ctx.killers[ply_idx][0] = Some(mv);
                let cp = board.piece_at(mv.from).unwrap();
                ctx.update_history(cp.color, cp.piece, mv.to, depth, true);
                for &qm in &quiet_tried {
                    let cp2 = board.piece_at(qm.from).unwrap();
                    ctx.update_history(cp2.color, cp2.piece, qm.to, depth, false);
                }
            }
            ctx.tt.store(board.hash, depth as i8, score_to_tt(beta, ply as i32), Bound::Lower, best_move);
            return beta;
        }
        if score > alpha {
            alpha = score;
            bound = Bound::Exact;
        }
        if is_quiet { quiet_tried.push(mv); }
    }

    if best_score == -INFINITY { return -(MATE_SCORE - ply as i32); }

    ctx.tt.store(board.hash, depth as i8,
        score_to_tt(best_score, ply as i32),
        if bound == Bound::Exact { Bound::Exact } else { Bound::Upper },
        best_move);

    if alpha > orig_alpha { alpha } else { best_score }
}

// ── Quiescence search ─────────────────────────────────────────────────────────

fn quiescence(board: &Board, mut alpha: i32, beta: i32, ply: usize, ctx: &mut SearchContext) -> i32 {
    ctx.nodes += 1;
    if ctx.should_stop() { return 0; }

    let stand_pat = evaluate(board);
    if stand_pat >= beta  { return beta; }
    if stand_pat > alpha  { alpha = stand_pat; }

    let mut moves = generate_moves(board);
    // Only captures and promotions
    moves.retain(|mv| mv.is_capture() || mv.promotion_piece().is_some());

    // Score captures for ordering (no killers/history needed here)
    moves.sort_unstable_by(|a, b| {
        let sa = {
            let victim  = board.piece_at(a.to).map(|cp| cp.piece).unwrap_or(Piece::Pawn);
            let atk     = board.piece_at(a.from).unwrap().piece;
            MVV_LVA[victim as usize][atk as usize]
        };
        let sb = {
            let victim  = board.piece_at(b.to).map(|cp| cp.piece).unwrap_or(Piece::Pawn);
            let atk     = board.piece_at(b.from).unwrap().piece;
            MVV_LVA[victim as usize][atk as usize]
        };
        sb.cmp(&sa)
    });

    for mv in moves {
        // Delta pruning: skip captures that can't possibly raise alpha
        if let Some(cap) = board.piece_at(mv.to) {
            let delta = crate::eval::MG_VALUES[cap.piece as usize];
            if stand_pat + delta + 200 < alpha && mv.promotion_piece().is_none() {
                continue;
            }
        }

        let child = board.make_move(mv);
        let score = -quiescence(&child, -beta, -alpha, ply + 1, ctx);
        if score >= beta  { return beta; }
        if score > alpha  { alpha = score; }
    }
    alpha
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn has_non_pawn_material(board: &Board, color: Color) -> bool {
    for sq in 0..64u8 {
        if let Some(cp) = board.piece_at(sq) {
            if cp.color == color && !matches!(cp.piece, Piece::Pawn | Piece::King) {
                return true;
            }
        }
    }
    false
}

fn make_null_move(board: &Board) -> Board {
    use crate::zobrist;
    let mut b = board.clone();
    if let Some(ep) = b.en_passant {
        b.hash ^= zobrist::keys().ep[crate::board::file_of(ep) as usize];
    }
    b.hash ^= zobrist::keys().side;
    b.en_passant  = None;
    b.halfmove_clock = 0;
    b.side_to_move = !b.side_to_move;
    b
}
