// Pre-computed attack tables and O(1) sliding attack functions.
//
// Ray direction indices:
//   0=N (+8), 1=NE (+9), 2=E (+1), 3=NW (+7)  ← "positive" (increasing sq index)
//   4=S (-8), 5=SW (-9), 6=W (-1), 7=SE (-7)  ← "negative" (decreasing sq index)
//
// Blocker technique:
//   pos_ray: first blocker = trailing_zeros (LSB) of (ray & occ)
//   neg_ray: first blocker = 63 - leading_zeros (MSB) of (ray & occ)

pub const N:  usize = 0;
pub const NE: usize = 1;
pub const E:  usize = 2;
pub const NW: usize = 3;
pub const S:  usize = 4;
pub const SW: usize = 5;
pub const W:  usize = 6;
pub const SE: usize = 7;

pub const KNIGHT_ATTACKS: [u64; 64] = gen_knight_attacks();
pub const KING_ATTACKS:   [u64; 64] = gen_king_attacks();
// PAWN_ATTACKS[0] = white pawn attacks, [1] = black pawn attacks
pub const PAWN_ATTACKS: [[u64; 64]; 2] = gen_pawn_attacks();
pub const RAY_ATTACKS:  [[u64; 64]; 8] = gen_ray_attacks();

const fn bb_at(file: i32, rank: i32) -> u64 {
    1u64 << (rank as usize * 8 + file as usize)
}

const fn gen_knight_attacks() -> [u64; 64] {
    let deltas: [(i32, i32); 8] = [(1,2),(2,1),(2,-1),(1,-2),(-1,-2),(-2,-1),(-2,1),(-1,2)];
    let mut table = [0u64; 64];
    let mut sq = 0usize;
    while sq < 64 {
        let f = (sq % 8) as i32;
        let r = (sq / 8) as i32;
        let mut bb = 0u64;
        let mut i = 0;
        while i < 8 {
            let nf = f + deltas[i].0;
            let nr = r + deltas[i].1;
            if nf >= 0 && nf < 8 && nr >= 0 && nr < 8 { bb |= bb_at(nf, nr); }
            i += 1;
        }
        table[sq] = bb;
        sq += 1;
    }
    table
}

const fn gen_king_attacks() -> [u64; 64] {
    let deltas: [(i32, i32); 8] = [(1,0),(-1,0),(0,1),(0,-1),(1,1),(1,-1),(-1,1),(-1,-1)];
    let mut table = [0u64; 64];
    let mut sq = 0usize;
    while sq < 64 {
        let f = (sq % 8) as i32;
        let r = (sq / 8) as i32;
        let mut bb = 0u64;
        let mut i = 0;
        while i < 8 {
            let nf = f + deltas[i].0;
            let nr = r + deltas[i].1;
            if nf >= 0 && nf < 8 && nr >= 0 && nr < 8 { bb |= bb_at(nf, nr); }
            i += 1;
        }
        table[sq] = bb;
        sq += 1;
    }
    table
}

const fn gen_pawn_attacks() -> [[u64; 64]; 2] {
    let mut table = [[0u64; 64]; 2];
    let mut sq = 0usize;
    while sq < 64 {
        let f = (sq % 8) as i32;
        let r = (sq / 8) as i32;
        // White (0): attacks rank+1, file±1
        let mut wb = 0u64;
        if r < 7 {
            if f > 0 { wb |= bb_at(f - 1, r + 1); }
            if f < 7 { wb |= bb_at(f + 1, r + 1); }
        }
        table[0][sq] = wb;
        // Black (1): attacks rank-1, file±1
        let mut blk = 0u64;
        if r > 0 {
            if f > 0 { blk |= bb_at(f - 1, r - 1); }
            if f < 7 { blk |= bb_at(f + 1, r - 1); }
        }
        table[1][sq] = blk;
        sq += 1;
    }
    table
}

const fn gen_ray_attacks() -> [[u64; 64]; 8] {
    let mut table = [[0u64; 64]; 8];
    let mut sq = 0usize;
    while sq < 64 {
        let f = (sq % 8) as i32;
        let r = (sq / 8) as i32;

        // N (+8)
        { let mut nr = r + 1; let mut bb = 0u64;
          while nr < 8 { bb |= bb_at(f, nr); nr += 1; } table[N][sq] = bb; }
        // NE (+9)
        { let mut nf = f+1; let mut nr = r+1; let mut bb = 0u64;
          while nf < 8 && nr < 8 { bb |= bb_at(nf, nr); nf += 1; nr += 1; } table[NE][sq] = bb; }
        // E (+1)
        { let mut nf = f + 1; let mut bb = 0u64;
          while nf < 8 { bb |= bb_at(nf, r); nf += 1; } table[E][sq] = bb; }
        // NW (+7)
        { let mut nf = f-1; let mut nr = r+1; let mut bb = 0u64;
          while nf >= 0 && nr < 8 { bb |= bb_at(nf, nr); nf -= 1; nr += 1; } table[NW][sq] = bb; }
        // S (-8)
        { let mut nr = r - 1; let mut bb = 0u64;
          while nr >= 0 { bb |= bb_at(f, nr); nr -= 1; } table[S][sq] = bb; }
        // SW (-9)
        { let mut nf = f-1; let mut nr = r-1; let mut bb = 0u64;
          while nf >= 0 && nr >= 0 { bb |= bb_at(nf, nr); nf -= 1; nr -= 1; } table[SW][sq] = bb; }
        // W (-1)
        { let mut nf = f - 1; let mut bb = 0u64;
          while nf >= 0 { bb |= bb_at(nf, r); nf -= 1; } table[W][sq] = bb; }
        // SE (-7)
        { let mut nf = f+1; let mut nr = r-1; let mut bb = 0u64;
          while nf < 8 && nr >= 0 { bb |= bb_at(nf, nr); nf += 1; nr -= 1; } table[SE][sq] = bb; }

        sq += 1;
    }
    table
}

#[inline(always)]
fn pos_ray(sq: u8, occ: u64, dir: usize) -> u64 {
    let ray = RAY_ATTACKS[dir][sq as usize];
    let blocker = ray & occ;
    if blocker == 0 { ray } else { ray ^ RAY_ATTACKS[dir][blocker.trailing_zeros() as usize] }
}

#[inline(always)]
fn neg_ray(sq: u8, occ: u64, dir: usize) -> u64 {
    let ray = RAY_ATTACKS[dir][sq as usize];
    let blocker = ray & occ;
    if blocker == 0 { ray } else { ray ^ RAY_ATTACKS[dir][(63 - blocker.leading_zeros()) as usize] }
}

#[inline(always)]
pub fn rook_attacks(sq: u8, occ: u64) -> u64 {
    pos_ray(sq, occ, N) | pos_ray(sq, occ, E) | neg_ray(sq, occ, S) | neg_ray(sq, occ, W)
}

#[inline(always)]
pub fn bishop_attacks(sq: u8, occ: u64) -> u64 {
    pos_ray(sq, occ, NE) | pos_ray(sq, occ, NW) | neg_ray(sq, occ, SE) | neg_ray(sq, occ, SW)
}

#[inline(always)]
pub fn queen_attacks(sq: u8, occ: u64) -> u64 {
    rook_attacks(sq, occ) | bishop_attacks(sq, occ)
}
