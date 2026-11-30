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
    /// `lab[u]` = smallest original vertex merged into alive vertex `u` (order-independent name)
    pub lab: Vec<u16>,
    /// Zobrist hash of the reduced graph over the `lab` names, updated at each move
    pub zh: u128,
}

/// 128-bit Zobrist key of an edge {a, b} (or of a vertex: b = u16::MAX), from splitmix64.
#[inline]
fn zkey(a: u16, b: u16) -> u128 {
    let (a, b) = if a <= b { (a, b) } else { (b, a) };
    let mix = |mut x: u64| { x = x.wrapping_add(0x9e37_79b9_7f4a_7c15); x = (x ^ (x >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
                             x = (x ^ (x >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb); x ^ (x >> 31) };
    let k = ((a as u64) << 16) | b as u64;
    ((mix(k) as u128) << 64) | mix(k ^ 0xdead_beef_0000_0000) as u128
}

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
            lab: (0..g.n as u16).collect(),
            zh: 0,
        };
        s.zh = s.zobrist_from_scratch();
        s.clique = s.compute_clique();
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
        self.row(v).iter().map(|w| w.count_ones() as usize).sum()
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
    /// Hash of the reduced graph, independent of the order in which the moves were played: vertices
    /// are named by the smallest original vertex they absorbed, and the hash is the XOR of a random
    /// key per vertex and per edge (Zobrist). Two move sequences reaching the same graph (contract ab
    /// then cd, or cd then ab) get the same hash. Maintained incrementally by `do_move`.
    pub fn canon_hash(&self) -> u128 { self.zh }
    pub fn zobrist_from_scratch(&self) -> u128 {
        let mut h = 0u128;
        for u in self.alive_vertices() {
            h ^= zkey(self.lab[u], u16::MAX);
            for w in bits(self.row(u)).filter(|&w| w > u) { h ^= zkey(self.lab[u], self.lab[w]); }
        }
        h
    }
    fn zobrist_star(&self, u: usize) -> u128 {
        let mut h = zkey(self.lab[u], u16::MAX);
        for w in bits(self.row(u)) { h ^= zkey(self.lab[u], self.lab[w]); }
        h
    }
    pub fn ub(&self) -> usize {
        self.forced_ub.unwrap_or(self.n_alive)
    }

    pub fn compute_clique(&self) -> bool {
        bits(&self.alive).all(|v| self.degree(v) + 1 == self.n_alive)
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

    fn degree_pair(&self) -> Option<(usize, usize)> {
        let (mut bu, mut bd) = (usize::MAX, 0);
        for u in bits(&self.alive) {
            let d = self.degree(u);
            if d + 1 < self.n_alive && (bu == usize::MAX || d > bd) {
                bu = u;
                bd = d;
            }
        }
        if bu == usize::MAX {
            return None;
        }
        let v = self.non_neighbours(bu).max_by_key(|&v| (self.degree(v), std::cmp::Reverse(v)))?;
        Some((bu, v))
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

    pub fn do_move_inner(&mut self, m: &ZMove) {
        let (u, v) = (m.u as usize, m.v as usize);
        let w = self.words;
        if m.contract {
            // merge v into u (non-adjacent): remove the stars of u and v from the hash, re-add u's
            self.zh ^= self.zobrist_star(u) ^ self.zobrist_star(v);
            let nv: Vec<usize> = bits(self.row(v)).collect();
            for x in nv {
                self.adj[x * w + v / 64] &= !(1 << (v % 64));
                self.adj[x * w + u / 64] |= 1 << (u % 64);
                self.adj[u * w + x / 64] |= 1 << (x % 64);
            }
            for k in 0..w {
                self.adj[v * w + k] = 0;
            }
            self.alive[v / 64] &= !(1 << (v % 64));
            self.rep[v] = u as u16;
            self.n_alive -= 1;
            self.lab[u] = self.lab[u].min(self.lab[v]);
            self.zh ^= self.zobrist_star(u);
        } else {
            self.adj[u * w + v / 64] |= 1 << (v % 64);
            self.adj[v * w + u / 64] |= 1 << (u % 64);
            self.zh ^= zkey(self.lab[u], self.lab[v]);
        }
        self.clique = self.compute_clique();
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
