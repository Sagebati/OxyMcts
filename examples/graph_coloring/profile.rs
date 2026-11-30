//! Where does the time go? (--profile)
//! 1. micro-benchmarks of the Zykov operations on each instance;
//! 2. breakdown of an MCTS iteration: tree replay (do_move), move generation (legals_moves),
//!    playout, and the rest (tree bookkeeping, root clone, UCT selection, backprop).
use crate::zykov::*;
use oxymcts::GameTrait;
use rand::{thread_rng, Rng};
use std::cell::RefCell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

pub const DO_MOVE: usize = 0;
pub const LEGAL: usize = 1;
pub const PLAYOUT: usize = 2;
pub const ITER: usize = 3;
pub static ON: AtomicBool = AtomicBool::new(false);
thread_local! { static ACC: RefCell<[(u64, f64); 4]> = RefCell::new([(0, 0.0); 4]); }

#[inline]
pub fn timed<T>(k: usize, f: impl FnOnce() -> T) -> T {
    if !ON.load(Ordering::Relaxed) { return f(); }
    let t = Instant::now();
    let r = f();
    let dt = t.elapsed().as_secs_f64();
    ACC.with(|a| { let mut a = a.borrow_mut(); a[k].0 += 1; a[k].1 += dt; });
    r
}
fn reset() { ACC.with(|a| *a.borrow_mut() = [(0, 0.0); 4]); }
fn snapshot() -> [(u64, f64); 4] { ACC.with(|a| *a.borrow()) }

/// Average time of `f` in microseconds over `reps` calls.
fn us<T>(reps: usize, mut f: impl FnMut() -> T) -> f64 {
    let t = Instant::now();
    for _ in 0..reps { std::hint::black_box(f()); }
    t.elapsed().as_secs_f64() * 1e6 / reps as f64
}

/// A sequence of contractions (or additions) chosen by the degree rule from the root.
fn move_seq(root: &ZykovState, contract: bool) -> Vec<ZMove> {
    let mut s = root.clone();
    s.branching = Branching::Degree;
    let mut seq = vec![];
    for _ in 0..2 * root.n0 {
        let mv = s.legals_moves_inner_pub();
        let Some(m) = mv.into_iter().find(|m| m.contract == contract) else { break };
        s.do_move_inner(&m);
        seq.push(m);
    }
    seq
}

/// Mean time of one move, in nanoseconds, replaying `seq` from the root (clone not timed).
fn ns_per_move(root: &ZykovState, seq: &[ZMove]) -> f64 {
    let reps = (200_000 / seq.len().max(1)).clamp(3, 2000);
    let mut t = 0.0;
    for _ in 0..reps {
        let mut s = root.clone();
        let t0 = Instant::now();
        for m in seq { s.do_move_inner(m); }
        t += t0.elapsed().as_secs_f64();
        std::hint::black_box(&s);
    }
    t * 1e9 / (reps * seq.len().max(1)) as f64
}

pub fn micro(name: &str, g: &Graph) {
    let mut rng = thread_rng();
    let root = ZykovState::new(g, Branching::Degree);
    let (cseq, aseq) = (move_seq(&root, true), move_seq(&root, false));
    let contraction = ns_per_move(&root, &cseq);
    let addition = ns_per_move(&root, &aseq);
    // states at several depths of the Zykov tree
    let depth_max = root.n0.saturating_sub(root.lb).max(1);
    let states: Vec<ZykovState> = (0..50).map(|i| {
        let mut s = root.clone();
        random_walk(&mut s, depth_max * i / 50, &mut rng);
        s
    }).filter(|s| !s.is_final()).collect();
    let avg = |f: &dyn Fn(&ZykovState) -> f64| states.iter().map(|s| f(s)).sum::<f64>() / states.len() as f64;
    let clone = us(2000, || root.clone()) * 1e3;
    let deg = avg(&|s| { let s = { let mut s = s.clone(); s.branching = Branching::Degree; s }; us(200, || s.legals_moves_inner_pub()) }) * 1e3;
    // fill the elite pool as during a run, then time the top-16 ranking (fast and full scan)
    crate::sota::elite_reset();
    for s in states.iter().step_by((states.len() / 10).max(1)) { crate::sota::tabu_bound_elite(s, 2000, &mut rng); }
    let topk = avg(&|s| us(5, || s.topk_moves(TOPK)));
    let topk_ref = avg(&|s| us(5, || s.topk_moves_ref(TOPK)));
    crate::sota::elite_reset();
    let dsat = avg(&|s| us(5, || crate::heuristics::dsatur(s, &mut thread_rng(), true).0));
    let tabu_states: Vec<&ZykovState> = states.iter().step_by((states.len() / 4).max(1)).collect();
    let tabu = tabu_states.iter().map(|s| us(1, || crate::sota::tabu_bound(s, 20000, &mut thread_rng()))).sum::<f64>() / tabu_states.len() as f64;
    println!("| {name} | {} | {:.0} | {:.0} ({}) | {:.0} ({}) | {:.0} | {:.0} | {:.0} | {:.0} | {:.0} |", g.n,
             clone, contraction, cseq.len(), addition, aseq.len(), deg, topk_ref, topk, dsat, tabu);
}

pub fn breakdown(name: &str, g: &Graph, m: crate::Method, secs: f64) {
    reset();
    ON.store(true, Ordering::Relaxed);
    let t = Instant::now();
    let (ub, it) = crate::run(m, g, Duration::from_secs_f64(secs));
    let total = t.elapsed().as_secs_f64();
    ON.store(false, Ordering::Relaxed);
    let a = snapshot();
    let pct = |x: f64| 100.0 * x / total;
    // do_move and legals_moves also run inside playouts only for random playouts; here they are tree work
    let other = total - a[DO_MOVE].1 - a[LEGAL].1 - a[PLAYOUT].1;
    println!("| {name} | {} | {it} | {ub} | {:.0} | {:.1}% ({:.1} us) | {:.1}% ({:.0} us) | {:.1}% ({:.0} us) | {:.1}% |",
             m.name(), it as f64 / total,
             pct(a[DO_MOVE].1), 1e6 * a[DO_MOVE].1 / a[DO_MOVE].0.max(1) as f64,
             pct(a[LEGAL].1), 1e6 * a[LEGAL].1 / a[LEGAL].0.max(1) as f64,
             pct(a[PLAYOUT].1), 1e6 * a[PLAYOUT].1 / a[PLAYOUT].0.max(1) as f64,
             pct(other));
}
