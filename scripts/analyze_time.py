#!/usr/bin/env python3
"""Time-to-chi analysis of article/results/time/trace.csv (anytime traces)."""
import sys, os
import numpy as np, pandas as pd
from scipy.stats import wilcoxon
import matplotlib; matplotlib.use("Agg")
import matplotlib.pyplot as plt

D = sys.argv[1] if len(sys.argv) > 1 else "article/results/time"
BUDGET = float(sys.argv[2]) if len(sys.argv) > 2 else 20.0
best = pd.read_csv("data/targets.csv", header=None, names=["instance", "chi"]).set_index("instance").chi
REF = sys.argv[3] if len(sys.argv) > 3 else f"data/reference/{BUDGET:g}s"  # stored TabuCol/HEA runs
tr = pd.read_csv(f"{D}/trace.csv")
if os.path.exists(f"{REF}/trace.csv"):
    ref = pd.read_csv(f"{REF}/trace.csv")
    tr = pd.concat([tr, ref[~ref.method.isin(set(tr.method))]])  # results in D take precedence
imp, end = tr[tr.kind == "imp"].copy(), tr[tr.kind == "end"].copy()
imp["gap"] = imp.ub - imp.instance.map(best)
end["gap"] = end.ub - end.instance.map(best)
assert (end.gap >= 0).all(), end[end.gap < 0]
methods = ["dsatur", "restart_dsatur", "zykov_walk_dsatur", "mcts_degree_dsatur_c0.5",
           "mcts_dutton_dsatur_c0.5", "mcts_full_dsatur_c0.5", "exact_dsatur_bb", "tabucol", "hea", "mcts_degree_tabu_c0.5", "mcts_full_tabu_c0.5", "zykov_walk_tabu"]
methods = [m for m in methods if m in set(end.method)]
insts = sorted(set(end.instance))
INF = np.inf

def ttt(k):
    """time to reach gap<=k per (instance, method, run); inf if never within budget."""
    hit = imp[imp.gap <= k].groupby(["instance", "method", "run"]).t.min()
    runs = end.set_index(["instance", "method", "run"]).index
    return hit.reindex(runs).fillna(INF)

L = []; P = L.append
P(f"# Time to reach the chromatic number ({len(insts)} instances, budget {BUDGET:.0f}s, stop at best-known chi)\n")
for k in [0, 1, 2]:
    t = ttt(k)
    med = t.groupby(["instance", "method"]).median().unstack()          # median over runs
    succ = t.groupby(["instance", "method"]).apply(lambda s: np.isfinite(s).mean()).unstack()
    rows = []
    for m in methods:
        f = med[m][np.isfinite(med[m])]
        rows.append({"method": m, "instances solved (median run)": len(f),
                     "success rate (all runs)": succ[m].mean(),
                     "median time when solved (s)": f.median() if len(f) else np.nan,
                     "PAR2 mean time (s)": med[m].replace(INF, 2 * BUDGET).mean()})
    P(f"## Reach chi + {k}\n" if k else "## Reach chi (best known)\n")
    P(pd.DataFrame(rows).round(4).to_markdown(index=False) + "\n")
    if k == 0:
        med0 = med

# head to head speed on reaching chi
def h2h(a, b, med):
    x, y = med[a], med[b]
    both = np.isfinite(x) & np.isfinite(y)
    only_a, only_b = (np.isfinite(x) & ~np.isfinite(y)).sum(), (~np.isfinite(x) & np.isfinite(y)).sum()
    r = (y[both] / x[both].clip(lower=1e-6))                      # >1 => a faster
    nontriv = both & ((x > 1e-3) | (y > 1e-3))                    # ignore both-instant instances
    p = wilcoxon(np.log(r[nontriv[both]])).pvalue if nontriv.sum() >= 6 else np.nan
    return {"A": a, "B": b, "chi only by A": only_a, "chi only by B": only_b, "both": both.sum(),
            "A faster": (x[nontriv] < y[nontriv]).sum(), "B faster": (x[nontriv] > y[nontriv]).sum(),
            "geo-mean speed-up A vs B (both, non-instant)": float(np.exp(np.log(r[nontriv[both]]).mean())) if nontriv.sum() else np.nan,
            "Wilcoxon p": p}
A = "mcts_degree_dsatur_c0.5"
P("## Head to head on time-to-chi (median run per instance)\n")
P(pd.DataFrame([h2h(A, b, med0) for b in methods if b != A] +
               [h2h(a, b, med0) for a, b in [("tabucol", "hea"), ("mcts_degree_tabu_c0.5", "tabucol"),
                ("mcts_degree_tabu_c0.5", "zykov_walk_tabu"), ("mcts_degree_tabu_c0.5", A)] if a in med0 and b in med0]).round(4).to_markdown(index=False) + "\n")

# exact solver
ex = end[end.method == "exact_dsatur_bb"]
fin = pd.read_csv(f"{D}/final.csv")
if os.path.exists(f"{REF}/final.csv"): fin = pd.concat([fin, pd.read_csv(f"{REF}/final.csv")])
exf = fin[fin.method == "exact_dsatur_bb"].set_index("instance")
proved = exf.iters == 1
P(f"## Exact DSATUR branch and bound\n\nProved optimal within {BUDGET:.0f}s on {proved.sum()}/{len(exf)} instances "
  f"(median proof time {ex.set_index('instance').t[proved[proved].index].median():.3f}s).\n")

# anytime: gap at checkpoints
grid = np.logspace(-4, np.log10(BUDGET), 60)
def gap_at(ts):
    out = {}
    for (i, m, r), g in imp.groupby(["instance", "method", "run"]):
        g = g.sort_values("t")
        out[(i, m, r)] = [g.gap[g.t <= t].min() if (g.t <= t).any() else np.nan for t in ts]
    return pd.DataFrame(out, index=ts).T
G = gap_at(grid)
G.index = pd.MultiIndex.from_tuples(G.index, names=["instance", "method", "run"])
# reached target => stays at final gap
Gi = G.groupby(["instance", "method"]).mean().ffill(axis=1)
dsat = Gi.xs("dsatur", level="method").iloc[:, -1]
hard = dsat[dsat > 0].index                                     # instances DSATUR alone doesn't solve
cps = [0.01, 0.1, 1, 5, BUDGET]
Gc = gap_at(cps); Gc.index = pd.MultiIndex.from_tuples(Gc.index, names=["instance", "method", "run"])
Gc = Gc.groupby(["instance", "method"]).mean().ffill(axis=1)
tab = Gc.loc[Gc.index.get_level_values(0).isin(hard)].groupby("method").mean().reindex(methods)
tab.columns = [f"gap @ {c:g}s" for c in cps]
P(f"## Mean gap to chi over time ({len(hard)} instances where DSATUR alone is not optimal)\n")
P(tab.round(2).to_markdown() + "\n")
open(f"{D}/summary_time.md", "w").write("\n".join(L)); print("\n".join(L))

fig, ax = plt.subplots(figsize=(8, 4.5))
for m in methods:
    H = Gi.loc[Gi.index.get_level_values(0).isin(hard)]
    if m not in H.index.get_level_values("method"): continue
    sel = H.xs(m, level="method")
    ax.plot(grid, sel.mean(), label=m, lw=2 if m.startswith("mcts") else 1.2, ls="-" if m.startswith("mcts") else "--")
ax.set_xscale("log"); ax.set_xlabel("time (s)"); ax.set_ylabel("mean colours above best-known chi")
ax.set_title(f"Anytime profile on {len(hard)} instances where DSATUR is not optimal"); ax.legend(fontsize=7); ax.grid(alpha=.3)
plt.tight_layout(); plt.savefig(f"{D}/anytime.png", dpi=150)

fig, ax = plt.subplots(figsize=(8, 4.5))
for m in methods:
    if m not in med0: continue
    t = np.sort(med0[m].values); t = t[np.isfinite(t)]
    ax.step(np.r_[1e-5, t], np.arange(len(t) + 1), where="post", label=m, lw=2 if m.startswith("mcts") else 1.2)
ax.set_xscale("log"); ax.set_xlabel("time (s)"); ax.set_ylabel("# instances where best-known chi reached")
ax.legend(fontsize=7); ax.grid(alpha=.3); plt.tight_layout(); plt.savefig(f"{D}/time_to_chi_cactus.png", dpi=150)
