use crate::types::Move;

pub const TT_SIZE: usize = 1 << 22; // 4 M entries ≈ 96 MB

#[derive(Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Bound {
    None  = 0,
    Exact = 1,
    Lower = 2, // score is a lower bound (beta cutoff)
    Upper = 3, // score is an upper bound (all-node)
}

#[derive(Clone, Copy)]
pub struct TtEntry {
    pub key:       u64,
    pub score:     i32,
    pub best_move: Option<Move>,
    pub depth:     i8,
    pub bound:     Bound,
}

impl TtEntry {
    const EMPTY: Self = Self {
        key: 0, score: 0, best_move: None, depth: -1, bound: Bound::None,
    };
}

pub struct TranspositionTable {
    entries: Box<[TtEntry]>,
}

impl TranspositionTable {
    pub fn new() -> Self {
        Self { entries: vec![TtEntry::EMPTY; TT_SIZE].into_boxed_slice() }
    }

    #[inline]
    fn index(&self, key: u64) -> usize {
        (key as usize) & (TT_SIZE - 1)
    }

    pub fn probe(&self, key: u64) -> Option<&TtEntry> {
        let e = &self.entries[self.index(key)];
        if e.bound != Bound::None && e.key == key { Some(e) } else { None }
    }

    pub fn store(&mut self, key: u64, depth: i8, score: i32, bound: Bound, best_move: Option<Move>) {
        let idx = self.index(key);
        let e = &mut self.entries[idx];
        // Replace if: empty, same key, or deeper search
        if e.bound == Bound::None || e.key == key || depth >= e.depth {
            *e = TtEntry { key, score, best_move, depth, bound };
        }
    }

    pub fn clear(&mut self) {
        self.entries.fill(TtEntry::EMPTY);
    }
}

// Adjust mate scores when storing/retrieving from TT.
// Mate scores encode distance-to-mate from the *current* node; TT stores them
// relative to the node, so we must add/subtract ply at store/retrieve time.
pub fn score_to_tt(score: i32, ply: i32) -> i32 {
    if score > 800_000 { score + ply }
    else if score < -800_000 { score - ply }
    else { score }
}

pub fn score_from_tt(score: i32, ply: i32) -> i32 {
    if score > 800_000 { score - ply }
    else if score < -800_000 { score + ply }
    else { score }
}
