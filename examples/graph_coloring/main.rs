//! Does MCTS help for graph colouring? Experiment driver for the article.
//!
//! cargo run --release --example graph_coloring -- --dir data/dimacs --budget 3 --runs 5 --out results.csv
mod exact;
mod heuristics;
mod profile;
mod sota;
mod zykov;

use heuristics::{dsatur, greedy};
use oxymcts::*;
use rand::{thread_rng, Rng};
use rayon::prelude::*;
use std::cell::{Cell, RefCell};
use std::io::Write;
use std::time::{Duration, Instant};
use zykov::*;

thread_local! {
    static BEST: Cell<usize> = Cell::new(usize::MAX);
    static START: Cell<Option<Instant>> = Cell::new(None);
    static TRACE: RefCell<Vec<(f64, usize)>> = RefCell::new(vec![]);
    static TARGET: Cell<usize> = Cell::new(0);
}

/// Record a new upper bound (with its time since the start of the run) if it improves the incumbent.
pub fn improve(ub: usize) {
    BEST.with(|b| {
        if ub < b.get() {
            b.set(ub);
            let t = START.with(|s| s.get().map_or(0.0, |s| s.elapsed().as_secs_f64()));
            TRACE.with(|tr| tr.borrow_mut().push((t, ub)));
        }
    });
}
fn keep_going(start: Instant, budget: Duration) -> bool {
    start.elapsed() < budget && BEST.with(|b| b.get()) > TARGET.with(|t| t.get())
}

/// UCT on rewards in [0,1]. Leaf reward = affine rescaling of the report's `n - ub`:
/// 1 when the bound reaches the root clique bound, 0 when it is worse than DSATUR(root)+1.
pub struct ZykovEvaluator;
impl Evaluator<ZykovState, f64, ()> for ZykovEvaluator {
    type Args = f64;
    type EvalResult = f64;
    fn eval_child(child: &LazyMctsNode<ZykovState, f64, ()>, _t: &(), parent_visits: Nat, &c: &f64) -> Num {
        uct_value(parent_visits, child.sum_rewards, child.n_visits, c)
    }
    fn evaluate_leaf(s: ZykovState, _t: &()) -> f64 {
        let ub = s.ub();
        improve(ub);
        let r = reward(ub, s.lb, s.ub0, s.n0);
        sims_record(ub);
        r
    }
}

/// Shape of the leaf reward as a function of the gap g = ub - lb (lb = clique bound at the root,
/// the only lower bound on chi the solver knows), normalised by G = ub0 + 1 - lb, x = g / G:
/// * Linear:      1 - x        (the report's n - ub, rescaled to [0, 1])
/// * QuadPenalty: 1 - x^2      (gap penalised quadratically: big gaps cost much more)
/// * QuadReward:  (1 - x)^2    (closeness rewarded quadratically: one colour less near the
///                              best counts more than one colour less far from it)
/// * NPow(k):     ((n - ub) / (n - lb))^(n / k)   the report's n - ub, normalised and raised to
///                a power that grows with the number of vertices n; since
///                (1 - g/(n - lb))^(n/k) ~ exp(-g / k), each colour above lb divides the
///                reward by about e^(1/k), whatever the size of the graph.
/// * Exp(T):      exp(-(ub - lb) / T)       each colour above lb multiplies the reward by e^(-1/T)
/// * ExpBest(T):  exp(-(ub - best) / T)     same, measured from the best bound found so far
///                                          (sharp where the search is, but moves during the run)
/// * ExpSd:       exp(-(ub - lb) / T), T = standard deviation of the last 100 playout bounds
/// * Rank:        fraction of the previous playouts of this run that this one beats (ties = 1/2):
///                no reference, no scale, no parameter
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RewardShape { Linear, QuadPenalty, QuadReward, NPow(u8), Exp(f64), ExpBest(f64), ExpSd, Rank }
static REWARD: std::sync::RwLock<RewardShape> = std::sync::RwLock::new(RewardShape::Linear);
fn reward_shape() -> RewardShape { *REWARD.read().unwrap() }
fn set_reward(r: RewardShape) { *REWARD.write().unwrap() = r; }
// playout bounds seen in the current run (for ExpSd and Rank)
thread_local! {
    static SIMS: RefCell<(std::collections::VecDeque<usize>, Vec<u64>, u64)> = RefCell::new(Default::default());
}
fn sims_reset() { SIMS.with(|s| *s.borrow_mut() = Default::default()); }
fn sims_record(ub: usize) {
    SIMS.with(|s| {
        let (last, hist, total) = &mut *s.borrow_mut();
        last.push_back(ub);
        if last.len() > 100 { last.pop_front(); }
        if hist.len() <= ub { hist.resize(ub + 1, 0); }
        hist[ub] += 1;
        *total += 1;
    });
}
pub fn reward(ub: usize, lb: usize, ub0: usize, n: usize) -> f64 {
    let big_g = (ub0 + 1).saturating_sub(lb).max(1) as f64;
    let x = (ub.saturating_sub(lb) as f64 / big_g).min(1.0);
    match reward_shape() {
        RewardShape::Linear => 1.0 - x,
        RewardShape::QuadPenalty => 1.0 - x * x,
        RewardShape::QuadReward => (1.0 - x) * (1.0 - x),
        RewardShape::NPow(k) => {
            let base = (n.saturating_sub(ub) as f64 / n.saturating_sub(lb).max(1) as f64).clamp(0.0, 1.0);
            base.powf(n as f64 / k as f64)
        }
        RewardShape::Exp(t) => (-(ub.saturating_sub(lb) as f64) / t).exp(),
        RewardShape::ExpBest(t) => {
            let best = BEST.with(|b| b.get()).min(ub);
            (-((ub - best) as f64) / t).exp()
        }
        RewardShape::ExpSd => {
            let t = SIMS.with(|s| {
                let last = &s.borrow().0;
                if last.len() < 10 { return 1.0; }
                let m = last.iter().sum::<usize>() as f64 / last.len() as f64;
                let var = last.iter().map(|&u| (u as f64 - m).powi(2)).sum::<f64>() / last.len() as f64;
                var.sqrt().max(0.5)
            });
            (-(ub.saturating_sub(lb) as f64) / t).exp()
        }
        RewardShape::Rank => SIMS.with(|s| {
            let (_, hist, total) = &*s.borrow();
            if *total == 0 { return 0.5; }
            let worse: u64 = hist.iter().skip(ub + 1).sum();
            let ties = hist.get(ub).copied().unwrap_or(0);
            (worse as f64 + 0.5 * ties as f64) / *total as f64
        }),
    }
}

/// Report 3.2.1: Seq in place of the random playout.
pub struct GreedyPlayout;
impl Playout<ZykovState> for GreedyPlayout {
    type Args = ();
    fn playout(mut s: ZykovState, _: ()) -> ZykovState {
        if !s.is_final() {
            s.forced_ub = Some(greedy(&s, &mut thread_rng()).0);
        }
        s
    }
}
/// Report 3.2.2: deterministic DSATUR playout.
pub struct DsaturPlayout;
impl Playout<ZykovState> for DsaturPlayout {
    type Args = ();
    fn playout(mut s: ZykovState, _: ()) -> ZykovState {
        if !s.is_final() {
            s.forced_ub = Some(dsatur(&s, &mut thread_rng(), false).0);
        }
        s
    }
}

thread_local! { static TABU_ITERS: Cell<u64> = Cell::new(2000); }
/// Hybrid: DSATUR + short TabuCol on the Zykov-reduced graph as the playout.
pub struct TabuPlayout;
impl Playout<ZykovState> for TabuPlayout {
    type Args = ();
    fn playout(mut s: ZykovState, _: ()) -> ZykovState {
        if !s.is_final() {
            let it = TABU_ITERS.with(|t| t.get());
            s.forced_ub = Some(sota::tabu_bound(&s, it, &mut thread_rng()));
        }
        s
    }
}

/// Tabu playout warm-started from, and feeding, the elite pool.
pub struct EliteTabuPlayout;
impl Playout<ZykovState> for EliteTabuPlayout {
    type Args = ();
    fn playout(mut s: ZykovState, _: ()) -> ZykovState {
        if !s.is_final() {
            let it = TABU_ITERS.with(|t| t.get());
            s.forced_ub = Some(sota::tabu_bound_elite(&s, it, &mut thread_rng()));
        }
        s
    }
}

// Transposition cache: reduced graph (canon_hash) -> bound found by the playout on it.
// Different move orders reach the same graph; the expensive playout then runs once per graph.
thread_local! {
    static CACHE: RefCell<std::collections::HashMap<u128, usize>> = RefCell::new(Default::default());
    static CACHE_STATS: Cell<(u64, u64)> = Cell::new((0, 0)); // (hits, misses)
}
const CACHE_CAP: usize = 4_000_000; // ~100 MB of entries at most
fn cache_reset() {
    CACHE.with(|c| c.borrow_mut().clear());
    CACHE_STATS.with(|s| s.set((0, 0)));
}
/// Wraps a playout: if this reduced graph was already simulated, reuse its bound instead of
/// running the playout again. The cached bound is a valid colouring bound (it was found on
/// exactly this graph), and the reward of a given graph becomes a fixed value.
pub struct Cached<P>(std::marker::PhantomData<P>);
impl<P: Playout<ZykovState, Args = ()>> Playout<ZykovState> for Cached<P> {
    type Args = ();
    fn playout(mut s: ZykovState, _: ()) -> ZykovState {
        if s.is_final() { return s; }
        let h = s.canon_hash();
        if let Some(ub) = CACHE.with(|c| c.borrow().get(&h).copied()) {
            CACHE_STATS.with(|st| { let (a, b) = st.get(); st.set((a + 1, b)) });
            s.forced_ub = Some(ub);
            return s;
        }
        CACHE_STATS.with(|st| { let (a, b) = st.get(); st.set((a, b + 1)) });
        let s = P::playout(s, ());
        CACHE.with(|c| { let mut c = c.borrow_mut(); if c.len() < CACHE_CAP { c.insert(h, s.ub()); } });
        s
    }
}

/// Times the playout (only when --profile is on).
pub struct Timed<P>(std::marker::PhantomData<P>);
impl<P: Playout<ZykovState, Args = ()>> Playout<ZykovState> for Timed<P> {
    type Args = ();
    fn playout(s: ZykovState, _: ()) -> ZykovState { profile::timed(profile::PLAYOUT, || P::playout(s, ())) }
}

type TP = DefaultLazyTreePolicy<ZykovState, ZykovEvaluator, (), f64>;
/// Progressive widening (K = 1, alpha = 0.5) over best-first ranked moves.
type PW = ProgressiveWideningTreePolicy<ZykovState, ZykovEvaluator, (), f64, DefaultWidening>;
type Mcts<'a, T, PP> = LazyMcts<'a, ZykovState, T, PP, DefaultBackProp, ZykovEvaluator, (), f64>;

fn run_mcts<PP: Playout<ZykovState, Args = ()>>(root: &ZykovState, c: f64, budget: Duration) -> (usize, u64) {
    if root.branching == Branching::TopK { run_mcts_with::<PW, PP>(root, c, budget) } else { run_mcts_with::<TP, PP>(root, c, budget) }
}

fn run_mcts_with<T: LazyTreePolicy<ZykovState, ZykovEvaluator, (), f64>, PP: Playout<ZykovState, Args = ()>>(
    root: &ZykovState, c: f64, budget: Duration) -> (usize, u64) {
    let mut mcts = Mcts::<T, Timed<PP>>::new(root);
    let (start, mut it) = (START.with(|s| s.get().unwrap()), 0u64);
    // Each node stores its unexpanded moves; with full branching that is ~n^2 moves per node, so the
    // tree is capped at MEM_CAP bytes (one node per iteration at most). Binary trees never hit it.
    const MEM_CAP: u64 = 1_500_000_000;
    let per_node = (root.legals_moves().len() * std::mem::size_of::<ZMove>() + 256) as u64;
    let max_iters = MEM_CAP / per_node;
    while keep_going(start, budget) && it < max_iters {
        mcts.execute(&c, ());
        it += 1;
    }
    (BEST.with(|b| b.get()), it)
}

#[derive(Clone, Copy, Debug)]
pub enum Method {
    Dsatur,
    RandDsatur,
    RandGreedy,
    WalkDsatur,
    Exact,
    WalkTabu,
    TabuCol,
    Hea,
    Mcts(Branching, PlayoutKind, f64),
}
#[derive(Clone, Copy, Debug)]
pub enum PlayoutKind { Random, Greedy, Dsatur, Tabu, EliteTabu, DsaturCached, EliteTabuCached }

impl Method {
    fn name(&self) -> String {
        match self {
            Method::Dsatur => "dsatur".into(),
            Method::RandDsatur => "restart_dsatur".into(),
            Method::RandGreedy => "restart_seq".into(),
            Method::WalkDsatur => "zykov_walk_dsatur".into(),
            Method::Exact => "exact_dsatur_bb".into(),
            Method::TabuCol => "tabucol".into(),
            Method::WalkTabu => "zykov_walk_tabu".into(),
            Method::Hea => "hea".into(),
            Method::Mcts(b, p, c) => format!("mcts_{:?}_{:?}_c{}", b, p, c).to_lowercase() + match reward_shape() {
                RewardShape::Linear => String::new(),
                RewardShape::QuadPenalty => "_rquadpen".into(),
                RewardShape::QuadReward => "_rquadrew".into(),
                RewardShape::NPow(1) => "_rnpow".into(),
                RewardShape::NPow(k) => format!("_rnpow{}", k),
                RewardShape::Exp(t) => format!("_rexp{}", t),
                RewardShape::ExpBest(t) => format!("_rexpbest{}", t),
                RewardShape::ExpSd => "_rexpsd".into(),
                RewardShape::Rank => "_rrank".into(),
            }.as_ref(),
        }
    }
}

fn run(m: Method, g: &Graph, budget: Duration) -> (usize, u64) {
    BEST.with(|b| b.set(usize::MAX));
    TRACE.with(|t| t.borrow_mut().clear());
    sota::elite_reset();
    cache_reset();
    sims_reset();
    START.with(|s| s.set(Some(Instant::now())));
    let start = START.with(|s| s.get().unwrap());
    let mut rng = thread_rng();
    let root_of = |b| ZykovState::new(g, b);
    match m {
        Method::Dsatur => { improve(dsatur(&root_of(Branching::Degree), &mut rng, false).0); (BEST.with(|b| b.get()), 1) }
        Method::WalkTabu => {
            let root = root_of(Branching::Degree);
            improve(root.ub0);
            let depth_max = root.n0.saturating_sub(root.lb).max(1);
            let it = TABU_ITERS.with(|t| t.get());
            let mut n = 0;
            while keep_going(start, budget) {
                let mut s = root.clone();
                random_walk(&mut s, rng.gen_range(0..=depth_max), &mut rng);
                improve(if s.is_final() { s.n_alive } else { sota::tabu_bound(&s, it, &mut rng) });
                n += 1;
            }
            (BEST.with(|b| b.get()), n)
        }
        Method::TabuCol | Method::Hea => {
            let root = root_of(Branching::Degree);
            improve(root.ub0); // same DSATUR seed
            let col = dsatur(&root, &mut rng, false).1;
            let lists = sota::Lists::new(g);
            let k = root.ub0.saturating_sub(1);
            let it = if matches!(m, Method::TabuCol) { sota::tabucol(&lists, col, k, start, budget, &mut rng) }
                     else { sota::hea(&lists, col, k, start, budget, &mut rng) };
            (BEST.with(|b| b.get()), it)
        }
        Method::Exact => {
            let lb = root_of(Branching::Degree).lb;
            let (ub, proved) = exact::dsatur_bb(g, lb, start + budget);
            (ub, proved as u64) // iters column = 1 if optimality proved
        }
        Method::RandDsatur | Method::RandGreedy | Method::WalkDsatur => {
            let root = root_of(Branching::Degree);
            improve(root.ub0); // every method is seeded with the DSATUR bound
            let mut it = 0;
            let depth_max = root.n0.saturating_sub(root.lb).max(1);
            while keep_going(start, budget) {
                let ub = match m {
                    Method::RandDsatur => dsatur(&root, &mut rng, true).0,
                    Method::RandGreedy => greedy(&root, &mut rng).0,
                    _ => {
                        let mut s = root.clone();
                        random_walk(&mut s, rng.gen_range(0..=depth_max), &mut rng);
                        if s.is_final() { s.n_alive } else { dsatur(&s, &mut rng, true).0 }
                    }
                };
                improve(ub);
                it += 1;
            }
            (BEST.with(|b| b.get()), it)
        }
        Method::Mcts(b, p, c) => {
            let root = root_of(b);
            improve(root.ub0); // same DSATUR seed as the baselines
            match p {
                PlayoutKind::Random => run_mcts::<DefaultPlayout>(&root, c, budget),
                PlayoutKind::Greedy => run_mcts::<GreedyPlayout>(&root, c, budget),
                PlayoutKind::Dsatur => run_mcts::<DsaturPlayout>(&root, c, budget),
                PlayoutKind::Tabu => run_mcts::<TabuPlayout>(&root, c, budget),
                PlayoutKind::EliteTabu => run_mcts::<EliteTabuPlayout>(&root, c, budget),
                PlayoutKind::DsaturCached => run_mcts::<Cached<DsaturPlayout>>(&root, c, budget),
                PlayoutKind::EliteTabuCached => run_mcts::<Cached<EliteTabuPlayout>>(&root, c, budget),
            }
        }
    }
}

fn arg(args: &[String], key: &str, default: &str) -> String {
    args.iter().position(|a| a == key).map(|i| args[i + 1].clone()).unwrap_or(default.into())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let dir = arg(&args, "--dir", "data/dimacs");
    let budget = Duration::from_secs_f64(arg(&args, "--budget", "3").parse().unwrap());
    let runs: usize = arg(&args, "--runs", "5").parse().unwrap();
    let max_n: usize = arg(&args, "--max-n", "500").parse().unwrap();
    let threads: usize = arg(&args, "--threads", "3").parse().unwrap();
    let only = arg(&args, "--only", "");
    let out = arg(&args, "--out", "results.csv");
    let cs: Vec<f64> = arg(&args, "--c", "0.1,0.5,1.41").split(',').map(|x| x.parse().unwrap()).collect();
    let method_filter = arg(&args, "--methods", "");
    let targets: std::collections::HashMap<String, usize> = match arg(&args, "--targets", "").as_str() {
        "" => Default::default(),
        f => std::fs::read_to_string(f).unwrap().lines()
            .filter_map(|l| { let mut c = l.split(','); Some((c.next()?.to_string(), c.next()?.trim().parse().ok()?)) }).collect(),
    };
    let trace_out = arg(&args, "--trace", "");
    let tabu_iters: u64 = arg(&args, "--tabu-iters", "2000").parse().unwrap();
    // leaf reward shape (MCTS method names get a suffix when it is not linear)
    let r = arg(&args, "--reward", "linear");
    set_reward(match r.as_str() {
        "linear" => RewardShape::Linear, "quadpen" => RewardShape::QuadPenalty, "quadrew" => RewardShape::QuadReward,
        "expsd" => RewardShape::ExpSd, "rank" => RewardShape::Rank,
        r if r.starts_with("npow") => RewardShape::NPow(r[4..].parse().unwrap_or(1)), // npow = n, npow4 = n/4
        r if r.starts_with("expbest") => RewardShape::ExpBest(r[7..].parse().unwrap()),
        r if r.starts_with("exp") => RewardShape::Exp(r[3..].parse().unwrap()),
        r => panic!("unknown --reward {}", r),
    });
    // big stacks: the exact branch and bound recurses once per vertex
    rayon::ThreadPoolBuilder::new().num_threads(threads).stack_size(256 << 20).build_global().unwrap();

    let mut methods = vec![Method::Dsatur, Method::RandDsatur, Method::RandGreedy, Method::WalkDsatur];
    for &c in &cs {
        methods.push(Method::Mcts(Branching::Degree, PlayoutKind::Dsatur, c));
    }
    let c0 = cs[cs.len() / 2];
    methods.push(Method::Mcts(Branching::Degree, PlayoutKind::Greedy, c0));
    methods.push(Method::Mcts(Branching::Degree, PlayoutKind::Random, c0));
    methods.push(Method::Mcts(Branching::Dutton, PlayoutKind::Dsatur, c0));
    methods.push(Method::Mcts(Branching::Full, PlayoutKind::Dsatur, c0));
    methods.push(Method::Exact);
    methods.push(Method::TabuCol);
    methods.push(Method::WalkTabu);
    methods.push(Method::Mcts(Branching::Degree, PlayoutKind::Tabu, c0));
    methods.push(Method::Mcts(Branching::Full, PlayoutKind::Tabu, c0));
    // tabu-guided selection: consensus branching + pruning, elite warm-started tabu playouts
    methods.push(Method::Mcts(Branching::Consensus, PlayoutKind::EliteTabu, c0));
    // ablations: warm start only (degree branching) / consensus only (cold tabu playouts)
    methods.push(Method::Mcts(Branching::Degree, PlayoutKind::EliteTabu, c0));
    methods.push(Method::Mcts(Branching::Consensus, PlayoutKind::Tabu, c0));
    // heuristic top-K candidate list + progressive widening
    methods.push(Method::Mcts(Branching::TopK, PlayoutKind::Dsatur, c0));
    methods.push(Method::Mcts(Branching::TopK, PlayoutKind::EliteTabu, c0));
    // same, with the transposition cache on the playout
    methods.push(Method::Mcts(Branching::Degree, PlayoutKind::DsaturCached, c0));
    methods.push(Method::Mcts(Branching::TopK, PlayoutKind::DsaturCached, c0));
    methods.push(Method::Mcts(Branching::TopK, PlayoutKind::EliteTabuCached, c0));
    methods.push(Method::Hea);
    if !method_filter.is_empty() {
        methods.retain(|m| method_filter.split(',').any(|f| f == m.name()));
    }

    let mut files: Vec<_> = std::fs::read_dir(&dir).unwrap().filter_map(|e| e.ok()).map(|e| e.path())
        .filter(|p| p.extension().map_or(false, |e| e == "col")).collect();
    files.sort();
    let mut insts = vec![];
    for p in files {
        let name = p.file_stem().unwrap().to_string_lossy().to_string();
        if !only.is_empty() && !only.split(',').any(|o| o == name) { continue; }
        let g = Graph::parse_dimacs(p.to_str().unwrap());
        if g.n <= max_n { insts.push((name, g)); }
    }
    if args.iter().any(|a| a == "--profile") {
        TABU_ITERS.with(|t| t.set(tabu_iters));
        println!("TabuCol iteration cost: fixed k = (best known chi, or DSATUR - 1) on the original graph, 100000 iterations, median of 3\n");
        println!("| instance | n | k | ns per iteration (previous loop) | ns per iteration (current) | mean conflicting vertices | ns per (vertex, colour) checked |");
        println!("|---|---|---|---|---|---|---|");
        for (name, g) in &insts { profile::tabu_iter(name, g, targets.get(name).copied()); }
        println!();
        println!("Moves: ns per move, mean over a whole sequence of degree-rule moves replayed from the root (sequence length in brackets).");
        println!("Others: states sampled along random Zykov walks; tabu = tabu_bound with 20000 iterations.\n");
        println!("| instance | n | clone root (ns) | contraction (ns) | addition (ns) | degree move choice (ns) | top-16 full scan (us) | top-16 fast (us) | DSATUR (us) | tabu (us) |");
        println!("|---|---|---|---|---|---|---|---|---|---|");
        for (name, g) in &insts { profile::micro(name, g); }
        println!("\nMCTS iteration breakdown ({budget:?} per method; % of wall time, mean per call)\n");
        println!("| instance | method | iterations | ub | iter/s | do_move (replay) | legals_moves | playout | other |");
        println!("|---|---|---|---|---|---|---|---|---|");
        for (name, g) in &insts {
            for &m in &methods { profile::breakdown(name, g, m, budget.as_secs_f64()); }
        }
        let rows = profile::take_sim_rows();
        if !rows.is_empty() {
            println!("\nTabu simulation breakdown (% of simulation time; tabu iterations per simulation)\n");
            println!("| instance | method | us per simulation | adjacency lists | DSATUR | elite repair | successful levels | failing level | lift + elite | ns per tabu iteration |");
            println!("|---|---|---|---|---|---|---|---|---|---|");
            for r in rows { println!("{r}"); }
        }
        return;
    }
    eprintln!("{} instances, {} methods, {} runs, {:?} budget", insts.len(), methods.len(), runs, budget);

    let mut tasks = vec![];
    for (i, _) in insts.iter().enumerate() {
        for &m in &methods {
            let r = if matches!(m, Method::Dsatur | Method::Exact) { 1 } else { runs };
            for run in 0..r { tasks.push((i, m, run)); }
        }
    }
    // Resumable: results are appended as they complete; finished (instance, method, run) are skipped.
    let keys = |path: &str| -> std::collections::HashSet<String> {
        std::fs::read_to_string(path).unwrap_or_default().lines().skip(1)
            .filter_map(|l| { let c: Vec<&str> = l.split(',').collect(); (c.len() >= 7).then(|| format!("{},{},{}", c[0], c[3], c[4])) }).collect()
    };
    let done = keys(&out);
    // Reference results stored once (scripts/store_reference.py) are never recomputed.
    let reference = match arg(&args, "--reference", "").as_str() { "" => Default::default(), d => keys(&format!("{d}/final.csv")) };
    if !reference.is_empty() { eprintln!("{} runs taken from the reference store", reference.len()); }
    let file = std::sync::Mutex::new(std::fs::OpenOptions::new().create(true).append(true).open(&out).unwrap());
    if done.is_empty() { writeln!(file.lock().unwrap(), "instance,n,m,method,run,ub,iters").unwrap(); }
    let tfile = (!trace_out.is_empty()).then(|| {
        let fresh = !std::path::Path::new(&trace_out).exists();
        let mut f = std::fs::OpenOptions::new().create(true).append(true).open(&trace_out).unwrap();
        if fresh { writeln!(f, "instance,method,run,kind,t,ub").unwrap(); }
        std::sync::Mutex::new(f)
    });
    tasks.par_iter().for_each(|&(i, m, r)| {
        let (name, g) = &insts[i];
        let key = format!("{},{},{}", name, m.name(), r);
        if done.contains(&key) || reference.contains(&key) { return; }
        TARGET.with(|t| t.set(*targets.get(name).unwrap_or(&0)));
        TABU_ITERS.with(|t| t.set(tabu_iters));
        let (ub, it) = run(m, g, budget);
        let total = START.with(|s| s.get().unwrap().elapsed().as_secs_f64());
        if let Some(tf) = &tfile {
            let mut f = tf.lock().unwrap();
            let mut buf = String::new();
            TRACE.with(|tr| for (t, u) in tr.borrow().iter() { buf += &format!("{name},{},{r},imp,{t:.6},{u}\n", m.name()); });
            buf += &format!("{name},{},{r},end,{total:.6},{ub}\n", m.name());
            f.write_all(buf.as_bytes()).unwrap();
        }
        let (h, mi) = CACHE_STATS.with(|s| s.get());
        let cache = if h + mi > 0 { format!(" cache_hits={h}/{} ({:.1}%)", h + mi, 100.0 * h as f64 / (h + mi) as f64) } else { String::new() };
        eprintln!("{name} {} run{r}: ub={ub} iters={it}{cache}", m.name());
        writeln!(file.lock().unwrap(), "{name},{},{},{},{},{ub},{it}", g.n, g.m, m.name(), r).unwrap();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn proper_on_original(g: &Graph, s: &ZykovState, col: &[usize]) -> bool {
        let find = |mut v: usize| { while s.rep[v] as usize != v { v = s.rep[v] as usize } v };
        for u in 0..g.n {
            for v in 0..g.n {
                if g.adj[u * g.words + v / 64] >> (v % 64) & 1 == 1 && col[find(u)] == col[find(v)] {
                    return false;
                }
            }
        }
        true
    }

    /// A colouring of any Zykov-reduced graph, lifted through the merges, must be proper on G.
    #[test]
    fn reduced_colourings_are_proper_and_bounds_valid() {
        for (file, chi) in [("queen5_5", 5), ("myciel4", 5), ("queen6_6", 7), ("le450_5a", 5)] {
            let p = format!("data/dimacs/{file}.col");
            if !std::path::Path::new(&p).exists() { continue; }
            let g = Graph::parse_dimacs(&p);
            let mut rng = thread_rng();
            for b in [Branching::Degree, Branching::Dutton] {
                for _ in 0..30 {
                    let mut s = ZykovState::new(&g, b);
                    random_walk(&mut s, rng.gen_range(0..40), &mut rng);
                    let (ub, col) = if s.clique { (s.n_alive, (0..g.n).collect()) } else { dsatur(&s, &mut rng, true) };
                    assert!(ub >= chi, "{}: ub {} < chi {}", file, ub, chi);
                    assert!(proper_on_original(&g, &s, &col), "{}: improper lifted colouring", file);
                }
            }
        }
    }

    #[test]
    fn sota_bounds_valid() {
        let p = "data/dimacs/queen6_6.col";
        if !std::path::Path::new(p).exists() { return; }
        let g = Graph::parse_dimacs(p);
        for m in [Method::TabuCol, Method::Hea] {
            TARGET.with(|t| t.set(7));
            let (ub, _) = run(m, &g, Duration::from_millis(2000));
            assert!(ub >= 7, "{:?} gave {}", m, ub);
        }
    }

    /// The hash does not depend on the order of commuting moves, and differs for different graphs.
    #[test]
    fn canon_hash_is_order_independent() {
        let p = "data/dimacs/queen6_6.col";
        if !std::path::Path::new(p).exists() { return; }
        let g = Graph::parse_dimacs(p);
        let root = ZykovState::new(&g, Branching::Full);
        let mv = root.legals_moves();
        let (a, b) = (mv.iter().find(|m| m.contract).unwrap().clone(), mv.iter().rev().find(|m| m.contract && !(m.u == mv[0].u || m.v == mv[0].u || m.u == mv[0].v || m.v == mv[0].v)).unwrap().clone());
        let (mut s1, mut s2) = (root.clone(), root.clone());
        s1.do_move(&a); s1.do_move(&b);
        s2.do_move(&b); s2.do_move(&a);
        assert_eq!(s1.canon_hash(), s2.canon_hash());
        assert_ne!(s1.canon_hash(), root.canon_hash());
        // incremental hash, degrees, edge count and clique flag = recomputed from scratch, along
        // random walks (Full: u < v; Degree: the survivor swap u > v is exercised too)
        let mut rng = thread_rng();
        for i in 0..40 {
            let mut s = root.clone();
            s.branching = if i % 2 == 0 { Branching::Full } else { Branching::Degree };
            for _ in 0..30 {
                let mv = s.legals_moves();
                if mv.is_empty() { break; }
                s.do_move(&mv[rng.gen_range(0..mv.len())]);
                s.check_invariants();
                assert_eq!(s.degree_pair_pub(), s.degree_pair_ref());
            }
        }
        let mut s3 = root.clone(); s3.do_move(&a);
        assert_ne!(s1.canon_hash(), s3.canon_hash());
    }

    #[test]
    fn cached_mcts_runs() {
        let p = "data/dimacs/myciel4.col";
        if !std::path::Path::new(p).exists() { return; }
        let g = Graph::parse_dimacs(p);
        let (ub, it) = run(Method::Mcts(Branching::TopK, PlayoutKind::DsaturCached, 0.5), &g, Duration::from_millis(300));
        assert!(ub >= 5 && it > 0);
    }

    #[test]
    fn reward_shapes() {
        // lb = 10, ub0 = 19 -> G = 10
        assert!((reward(10, 10, 19, 100) - 1.0).abs() < 1e-12);
        assert!((reward(20, 10, 19, 100) - 0.0).abs() < 1e-12);
        assert!((reward(15, 10, 19, 100) - 0.5).abs() < 1e-12);
        set_reward(RewardShape::QuadPenalty);
        assert!((reward(15, 10, 19, 100) - 0.75).abs() < 1e-12);
        set_reward(RewardShape::QuadReward);
        assert!((reward(15, 10, 19, 100) - 0.25).abs() < 1e-12);
        // npow: one colour above lb on a big graph costs a factor ~e
        set_reward(RewardShape::NPow(1));
        assert!((reward(10, 10, 19, 1000) - 1.0).abs() < 1e-12);
        assert!((reward(11, 10, 19, 1000) - (-1.0f64).exp()).abs() < 0.01);
        set_reward(RewardShape::NPow(4));
        assert!((reward(11, 10, 19, 1000) - (-0.25f64).exp()).abs() < 0.01);
        set_reward(RewardShape::Exp(2.0));
        assert!((reward(12, 10, 19, 100) - (-1.0f64).exp()).abs() < 1e-12);
        // rank: beats the 2 playouts at 13, ties the one at 12, loses to the one at 11
        set_reward(RewardShape::Rank);
        sims_reset();
        assert!((reward(12, 10, 19, 100) - 0.5).abs() < 1e-12);
        for u in [13, 13, 12, 11] { sims_record(u); }
        assert!((reward(12, 10, 19, 100) - 2.5 / 4.0).abs() < 1e-12);
        sims_reset();
        set_reward(RewardShape::Linear);
    }

    /// The fast top-k ranking selects pairs with the same scores as the full O(n^2) scan.
    #[test]
    fn topk_fast_matches_reference() {
        for file in ["queen8_8", "DSJC125.5", "le450_15c"] {
            let p = format!("data/dimacs/{file}.col");
            if !std::path::Path::new(&p).exists() { continue; }
            let g = Graph::parse_dimacs(&p);
            let mut rng = thread_rng();
            sota::elite_reset();
            let root = ZykovState::new(&g, Branching::TopK);
            let depth_max = root.n0.saturating_sub(root.lb).max(1);
            for i in 0..12 {
                let mut s = root.clone();
                random_walk(&mut s, rng.gen_range(0..=depth_max / 2), &mut rng);
                if s.is_final() { continue; }
                if i % 3 == 0 { sota::tabu_bound_elite(&s, 2000, &mut rng); } // grow the elite pool
                let score = |m: &ZMove| {
                    let (u, v) = (m.u as usize, m.v as usize);
                    let agree = sota::ELITE.with(|e| e.borrow().iter().filter(|(_, c)| c[u] == c[v]).count());
                    let common: u32 = s.row(u).iter().zip(s.row(v)).map(|(a, b)| (a & b).count_ones()).sum();
                    (agree, common, s.degree(u) + s.degree(v), m.contract)
                };
                let mut a: Vec<_> = s.topk_moves(16).iter().map(score).collect();
                let mut b: Vec<_> = s.topk_moves_ref(16).iter().map(score).collect();
                a.sort(); b.sort();
                assert_eq!(a, b, "{file}: fast and reference top-k differ");
            }
        }
        sota::elite_reset();
    }

    #[test]
    fn mcts_never_beats_chi() {
        let p = "data/dimacs/myciel4.col";
        if !std::path::Path::new(p).exists() { return; }
        let g = Graph::parse_dimacs(p);
        let (ub, it) = run(Method::Mcts(Branching::Degree, PlayoutKind::Dsatur, 0.5), &g, Duration::from_millis(300));
        assert!(ub >= 5 && it > 0);
    }
}
