//! Exact DSATUR branch and bound (Brelaz 1979 / the report's "approche complete").
//! Reports every improved colouring through `crate::improve` and returns whether optimality was proved.
use crate::zykov::Graph;
use std::time::Instant;

struct BB<'a> {
    g: &'a Graph,
    deg: Vec<usize>,
    color: Vec<usize>,
    cnt: Vec<u16>,
    sat: Vec<usize>,
    best: usize,
    lb: usize,
    deadline: Instant,
    nodes: u64,
    timeout: bool,
}

const NONE: usize = usize::MAX;

impl<'a> BB<'a> {
    fn neighbours(&self, v: usize) -> impl Iterator<Item = usize> + 'a {
        let w = self.g.words;
        let row = &self.g.adj[v * w..(v + 1) * w];
        row.iter().enumerate().flat_map(|(wi, &x)| {
            let mut x = x;
            std::iter::from_fn(move || if x == 0 { None } else { let b = x.trailing_zeros() as usize; x &= x - 1; Some(wi * 64 + b) })
        })
    }
    fn set(&mut self, v: usize, c: usize) {
        self.color[v] = c;
        let n = self.g.n;
        for w in self.neighbours(v) {
            if self.cnt[w * n + c] == 0 { self.sat[w] += 1; }
            self.cnt[w * n + c] += 1;
        }
    }
    fn unset(&mut self, v: usize, c: usize) {
        self.color[v] = NONE;
        let n = self.g.n;
        for w in self.neighbours(v) {
            self.cnt[w * n + c] -= 1;
            if self.cnt[w * n + c] == 0 { self.sat[w] -= 1; }
        }
    }
    fn rec(&mut self, colored: usize, ncols: usize) {
        if self.timeout || self.best <= self.lb { return; }
        self.nodes += 1;
        if self.nodes & 1023 == 0 && Instant::now() > self.deadline { self.timeout = true; return; }
        let n = self.g.n;
        if colored == n {
            if ncols < self.best { self.best = ncols; crate::improve(ncols); }
            return;
        }
        let mut v = NONE;
        for u in 0..n {
            if self.color[u] == NONE && (v == NONE || (self.sat[u], self.deg[u]) > (self.sat[v], self.deg[v])) { v = u; }
        }
        for c in 0..ncols {
            if ncols >= self.best { return; }
            if self.cnt[v * n + c] == 0 { self.set(v, c); self.rec(colored + 1, ncols); self.unset(v, c); }
        }
        if ncols + 1 < self.best { self.set(v, ncols); self.rec(colored + 1, ncols + 1); self.unset(v, ncols); }
    }
}

/// Returns (best colours found, proved optimal).
pub fn dsatur_bb(g: &Graph, lb: usize, deadline: Instant) -> (usize, bool) {
    let deg = (0..g.n).map(|v| (0..g.words).map(|k| g.adj[v * g.words + k].count_ones() as usize).sum()).collect();
    let mut bb = BB { g, deg, color: vec![NONE; g.n], cnt: vec![0; g.n * g.n], sat: vec![0; g.n],
        best: g.n + 1, lb, deadline, nodes: 0, timeout: false };
    bb.rec(0, 0);
    (bb.best, !bb.timeout)
}
