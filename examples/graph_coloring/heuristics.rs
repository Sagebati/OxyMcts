//! Constructive heuristics (Seq / greedy and DSATUR) run on the (reduced) graph of a state.
use crate::zykov::ZykovState;
use rand::seq::SliceRandom;
use rand::Rng;

fn first_free(used: &[u64]) -> usize {
    for (i, &w) in used.iter().enumerate() {
        if w != u64::MAX {
            return i * 64 + (!w).trailing_zeros() as usize;
        }
    }
    used.len() * 64
}

/// DSATUR (Brelaz). Returns (#colours, colour per original vertex index; usize::MAX if dead).
/// `random_ties`: break ties randomly instead of by smallest index (report uses deterministic).
pub fn dsatur<R: Rng>(s: &ZykovState, rng: &mut R, random_ties: bool) -> (usize, Vec<usize>) {
    let vs = s.alive_vertices();
    let cw = (vs.len() + 63) / 64 + 1;
    let mut color = vec![usize::MAX; s.n0];
    let mut nbr_colors = vec![0u64; s.n0 * cw];
    let mut sat = vec![0usize; s.n0];
    let deg: Vec<usize> = (0..s.n0).map(|v| s.degree(v)).collect();
    let mut uncolored = vs.clone();
    let mut ncol = 0;
    while !uncolored.is_empty() {
        let (mut bi, mut bkey, mut ties) = (0, (0usize, 0usize), 0u32);
        for (i, &v) in uncolored.iter().enumerate() {
            let key = (sat[v], deg[v]);
            if i == 0 || key > bkey {
                bi = i;
                bkey = key;
                ties = 1;
            } else if random_ties && key == bkey {
                ties += 1;
                if rng.gen_range(0..ties) == 0 {
                    bi = i;
                }
            }
        }
        let v = uncolored.swap_remove(bi);
        let c = first_free(&nbr_colors[v * cw..(v + 1) * cw]);
        color[v] = c;
        ncol = ncol.max(c + 1);
        let row = s.row(v);
        for &w in &uncolored {
            if row[w / 64] >> (w % 64) & 1 == 1 && nbr_colors[w * cw + c / 64] >> (c % 64) & 1 == 0 {
                nbr_colors[w * cw + c / 64] |= 1 << (c % 64);
                sat[w] += 1;
            }
        }
    }
    (ncol, color)
}

/// Seq: greedy colouring in a random order (report: "nodes are shuffled before the simulation").
pub fn greedy<R: Rng>(s: &ZykovState, rng: &mut R) -> (usize, Vec<usize>) {
    let mut vs = s.alive_vertices();
    vs.shuffle(rng);
    let cw = (vs.len() + 63) / 64 + 1;
    let mut color = vec![usize::MAX; s.n0];
    let mut used = vec![0u64; cw];
    let mut ncol = 0;
    for &v in &vs {
        used.iter_mut().for_each(|x| *x = 0);
        for w in 0..s.n0 {
            if s.row(v)[w / 64] >> (w % 64) & 1 == 1 && color[w] != usize::MAX {
                used[color[w] / 64] |= 1 << (color[w] % 64);
            }
        }
        let c = first_free(&used);
        color[v] = c;
        ncol = ncol.max(c + 1);
    }
    (ncol, color)
}
