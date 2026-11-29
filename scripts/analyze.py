#!/usr/bin/env python3
"""Summarise article/results/results.csv: tables (markdown) + figures."""
import sys, itertools
import numpy as np, pandas as pd
from scipy.stats import wilcoxon
import matplotlib; matplotlib.use("Agg")
import matplotlib.pyplot as plt

CSV = sys.argv[1] if len(sys.argv) > 1 else "article/results/results.csv"
OUT = CSV.rsplit("/", 1)[0]
# Best known / optimal chromatic numbers from the literature (typed from memory of the usual
# DIMACS tables; flat300_28_0 and the large DSJ/le450 values are best-known, not proven optimal).
BEST = dict(anna=11, david=11, homer=13, huck=11, jean=10, games120=9, miles250=8, miles500=20,
 miles750=31, miles1000=42, miles1500=73, queen5_5=5, queen6_6=7, queen7_7=7, queen8_8=9, queen9_9=10,
 queen8_12=12, queen10_10=11, queen11_11=11, queen12_12=12, queen13_13=13, queen14_14=14,
 queen15_15=15, queen16_16=17, myciel3=4, myciel4=5, myciel5=6, myciel6=7, myciel7=8,
 **{"fpsol2.i.1": 65, "fpsol2.i.2": 30, "fpsol2.i.3": 30, "inithx.i.1": 54, "zeroin.i.1": 49,
    "mulsol.i.1": 49, "mulsol.i.2": 31}, school1=14, school1_nsh=14,
 le450_5a=5, le450_5b=5, le450_5c=5, le450_5d=5, le450_15a=15, le450_15b=15, le450_15c=15,
 le450_15d=15, le450_25a=25, le450_25b=25, le450_25c=25, le450_25d=25,
 **{"DSJC125.1": 5, "DSJC125.5": 17, "DSJC125.9": 44, "DSJC250.1": 8, "DSJC250.5": 28, "DSJC250.9": 72,
    "DSJR500.1": 12, "DSJR500.1c": 85, "DSJR500.5": 122, "flat300_20_0": 20, "flat300_26_0": 26,
    "flat300_28_0": 28, "1-FullIns_3": 4, "2-FullIns_3": 5, "3-FullIns_3": 6, "4-FullIns_3": 7,
    "1-Insertions_4": 5, "2-Insertions_3": 4, "3-Insertions_3": 4})

df = pd.read_csv(CSV)
df["best"] = df.instance.map(BEST)
bad = df[df.ub < df.best]
if len(bad): print("!! bound below best known (bug or wrong table):\n", bad.groupby(["instance", "method"]).ub.min())
m = df.groupby(["instance", "method"]).ub.mean().unstack()
n = df.groupby("instance").n.first(); best = df.groupby("instance").best.first()
methods = list(m.columns)
nontrivial = m.index[(m.max(axis=1) - m.min(axis=1)) > 0]
lines = []
P = lines.append
P(f"# Results ({len(m)} instances, {len(nontrivial)} where methods differ)\n")

gap = m.sub(best, axis=0)
P("## Mean gap to best known chromatic number (colours above best known)\n")
t = pd.DataFrame({"mean gap (all)": gap.mean(), "mean gap (non-trivial)": gap.loc[nontrivial].mean(),
                  "#instances at best known": (gap.round(6) <= 0).sum()}).sort_values("mean gap (all)")
P(t.round(2).to_markdown() + "\n")

def compare(a, b):
    d = (m[a] - m[b]).loc[nontrivial]          # negative => a better (fewer colours)
    w, l, tie = (d < 0).sum(), (d > 0).sum(), (d == 0).sum()
    try: p = wilcoxon(d[d != 0]).pvalue if (d != 0).sum() >= 6 else float("nan")
    except ValueError: p = float("nan")
    return dict(A=a, B=b, **{"A better": w, "B better": l, "tie": tie, "mean diff (A-B)": d.mean(), "Wilcoxon p": p})

pre = "mcts_degree_dsatur_c0.5"
pairs = [(pre, "dsatur"), (pre, "restart_dsatur"), (pre, "zykov_walk_dsatur"), (pre, "restart_seq"),
         (pre, "mcts_full_dsatur_c0.5"), (pre, "mcts_dutton_dsatur_c0.5"),
         ("mcts_degree_greedy_c0.5", "restart_seq"), ("mcts_degree_random_c0.5", "dsatur"),
         ("mcts_degree_dsatur_c0.1", pre), ("mcts_degree_dsatur_c1.41", pre)]
pairs = [(a, b) for a, b in pairs if a in m and b in m]
c = pd.DataFrame([compare(a, b) for a, b in pairs])
c["p (Bonferroni x%d)" % len(c)] = (c["Wilcoxon p"] * len(c)).clip(upper=1)
P("## Paired comparisons on instance means (negative diff = A uses fewer colours)\n")
P(c.round(3).to_markdown(index=False) + "\n")

it = df[df.method != "dsatur"].groupby("method").iters.median()
P("## Median iterations (playouts) per 3 s run\n"); P(it.to_frame().to_markdown() + "\n")

focus = [x for x in ["dsatur", "restart_dsatur", "zykov_walk_dsatur", "restart_seq", pre, "mcts_dutton_dsatur_c0.5",
         "mcts_full_dsatur_c0.5", "mcts_degree_greedy_c0.5", "mcts_degree_random_c0.5"] if x in m]
tab = m.loc[nontrivial, focus].round(1)
tab.insert(0, "best", best.loc[nontrivial]); tab.insert(0, "n", n.loc[nontrivial])
P("## Mean colours per instance (non-trivial instances)\n"); P(tab.to_markdown() + "\n")
open(f"{OUT}/summary.md", "w").write("\n".join(lines)); print("\n".join(lines))

# Figure 1: gap to best known
fig, ax = plt.subplots(figsize=(9, 4.5))
order = t.index.tolist()
ax.boxplot([gap.loc[nontrivial, k].values for k in order], tick_labels=order, showmeans=True)
ax.set_ylabel("colours above best known"); ax.tick_params(axis="x", rotation=60); ax.set_yscale("symlog")
plt.tight_layout(); plt.savefig(f"{OUT}/gap_boxplot.png", dpi=150)
# Figure 2: paired difference vs the restart control
fig, ax = plt.subplots(figsize=(9, 4))
d = (m[pre] - m["restart_dsatur"]).loc[nontrivial].sort_values()
ax.bar(range(len(d)), d.values, color=["tab:green" if x < 0 else "tab:red" if x > 0 else "gray" for x in d])
ax.set_xticks(range(len(d))); ax.set_xticklabels(d.index, rotation=90, fontsize=6)
ax.set_ylabel("colours: MCTS-DSATUR minus restart-DSATUR"); plt.tight_layout(); plt.savefig(f"{OUT}/mcts_vs_restart.png", dpi=150)
