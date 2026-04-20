use crate::board::CastlingRights;
use std::sync::OnceLock;

static KEYS: OnceLock<ZobristKeys> = OnceLock::new();

pub struct ZobristKeys {
    // [color 0=white,1=black][piece 0..5][square 0..63]
    pub pieces: [[[u64; 64]; 6]; 2],
    pub side: u64,
    pub castling: [u64; 16],
    pub ep: [u64; 8], // indexed by file
}

fn xorshift(s: u64) -> u64 {
    let s = s ^ (s << 13);
    let s = s ^ (s >> 7);
    s ^ (s << 17)
}

impl ZobristKeys {
    fn new() -> Self {
        let mut s = 0x9e3779b97f4a7c15_u64; // fractional part of golden ratio
        macro_rules! next {
            () => {{
                s = xorshift(s);
                s
            }};
        }

        let mut pieces = [[[0u64; 64]; 6]; 2];
        for c in 0..2 {
            for p in 0..6 {
                for sq in 0..64 {
                    pieces[c][p][sq] = next!();
                }
            }
        }
        let side = next!();
        let mut castling = [0u64; 16];
        for k in &mut castling {
            *k = next!();
        }
        let mut ep = [0u64; 8];
        for k in &mut ep {
            *k = next!();
        }
        ZobristKeys { pieces, side, castling, ep }
    }
}

pub fn keys() -> &'static ZobristKeys {
    KEYS.get_or_init(ZobristKeys::new)
}

pub fn castling_index(c: &CastlingRights) -> usize {
    (c.white_kingside as usize)
        | ((c.white_queenside as usize) << 1)
        | ((c.black_kingside as usize) << 2)
        | ((c.black_queenside as usize) << 3)
}
