//! State-of-the-art style local search references, run under the same protocol as the MCTS:
//! * TabuCol (Hertz & de Werra 1987) with the Galinier & Hao (1999) dynamic tenure
//!   tt = rand(0..10) + 0.6 * |conflicting vertices|, k decreased each time a legal k-colouring is found.
//! * HEA (Galinier & Hao 1999): population of 10, GPX crossover, TabuCol on every offspring.
//! Every legal colouring is reported through `crate::improve`; the loop stops with `crate::keep_going`.
use crate::zykov::Graph;
use rand::Rng;
use std::time::{Duration, Instant};

pub struct Lists(pub Vec<Vec<u32>>);
impl Lists {
    pub fn new(g: &Graph) -> Lists {
        Lists((0..g.n).map(|v| (0..g.n).filter(|&w| g.adj[v * g.words + w / 64] >> (w % 64) & 1 == 1).map(|w| w as u32).collect()).collect())
    }
}

/// Tabu search state for a fixed k.
struct Tabu<'a> {
    adj: &'a [Vec<u32>],
    k: usize,
    col: Vec<usize>,
    gamma: Vec<u32>,     // n*k: neighbours of v with colour c
    tabu: Vec<u32>,      // n*k: iteration until which (v,c) is tabu
    conf: Vec<u32>,      // conflicting vertices
    pos: Vec<usize>,     // position in conf or usize::MAX
    f: usize,            // # conflicting edges
    pub done: u64,       // iterations run
}

impl<'a> Tabu<'a> {
    fn new(adj: &'a [Vec<u32>], k: usize, col: Vec<usize>) -> Self {
        let n = adj.len();
        let mut t = Tabu { adj, k, col, gamma: vec![0; n * k], tabu: vec![0; n * k], conf: vec![], pos: vec![usize::MAX; n], f: 0, done: 0 };
        for v in 0..n {
            for &w in &adj[v] { t.gamma[v * k + t.col[w as usize]] += 1; }
        }
        for v in 0..n {
            let g = t.gamma[v * k + t.col[v]] as usize;
            t.f += g;
            if g > 0 { t.add(v); }
        }
        t.f /= 2;
        t
    }
    fn add(&mut self, v: usize) { if self.pos[v] == usize::MAX { self.pos[v] = self.conf.len(); self.conf.push(v as u32); } }
    fn del(&mut self, v: usize) {
        let p = self.pos[v];
        if p != usize::MAX { let last = *self.conf.last().unwrap(); self.conf[p] = last; self.pos[last as usize] = p; self.conf.pop(); self.pos[v] = usize::MAX; }
    }
    fn refresh(&mut self, v: usize) { if self.gamma[v * self.k + self.col[v]] > 0 { self.add(v) } else { self.del(v) } }
    fn mv(&mut self, v: usize, c: usize) {
        let (k, old) = (self.k, self.col[v]);
        self.f = (self.f as i64 + self.gamma[v * k + c] as i64 - self.gamma[v * k + old] as i64) as usize;
        self.col[v] = c;
        for i in 0..self.adj[v].len() {
            let w = self.adj[v][i] as usize;
            self.gamma[w * k + old] -= 1;
            self.gamma[w * k + c] += 1;
            self.refresh(w);
        }
        self.refresh(v);
    }
    /// Runs at most `max_iter` iterations (or until time is up); returns true if legal.
    /// Previous inner loop (benchmark reference).
    fn run_ref<R: Rng>(&mut self, max_iter: u64, deadline: Instant, rng: &mut R) -> bool {
        let k = self.k;
        let mut best_f = self.f;
        for it in 1..=max_iter {
            self.done = it - 1;
            if self.f == 0 { return true; }
            if it & 255 == 0 && Instant::now() > deadline { return false; }
            let (mut bv, mut bc, mut bd, mut ties) = (usize::MAX, 0, i64::MAX, 0u32);
            for &v in &self.conf {
                let v = v as usize;
                let cur = self.gamma[v * k + self.col[v]] as i64;
                for c in 0..k {
                    if c == self.col[v] { continue; }
                    let d = self.gamma[v * k + c] as i64 - cur;
                    let ok = self.tabu[v * k + c] as u64 <= it || (self.f as i64 + d) < best_f as i64;
                    if !ok { continue; }
                    if d < bd { bv = v; bc = c; bd = d; ties = 1; }
                    else if d == bd { ties += 1; if rng.gen_range(0..ties) == 0 { bv = v; bc = c; } }
                }
            }
            if bv == usize::MAX {
                bv = self.conf[rng.gen_range(0..self.conf.len())] as usize;
                bc = (self.col[bv] + 1 + rng.gen_range(0..k - 1)) % k;
            }
            let old = self.col[bv];
            self.mv(bv, bc);
            self.tabu[bv * k + old] = (it + rng.gen_range(0..10) + (0.6 * self.conf.len() as f64) as u64).min(u32::MAX as u64) as u32;
            best_f = best_f.min(self.f);
        }
        self.done = max_iter;
        self.f == 0
    }
    /// TabuCol iterations: move the conflicting vertex to the colour that most reduces the
    /// conflicts, among non-tabu moves (or tabu moves that beat the best f: aspiration); ties at
    /// random. Two passes per iteration: a branch-free pass computes the best allowed move value of
    /// every conflicting vertex (the compiler vectorises it), then only the vertices reaching the
    /// global best are scanned again to draw uniformly among the tied moves.
    fn run<R: Rng>(&mut self, max_iter: u64, deadline: Instant, rng: &mut R) -> bool {
        let k = self.k;
        let mut best_f = self.f as i32;
        let mut x: u64 = rng.gen::<u64>() | 1; // xorshift64 for ties and tenure
        let mut next = move || { x ^= x << 13; x ^= x >> 7; x ^= x << 17; x };
        let mut vmin: Vec<i32> = Vec::with_capacity(self.adj.len());
        for it in 1..=max_iter {
            self.done = it - 1;
            if self.f == 0 { return true; }
            if it & 255 == 0 && Instant::now() > deadline { return false; }
            let it32 = it.min(u32::MAX as u64) as u32;
            let thr = best_f - self.f as i32; // aspiration: a tabu move is allowed if d < thr
            vmin.clear();
            let mut bd = i32::MAX;
            for &v in &self.conf {
                let base = v as usize * k;
                let cv = self.col[v as usize];
                let g = &self.gamma[base..base + k];
                let tb = &self.tabu[base..base + k];
                let cur = g[cv] as i32;
                let mut m = i32::MAX;
                for c in 0..k {
                    let d = g[c] as i32 - cur;
                    let ok = (tb[c] <= it32) | (d < thr);
                    m = m.min(if ok & (c != cv) { d } else { i32::MAX });
                }
                vmin.push(m);
                bd = bd.min(m);
            }
            let (mut bv, mut bc) = (usize::MAX, 0);
            if bd != i32::MAX {
                let mut ties = 0u64;
                for (i, &v) in self.conf.iter().enumerate() {
                    if vmin[i] != bd { continue; }
                    let v = v as usize;
                    let base = v * k;
                    let cv = self.col[v];
                    let cur = self.gamma[base + cv] as i32;
                    for c in 0..k {
                        let d = self.gamma[base + c] as i32 - cur;
                        if d != bd || c == cv { continue; }
                        if self.tabu[base + c] > it32 && d >= thr { continue; }
                        ties += 1;
                        if next() % ties == 0 { bv = v; bc = c; }
                    }
                }
            }
            if bv == usize::MAX { // everything tabu: random move on a conflicting vertex
                bv = self.conf[rng.gen_range(0..self.conf.len())] as usize;
                bc = (self.col[bv] + 1 + rng.gen_range(0..k - 1)) % k;
            }
            let old = self.col[bv];
            self.mv(bv, bc);
            self.tabu[bv * k + old] = (it + next() % 10 + (0.6 * self.conf.len() as f64) as u64).min(u32::MAX as u64) as u32;
            best_f = best_f.min(self.f as i32);
        }
        self.done = max_iter;
        self.f == 0
    }
}

/// Benchmark: TabuCol at fixed k from a DSATUR colouring squeezed to k colours, for `iters`
/// iterations (stops early if legal). Returns ((iterations run, sum of |conflicting vertices|), seconds).
pub fn bench_tabu(s: &crate::zykov::ZykovState, k: usize, iters: u64, reference: bool) -> ((u64, u64), f64) {
    let mut rng = rand::thread_rng();
    let alive = s.alive_vertices();
    let adj: Vec<Vec<u32>> = alive.iter().map(|&v| (0..s.n0).filter(|&w| s.adjacent(v, w)).map(|w| w as u32).collect()).collect();
    let (_, cd) = crate::heuristics::dsatur(s, &mut rng, true);
    let mut col: Vec<usize> = alive.iter().map(|&v| cd[v]).collect();
    drop_colour(&mut col, k, &mut rng);
    let mut t = Tabu::new(&adj, k, col);
    let far = Instant::now() + Duration::from_secs(3600);
    let mut conf_sum = 0u64;
    let t0 = Instant::now();
    let mut done = 0;
    // in chunks, to sample the conflict-list size
    while done < iters {
        let ok = if reference { t.run_ref(1000, far, &mut rng) } else { t.run(1000, far, &mut rng) };
        if ok { break; }
        conf_sum += 1000 * t.conf.len() as u64;
        done += 1000;
    }
    (((done).max(1), conf_sum.max(1)), t0.elapsed().as_secs_f64())
}

/// Independent check of every colouring we report (O(m), once per k).
fn assert_legal(adj: &[Vec<u32>], col: &[usize], k: usize) {
    for v in 0..adj.len() {
        assert!(col[v] < k, "colour out of range");
        for &w in &adj[v] { assert!(col[v] != col[w as usize], "improper colouring reported"); }
    }
}

/// Take a legal (k+1)-colouring and squeeze the colour `k` into random colours < k.
fn drop_colour<R: Rng>(col: &mut [usize], k: usize, rng: &mut R) {
    for c in col.iter_mut() { if *c >= k { *c = rng.gen_range(0..k); } }
}

pub fn tabucol<R: Rng>(adj: &Lists, start: Vec<usize>, k0: usize, start_t: Instant, budget: Duration, rng: &mut R) -> u64 {
    let deadline = start_t + budget;
    let (mut col, mut k, mut iters) = (start, k0, 0u64);
    while k >= 1 && crate::keep_going(start_t, budget) {
        drop_colour(&mut col, k, rng);
        let mut t = Tabu::new(&adj.0, k, col);
        let ok = t.run(u64::MAX, deadline, rng);
        iters += 1;
        if !ok { break; }
        assert_legal(&adj.0, &t.col, k);
        crate::improve(k);
        col = t.col;
        k -= 1;
    }
    iters
}

/// Greedy Partition Crossover (Galinier & Hao 1999).
fn gpx<R: Rng>(a: &[usize], b: &[usize], k: usize, rng: &mut R) -> Vec<usize> {
    let n = a.len();
    let mut child = vec![usize::MAX; n];
    for l in 0..k {
        let p = if l % 2 == 0 { a } else { b };
        let mut size = vec![0usize; k];
        for v in 0..n { if child[v] == usize::MAX { size[p[v]] += 1; } }
        let c = (0..k).max_by_key(|&c| size[c]).unwrap();
        for v in 0..n { if child[v] == usize::MAX && p[v] == c { child[v] = l; } }
    }
    for x in child.iter_mut() { if *x == usize::MAX { *x = rng.gen_range(0..k); } }
    child
}

pub fn hea<R: Rng>(adj: &Lists, start: Vec<usize>, k0: usize, start_t: Instant, budget: Duration, rng: &mut R) -> u64 {
    const P: usize = 10;
    let n = adj.0.len();
    let ls_iters = 10 * n as u64; // local-search length per offspring
    let deadline = start_t + budget;
    let (mut k, mut gens, mut seed) = (k0, 0u64, start);
    'outer: while k >= 1 && crate::keep_going(start_t, budget) {
        // population: perturbed copies of the seed (the best legal colouring so far) + short tabu search
        let mut pop: Vec<(Vec<usize>, usize)> = vec![];
        for i in 0..P {
            let mut c = seed.clone();
            drop_colour(&mut c, k, rng);
            if i > 0 { for x in c.iter_mut() { if rng.gen_bool(0.2) { *x = rng.gen_range(0..k); } } }
            let mut t = Tabu::new(&adj.0, k, c);
            let ok = t.run(ls_iters, deadline, rng);
            if ok { assert_legal(&adj.0, &t.col, k); crate::improve(k); seed = t.col; k -= 1; continue 'outer; }
            pop.push((t.col, t.f));
        }
        while crate::keep_going(start_t, budget) {
            let i = rng.gen_range(0..P);
            let j = (i + 1 + rng.gen_range(0..P - 1)) % P;
            let child = gpx(&pop[i].0, &pop[j].0, k, rng);
            let mut t = Tabu::new(&adj.0, k, child);
            let ok = t.run(ls_iters, deadline, rng);
            gens += 1;
            if ok { assert_legal(&adj.0, &t.col, k); crate::improve(k); seed = t.col; k -= 1; continue 'outer; }
            let worst = if pop[i].1 >= pop[j].1 { i } else { j };
            pop[worst] = (t.col, t.f);
        }
    }
    gens
}

/// Upper bound for a Zykov-reduced graph: DSATUR colouring, then TabuCol with decreasing k and at
/// most `iters` tabu iterations per k. Any legal colouring of the reduced graph lifts to G.
pub fn tabu_bound<R: Rng>(s: &crate::zykov::ZykovState, iters: u64, rng: &mut R) -> usize {
    let alive = s.alive_vertices();
    let mut idx = vec![u32::MAX; s.n0];
    for (i, &v) in alive.iter().enumerate() { idx[v] = i as u32; }
    let adj: Vec<Vec<u32>> = alive.iter().map(|&v| {
        (0..s.n0).filter(|&w| s.adjacent(v, w)).map(|w| idx[w]).collect()
    }).collect();
    let (k0, col0) = crate::heuristics::dsatur(s, rng, true);
    let mut col: Vec<usize> = alive.iter().map(|&v| col0[v]).collect();
    let (mut best, mut k) = (k0, k0.saturating_sub(1));
    let far = Instant::now() + Duration::from_secs(3600);
    while k >= 1 && k + 1 > s.lb {
        drop_colour(&mut col, k, rng);
        let mut t = Tabu::new(&adj, k, col);
        if !t.run(iters, far, rng) { break; }
        assert_legal(&adj, &t.col, k);
        best = k;
        col = t.col;
        k -= 1;
    }
    best
}

// ---------------------------------------------------------------------------------------------
// Tabu-guided Zykov search: an elite pool of colourings (of the ORIGINAL graph) fed by the tabu
// playouts is used (1) to warm-start the next playouts and (2) by the branching rule to pick the
// pair the good solutions agree on, pruning the Zykov move they all contradict.
// ---------------------------------------------------------------------------------------------
use std::cell::RefCell;
thread_local! { pub static ELITE: RefCell<Vec<(usize, Vec<u16>)>> = RefCell::new(vec![]); }
pub const ELITE_SIZE: usize = 10;

pub fn elite_reset() { ELITE.with(|e| e.borrow_mut().clear()); }
fn elite_push(k: usize, col: Vec<u16>) {
    ELITE.with(|e| {
        let mut e = e.borrow_mut();
        if e.iter().any(|(_, c)| *c == col) { return; }
        if e.len() == ELITE_SIZE && k >= e.last().unwrap().0 { return; }
        let pos = e.iter().position(|(kk, _)| *kk > k).unwrap_or(e.len());
        e.insert(pos, (k, col));
        e.truncate(ELITE_SIZE);
    });
}

/// Like `tabu_bound`, but warm-starts from the best elite colouring (projected on the reduced
/// graph: an alive vertex keeps its own colour) and stores the lifted result in the elite pool.
pub fn tabu_bound_elite<R: Rng>(s: &crate::zykov::ZykovState, iters: u64, rng: &mut R) -> usize {
    use crate::profile::{count, timed, SIM_ADJ, SIM_DSATUR, SIM_FAIL, SIM_LIFT, SIM_OK, SIM_WARM};
    let alive = s.alive_vertices();
    let mut idx = vec![u32::MAX; s.n0];
    for (i, &v) in alive.iter().enumerate() { idx[v] = i as u32; }
    let adj: Vec<Vec<u32>> = timed(SIM_ADJ, || alive.iter().map(|&v| (0..s.n0).filter(|&w| s.adjacent(v, w)).map(|w| idx[w]).collect()).collect());
    let far = Instant::now() + Duration::from_secs(3600);
    // start: DSATUR, or the elite projection if it can be repaired at its own k
    let (kd, cd) = timed(SIM_DSATUR, || crate::heuristics::dsatur(s, rng, true));
    let (mut best, mut col): (usize, Vec<usize>) = (kd, alive.iter().map(|&v| cd[v]).collect());
    if let Some((ke, ce)) = ELITE.with(|e| e.borrow().first().cloned()) {
        if ke < kd {
            timed(SIM_WARM, || {
                let mut t = Tabu::new(&adj, ke, alive.iter().map(|&v| (ce[v] as usize).min(ke - 1)).collect());
                let ok = t.run(iters, far, rng);
                count(SIM_WARM, t.done);
                if ok { assert_legal(&adj, &t.col, ke); best = ke; col = t.col; }
            });
        }
    }
    let mut k = best.saturating_sub(1);
    while k >= 1 && k + 1 > s.lb {
        drop_colour(&mut col, k, rng);
        let t0 = Instant::now();
        let mut t = Tabu::new(&adj, k, col.clone());
        let ok = t.run(iters, far, rng);
        let phase = if ok { SIM_OK } else { SIM_FAIL };
        timed(phase, || ()); // count the call
        crate::profile::add_time(phase, t0.elapsed().as_secs_f64());
        count(phase, t.done);
        if !ok { break; }
        assert_legal(&adj, &t.col, k);
        best = k;
        col = t.col;
        k -= 1;
    }
    // lift to the original graph and remember it
    timed(SIM_LIFT, || {
        let mut lifted = vec![0u16; s.n0];
        for v in 0..s.n0 { lifted[v] = col[idx[s.find(v)] as usize] as u16; }
        elite_push(best, lifted);
    });
    best
}

/// Branching rule: among non-adjacent alive pairs pick the one the elite colourings agree on the
/// most (same colour), ties broken by degree. Returns (u, v, agreement in [0,1]).
pub fn consensus_pair(s: &crate::zykov::ZykovState) -> Option<(usize, usize, f64)> {
    ELITE.with(|e| {
        let e = e.borrow();
        if e.is_empty() { return None; }
        let alive = s.alive_vertices();
        let deg: Vec<usize> = (0..s.n0).map(|v| s.degree(v)).collect();
        let mut best: Option<(usize, usize, usize, usize)> = None; // (agree, degsum, u, v)
        for (i, &u) in alive.iter().enumerate() {
            for &v in &alive[i + 1..] {
                if s.adjacent(u, v) { continue; }
                let a = e.iter().filter(|(_, c)| c[u] == c[v]).count();
                let key = (a, deg[u] + deg[v]);
                if best.map_or(true, |b| key > (b.0, b.1)) { best = Some((a, key.1, u, v)); }
            }
        }
        best.map(|(a, _, u, v)| (u, v, a as f64 / e.len() as f64))
    })
}
