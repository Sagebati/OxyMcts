//! Graph colouring seen as a one-player game (Zykov operations), following the internship report.
//!
//! * A *move* is `(u, v, Contraction | Addition)` for two non-adjacent vertices.
//!   Contraction: `u` and `v` must get the same colour (merge them).
//!   Addition: `u` and `v` must get different colours (add the edge).
//! * The game ends when the graph is a clique; its size is then an upper bound on chi(G).
//! * `forced_ub` lets a playout (greedy / DSATUR) end the game early with the colouring it found
//!   on the reduced graph: a proper colouring of the reduced graph is a proper colouring of G.
use oxymcts::GameTrait;
use rand::seq::SliceRandom;
use rand::Rng;
use std::fs;

#[derive(Clone)]
pub struct Graph {
    pub n: usize,
    pub m: usize,
    pub words: usize,
    pub adj: Vec<u64>,
}

impl Graph {
    pub fn parse_dimacs(path: &str) -> Graph {
        let txt = fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"));
        let mut n = 0;
        let mut edges = vec![];
        for line in txt.lines() {
            let mut it = line.split_whitespace();
            match it.next() {
                Some("p") => {
                    it.next();
                    n = it.next().unwrap().parse().unwrap();
                }
                Some("e") => {
                    let a: usize = it.next().unwrap().parse().unwrap();
                    let b: usize = it.next().unwrap().parse().unwrap();
                    if a != b {
                        edges.push((a - 1, b - 1));
                    }
                }
                _ => {}
            }
        }
        let words = (n + 63) / 64;
        let mut adj = vec![0u64; n * words];
        for &(a, b) in &edges {
            adj[a * words + b / 64] |= 1 << (b % 64);
            adj[b * words + a / 64] |= 1 << (a % 64);
        }
        let m = adj.iter().map(|w| w.count_ones() as usize).sum::<usize>() / 2;
        Graph { n, m, words, adj }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Branching {
    /// every non-adjacent pair x {Contraction, Addition} (huge branching factor)
    Full,
    /// report 3.3.1.1: one pair (max degree), two moves -> binary tree
    Degree,
    /// report 3.3.1.2: pair with the most common neighbours (Dutton & Brigham)
    Dutton,
    /// tabu-guided: pair the elite tabu colourings agree on; prune the move they all contradict
    Consensus,
    /// heuristic candidate list: the TOPK best pairs, moves ranked best-first (for progressive widening)
    TopK,
}

#[derive(Clone, Copy, Debug)]
pub struct ZMove {
    pub u: u16,
    pub v: u16,
    pub contract: bool,
}

#[derive(Clone)]
pub struct ZykovState {
    pub n0: usize,
    pub words: usize,
    pub adj: Vec<u64>,
    pub alive: Vec<u64>,
    pub n_alive: usize,
    /// `rep[v]` = vertex that absorbed `v` (itself if alive). Used to rebuild colourings in tests.
    pub rep: Vec<u16>,
    pub clique: bool,
    pub forced_ub: Option<usize>,
    pub branching: Branching,
    /// reward normalisation: DSATUR bound and clique lower bound at the root
    pub ub0: usize,
    pub lb: usize,
    /// degree of each alive vertex in the reduced graph, maintained by `do_move`
    pub deg: Vec<u16>,
    /// number of edges among alive vertices (clique test in O(1))
    pub m: usize,
    /// two independent polynomial hashes of the reduced graph (see `canon_hash`)
    pub h: (u64, u64),
    keys: &'static Keys,
}

/// Hash keys: random values modulo the Mersenne prime 2^61 - 1, one per vertex index, for two
/// independent hashes (edge factors r, vertex keys v).
pub struct Keys { r1: Vec<u64>, r2: Vec<u64>, v1: Vec<u64>, v2: Vec<u64> }
const P61: u64 = (1 << 61) - 1;
fn keys() -> &'static Keys {
    static K: std::sync::OnceLock<Keys> = std::sync::OnceLock::new();
    K.get_or_init(|| {
        let mut x = 0x2545_f491_4f6c_dd1du64;
        let mut next = move || { // splitmix64
            x = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
            let mut z = x;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
            (z ^ (z >> 31)) % P61
        };
        let n = 1 << 16;
        Keys { r1: (0..n).map(|_| next()).collect(), r2: (0..n).map(|_| next()).collect(),
               v1: (0..n).map(|_| next()).collect(), v2: (0..n).map(|_| next()).collect() }
    })
}
#[inline]
fn red61(x: u128) -> u64 {
    let x = (x & P61 as u128) + (x >> 61);
    let x = (x & P61 as u128) + (x >> 61);
    let x = x as u64;
    if x >= P61 { x - P61 } else { x }
}
#[inline]
fn mul61(a: u64, b: u64) -> u64 { red61(a as u128 * b as u128) }
#[inline]
fn add61(a: u64, b: u64) -> u64 { let s = a + b; if s >= P61 { s - P61 } else { s } }
#[inline]
fn sub61(a: u64, b: u64) -> u64 { if a >= b { a - b } else { a + P61 - b } }

#[inline]
fn bits(row: &[u64]) -> impl Iterator<Item = usize> + '_ {
    row.iter().enumerate().flat_map(|(wi, &w)| {
        let mut w = w;
        std::iter::from_fn(move || {
            if w == 0 {
                None
            } else {
                let b = w.trailing_zeros() as usize;
                w &= w - 1;
                Some(wi * 64 + b)
            }
        })
    })
}

impl ZykovState {
    pub fn new(g: &Graph, branching: Branching) -> Self {
        let mut alive = vec![0u64; g.words];
        for v in 0..g.n {
            alive[v / 64] |= 1 << (v % 64);
        }
        let mut s = ZykovState {
            n0: g.n,
            words: g.words,
            adj: g.adj.clone(),
            alive,
            n_alive: g.n,
            rep: (0..g.n as u16).collect(),
            clique: false,
            forced_ub: None,
            branching,
            ub0: g.n,
            lb: 1,
            deg: vec![0; g.n],
            m: 0,
            h: (0, 0),
            keys: keys(),
        };
        for v in 0..g.n { s.deg[v] = s.row(v).iter().map(|w| w.count_ones()).sum::<u32>() as u16; }
        s.m = s.deg.iter().map(|&d| d as usize).sum::<usize>() / 2;
        s.h = s.hash_from_scratch();
        s.clique = s.is_clique();
        s.lb = s.greedy_clique();
        s.ub0 = crate::heuristics::dsatur(&s, &mut rand::thread_rng(), false).0;
        s
    }

    #[inline]
    pub fn row(&self, v: usize) -> &[u64] {
        &self.adj[v * self.words..(v + 1) * self.words]
    }
    #[inline]
    pub fn degree(&self, v: usize) -> usize {
        self.deg[v] as usize
    }
    #[inline]
    pub fn adjacent(&self, u: usize, v: usize) -> bool {
        self.adj[u * self.words + v / 64] >> (v % 64) & 1 == 1
    }
    pub fn alive_vertices(&self) -> Vec<usize> {
        bits(&self.alive).collect()
    }
    /// Alive vertex that (transitively) absorbed `v`.
    pub fn find(&self, mut v: usize) -> usize {
        while self.rep[v] as usize != v { v = self.rep[v] as usize; }
        v
    }
    /// Hash of the reduced graph, independent of the order in which the moves were played.
    /// A contraction keeps the smaller vertex index, so an alive vertex is always the smallest
    /// original vertex of its class: that index is an order-independent name. Each hash is
    ///     H = sum over alive u of V[u] + sum over edges {a, b} of R[a] * R[b]   (mod 2^61 - 1)
    /// with random V, R: two different graphs collide with probability <= 2 / 2^61 per hash
    /// (Schwartz-Zippel), and `do_move` updates H with one addition per neighbour.
    pub fn canon_hash(&self) -> u128 { ((self.h.0 as u128) << 64) | self.h.1 as u128 }
    pub fn hash_from_scratch(&self) -> (u64, u64) {
        let k = self.keys;
        let (mut h1, mut h2) = (0u64, 0u64);
        for u in self.alive_vertices() {
            h1 = add61(h1, k.v1[u]);
            h2 = add61(h2, k.v2[u]);
            for w in bits(self.row(u)).filter(|&w| w > u) {
                h1 = add61(h1, mul61(k.r1[u], k.r1[w]));
                h2 = add61(h2, mul61(k.r2[u], k.r2[w]));
            }
        }
        (h1, h2)
    }
    pub fn ub(&self) -> usize {
        self.forced_ub.unwrap_or(self.n_alive)
    }

    #[inline]
    fn is_clique(&self) -> bool { 2 * self.m == self.n_alive * (self.n_alive - 1) }
    /// Reference check (tests): degrees, edge count and clique flag recomputed from the bitsets.
    pub fn check_invariants(&self) {
        let mut m2 = 0;
        for v in self.alive_vertices() {
            let d = self.row(v).iter().map(|w| w.count_ones() as usize).sum::<usize>();
            assert_eq!(d, self.deg[v] as usize, "degree of {}", v);
            assert!(bits(self.row(v)).all(|w| self.alive[w / 64] >> (w % 64) & 1 == 1), "edge to a dead vertex");
            assert!(self.find(v) == v && (0..self.n0).filter(|&x| self.find(x) == v).min() == Some(v), "survivor is not the class minimum");
            m2 += d;
        }
        assert_eq!(m2 / 2, self.m);
        assert_eq!(self.clique, bits(&self.alive).all(|v| self.row(v).iter().map(|w| w.count_ones() as usize).sum::<usize>() + 1 == self.n_alive));
        assert_eq!(self.h, self.hash_from_scratch());
    }

    /// Cheap greedy clique (lower bound on chi), highest-degree-first.
    fn greedy_clique(&self) -> usize {
        let mut vs = self.alive_vertices();
        vs.sort_by_key(|&v| std::cmp::Reverse(self.degree(v)));
        let mut cand = self.alive.clone();
        let mut size = 0;
        for v in vs {
            if cand[v / 64] >> (v % 64) & 1 == 1 {
                size += 1;
                for (c, r) in cand.iter_mut().zip(self.row(v)) {
                    *c &= r;
                }
            }
        }
        size
    }

    fn non_neighbours(&self, u: usize) -> impl Iterator<Item = usize> + '_ {
        let row = self.row(u);
        bits(&self.alive).filter(move |&v| v != u && row[v / 64] >> (v % 64) & 1 == 0)
    }

    /// Report's rule: the alive vertex of highest degree that is not universal, paired with its
    /// non-neighbour of highest degree (ties: smallest index). Plain word loops over the bitsets.
    /// Reference version of `degree_pair` (tests).
    pub fn degree_pair_ref(&self) -> Option<(usize, usize)> {
        let (mut bu, mut bd) = (usize::MAX, 0);
        for u in bits(&self.alive) {
            let d = self.degree(u);
            if d + 1 < self.n_alive && (bu == usize::MAX || d > bd) { bu = u; bd = d; }
        }
        if bu == usize::MAX { return None; }
        let v = self.non_neighbours(bu).max_by_key(|&v| (self.degree(v), std::cmp::Reverse(v)))?;
        Some((bu, v))
    }
    pub fn degree_pair_pub(&self) -> Option<(usize, usize)> { self.degree_pair() }

    fn degree_pair(&self) -> Option<(usize, usize)> {
        let full = self.n_alive as u16 - 1;
        let (mut bu, mut bd) = (usize::MAX, 0u16);
        for (wi, &word) in self.alive.iter().enumerate() {
            let mut b = word;
            while b != 0 {
                let u = wi * 64 + b.trailing_zeros() as usize;
                b &= b - 1;
                let d = self.deg[u];
                if d < full && (bu == usize::MAX || d > bd) { bu = u; bd = d; }
            }
        }
        if bu == usize::MAX { return None; }
        let row = self.row(bu);
        let (mut bv, mut vd) = (usize::MAX, 0u16);
        for (wi, (&a, &r)) in self.alive.iter().zip(row).enumerate() {
            let mut b = a & !r;
            if wi == bu / 64 { b &= !(1u64 << (bu % 64)); }
            while b != 0 {
                let v = wi * 64 + b.trailing_zeros() as usize;
                b &= b - 1;
                let d = self.deg[v];
                if bv == usize::MAX || d > vd { bv = v; vd = d; }
            }
        }
        (bv != usize::MAX).then(|| (bu, bv))
    }

    fn dutton_pair(&self) -> Option<(usize, usize)> {
        let mut best = None;
        let mut best_s = 0;
        for u in bits(&self.alive) {
            for v in self.non_neighbours(u).filter(|&v| v > u) {
                let s: u32 = self.row(u).iter().zip(self.row(v)).map(|(a, b)| (a & b).count_ones()).sum();
                if best.is_none() || s as usize > best_s {
                    best = Some((u, v));
                    best_s = s as usize;
                }
            }
        }
        best
    }
}

pub const TOPK: usize = 16;

impl ZykovState {
    /// Best-first candidate moves. Score of a non-adjacent pair: agreement of the elite tabu
    /// colourings (same colour) if any, then common neighbours (Dutton), then degree sum.
    /// Contraction comes first when the pair is likely to share a colour; a pair on which >= 90%
    /// of >= 3 elite colourings agree only keeps its Contraction (the Addition is pruned).
    /// Same ranking as `topk_moves_ref`, without scoring all O(n^2) pairs: the agreement of a pair
    /// is counted only for pairs that share a colour in some elite colouring (walking the colour
    /// classes), and common neighbours are computed only for the pairs at the top agreement
    /// levels that can still enter the top k.
    pub fn topk_moves(&self, k: usize) -> Vec<ZMove> {
        let n_elite = crate::sota::ELITE.with(|e| e.borrow().len());
        if n_elite == 0 { return self.topk_moves_ref(k); }
        let alive = self.alive_vertices();
        let deg: Vec<usize> = { let mut d = vec![0; self.n0]; for &u in &alive { d[u] = self.degree(u); } d };
        let by_level: Vec<Vec<(usize, usize)>> = crate::sota::ELITE.with(|e| {
            let e = e.borrow();
            // colour classes of each elite colouring, restricted to alive vertices
            let classes: Vec<Vec<Vec<u16>>> = e.iter().map(|(_, c)| {
                let mut cl: Vec<Vec<u16>> = vec![];
                for &u in &alive {
                    let col = c[u] as usize;
                    if cl.len() <= col { cl.resize(col + 1, vec![]); }
                    cl[col].push(u as u16);
                }
                cl
            }).collect();
            let mut cnt = vec![0u8; self.n0];
            let mut touched: Vec<usize> = vec![];
            let mut by_level: Vec<Vec<(usize, usize)>> = vec![vec![]; e.len() + 1];
            for &u in &alive {
                for (ei, (_, c)) in e.iter().enumerate() {
                    for &v in &classes[ei][c[u] as usize] {
                        let v = v as usize;
                        if v <= u { continue; }
                        if cnt[v] == 0 { touched.push(v); }
                        cnt[v] += 1;
                    }
                }
                for &v in &touched {
                    if !self.adjacent(u, v) { by_level[cnt[v] as usize].push((u, v)); }
                    cnt[v] = 0;
                }
                touched.clear();
            }
            by_level
        });
        // take whole agreement levels from the top until k pairs are reached
        let mut cands: Vec<((usize, usize, usize), usize, usize)> = vec![];
        for level in (1..by_level.len()).rev() {
            if cands.len() >= k { break; }
            for &(u, v) in &by_level[level] {
                let common: u32 = self.row(u).iter().zip(self.row(v)).map(|(a, b)| (a & b).count_ones()).sum();
                cands.push(((level, common as usize, deg[u] + deg[v]), u, v));
            }
        }
        if cands.len() < k { return self.topk_moves_ref(k); } // too few agreeing pairs: full scan
        cands.select_nth_unstable_by(k - 1, |a, b| b.0.cmp(&a.0));
        cands.truncate(k);
        cands.sort_by(|a, b| b.0.cmp(&a.0));
        Self::order_moves(cands, n_elite)
    }

    pub fn topk_moves_ref(&self, k: usize) -> Vec<ZMove> {
        let alive = self.alive_vertices();
        let deg: Vec<usize> = (0..self.n0).map(|v| self.degree(v)).collect();
        crate::sota::ELITE.with(|e| {
            let e = e.borrow();
            let mut cands: Vec<((usize, usize, usize), usize, usize)> = vec![];
            for (i, &u) in alive.iter().enumerate() {
                for &v in &alive[i + 1..] {
                    if self.adjacent(u, v) { continue; }
                    let agree = e.iter().filter(|(_, c)| c[u] == c[v]).count();
                    let common: u32 = self.row(u).iter().zip(self.row(v)).map(|(a, b)| (a & b).count_ones()).sum();
                    cands.push(((agree, common as usize, deg[u] + deg[v]), u, v));
                }
            }
            let k = k.min(cands.len());
            if k == 0 { return vec![]; }
            cands.select_nth_unstable_by(k - 1, |a, b| b.0.cmp(&a.0));
            cands.truncate(k);
            cands.sort_by(|a, b| b.0.cmp(&a.0));
            Self::order_moves(cands, e.len())
        })
    }

    /// Contraction first if the pair is likely to share a colour; prune the Addition if >= 90%
    /// of >= 3 elite colourings agree.
    fn order_moves(cands: Vec<((usize, usize, usize), usize, usize)>, n_elite: usize) -> Vec<ZMove> {
        {
            let mut out = vec![];
            for ((agree, _, _), u, v) in cands {
                let (u16_, v16) = (u as u16, v as u16);
                let c = ZMove { u: u16_, v: v16, contract: true };
                let a = ZMove { u: u16_, v: v16, contract: false };
                let frac = if n_elite == 0 { 1.0 } else { agree as f64 / n_elite as f64 };
                if n_elite >= 3 && frac >= 0.9 { out.push(c); }
                else if frac >= 0.5 { out.push(c); out.push(a); }
                else { out.push(a); out.push(c); }
            }
            out
        }
    }
}

impl GameTrait for ZykovState {
    type Player = ();
    type Move = ZMove;

    fn legals_moves(&self) -> Vec<ZMove> {
        crate::profile::timed(crate::profile::LEGAL, || self.legals_moves_inner())
    }
    fn do_move(&mut self, m: &ZMove) {
        crate::profile::timed(crate::profile::DO_MOVE, || self.do_move_inner(m))
    }
    fn get_winner(&self) {}
    fn player_turn(&self) {}
    /// Not used by the default policies (they never look at it).
    fn hash(&self) -> u64 {
        self.n_alive as u64
    }
    fn is_final(&self) -> bool {
        self.forced_ub.is_some() || self.clique
    }
}

impl ZykovState {
    pub fn legals_moves_inner_pub(&self) -> Vec<ZMove> { self.legals_moves_inner() }
    fn legals_moves_inner(&self) -> Vec<ZMove> {
        if self.is_final() {
            return vec![];
        }
        let two = |(u, v): (usize, usize)| {
            vec![
                ZMove { u: u as u16, v: v as u16, contract: true },
                ZMove { u: u as u16, v: v as u16, contract: false },
            ]
        };
        match self.branching {
            Branching::Degree => self.degree_pair().map(two).unwrap_or_default(),
            Branching::Dutton => self.dutton_pair().map(two).unwrap_or_default(),
            Branching::Consensus => match crate::sota::consensus_pair(self) {
                None => self.degree_pair().map(two).unwrap_or_default(),
                Some((u, v, agree)) => {
                    let mut m = two((u, v));
                    let n_elite = crate::sota::ELITE.with(|e| e.borrow().len());
                    if n_elite >= 3 && agree >= 0.9 { m.truncate(1); } // keep only Contraction
                    m
                }
            },
            Branching::TopK => self.topk_moves(TOPK),
            Branching::Full => {
                let mut out = vec![];
                for u in bits(&self.alive) {
                    for v in self.non_neighbours(u).filter(|&v| v > u) {
                        out.extend(two((u, v)));
                    }
                }
                out
            }
        }
    }

    pub fn do_move_inner(&mut self, mv: &ZMove) {
        let (mut u, mut v) = (mv.u as usize, mv.v as usize);
        let w = self.words;
        let k = self.keys;
        if mv.contract {
            // merge the larger index into the smaller one (survivor = smallest vertex of the class)
            if u > v { std::mem::swap(&mut u, &mut v); }
            let (ou, bu, ov, bv) = (u / 64, 1u64 << (u % 64), v / 64, 1u64 << (v % 64));
            let (mut s1, mut s2, mut n1, mut n2) = (0u128, 0u128, 0u128, 0u128);
            let mut common = 0usize;
            for i in 0..w {
                let rv = self.adj[v * w + i];
                if rv == 0 { continue; }
                let ru = self.adj[u * w + i];
                common += (rv & ru).count_ones() as usize;
                // three branch-free passes over bit masks of this word:
                // every neighbour x of v loses v; new neighbours of u gain u; common ones lose a degree
                let mut b = rv;
                while b != 0 {
                    let x = i * 64 + b.trailing_zeros() as usize;
                    b &= b - 1;
                    self.adj[x * w + ov] &= !bv;
                    s1 += k.r1[x] as u128;
                    s2 += k.r2[x] as u128;
                }
                let mut b = rv & !ru;
                while b != 0 {
                    let x = i * 64 + b.trailing_zeros() as usize;
                    b &= b - 1;
                    self.adj[x * w + ou] |= bu;
                    n1 += k.r1[x] as u128;
                    n2 += k.r2[x] as u128;
                }
                let mut b = rv & ru;
                while b != 0 {
                    let x = i * 64 + b.trailing_zeros() as usize;
                    b &= b - 1;
                    self.deg[x] -= 1;
                }
                self.adj[u * w + i] = ru | rv;
                self.adj[v * w + i] = 0;
            }
            self.deg[u] += self.deg[v] - common as u16;
            self.deg[v] = 0;
            self.m -= common;
            // H -= V[v] + R[v] * sum_{x in N(v)} R[x];  H += R[u] * sum_{x in N(v) \ N(u)} R[x]
            self.h.0 = add61(sub61(sub61(self.h.0, k.v1[v]), mul61(k.r1[v], red61(s1))), mul61(k.r1[u], red61(n1)));
            self.h.1 = add61(sub61(sub61(self.h.1, k.v2[v]), mul61(k.r2[v], red61(s2))), mul61(k.r2[u], red61(n2)));
            self.alive[v / 64] &= !(1 << (v % 64));
            self.rep[v] = u as u16;
            self.n_alive -= 1;
        } else {
            self.adj[u * w + v / 64] |= 1 << (v % 64);
            self.adj[v * w + u / 64] |= 1 << (u % 64);
            self.deg[u] += 1;
            self.deg[v] += 1;
            self.m += 1;
            self.h.0 = add61(self.h.0, mul61(k.r1[u], k.r1[v]));
            self.h.1 = add61(self.h.1, mul61(k.r2[u], k.r2[v]));
        }
        self.clique = self.is_clique();
    }
}

/// Random binary-tree-style walk used by a baseline: apply `k` random Zykov moves.
pub fn random_walk<R: Rng>(s: &mut ZykovState, k: usize, rng: &mut R) {
    for _ in 0..k {
        let mv = s.legals_moves();
        match mv.choose(rng) {
            Some(m) => s.do_move(m),
            None => break,
        }
    }
}
