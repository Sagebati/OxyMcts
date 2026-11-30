#!/usr/bin/env python3
"""Compare methods at fixed time budgets, read from anytime traces.

usage: budget_table.py RESULT_DIR [budgets...]   (default budgets: 1 20 60)
The value of a run at budget B is its best bound found at time <= B (runs stop once they reach
the best-known chi, so that value then holds for every later budget). Runs must have been
executed with a time limit >= the largest budget asked."""
import sys, os
import numpy as np, pandas as pd

D = sys.argv[1]
budgets = [float(b) for b in sys.argv[2:]] or [1, 20, 60]
chi = pd.read_csv("data/targets.csv", header=None, names=["instance", "chi"]).set_index("instance").chi
tr = pd.read_csv(f"{D}/trace.csv").assign(src="main")
ref_dir = f"data/reference/{max(budgets):g}s"
if os.path.exists(f"{ref_dir}/trace.csv"):  # stored TabuCol/HEA runs
    ref = pd.read_csv(f"{ref_dir}/trace.csv")
    tr = pd.concat([tr, ref[~ref.method.isin(set(tr.method))].assign(src="ref")])
imp, end = tr[tr.kind == "imp"], tr[tr.kind == "end"]
order = ["dsatur", "exact_dsatur_bb", "restart_dsatur", "mcts_degree_dsatur_c0.5", "mcts_topk_dsatur_c0.5",
         "mcts_full_tabu_c0.5", "mcts_topk_elitetabu_c0.5", "mcts_consensus_elitetabu_c0.5", "tabucol", "hea"]
methods = [m for m in order if m in set(end.method)] + sorted(set(end.method) - set(order))

def at(B):
    # a run that ended before its experiment's time limit stopped by itself
    # (reached chi, DSATUR finished, exact search proved optimality) so its value holds for any B
    limit = end.src.map(end.groupby("src").t.max())  # time limit of the experiment the run belongs to
    ok = end[(end.t < limit - 0.5) | (B <= limit + 0.5)][["instance", "method", "run"]]
    v = imp[imp.t <= B].groupby(["instance", "method", "run"]).ub.min().reset_index().merge(ok)
    return v.groupby(["instance", "method"]).ub.mean().unstack()

L = []; P = L.append
P(f"# Results at fixed time budgets: {', '.join(f'{b:g}s' for b in budgets)}\n")
P("Value of a run at budget B = best number of colours found within B seconds; mean over runs.\n")
summary = {}
for B in budgets:
    v = at(B)
    insts = v.dropna().index  # instances where every method has a value at this budget
    v = v.loc[insts]
    gap = v.sub(chi.reindex(insts), axis=0)
    hard = gap.index[gap.get("dsatur", gap.min(axis=1)) > 0]
    rows = []
    for m in methods:
        if m not in v: continue
        r = {"method": m, "mean gap to chi (hard)": gap.loc[hard, m].mean(),
             "chi reached (all)": int((gap[m] <= 0).sum()), "of": len(insts)}
        if "tabucol" in v and m != "tabucol":
            d = v[m] - v["tabucol"]
            r.update({"vs TabuCol better": int((d < 0).sum()), "tie": int((d == 0).sum()), "worse": int((d > 0).sum())})
        rows.append(r)
    t = pd.DataFrame(rows).set_index("method")
    summary[B] = t["mean gap to chi (hard)"]
    P(f"## Budget {B:g} s  ({len(insts)} instances, {len(hard)} where DSATUR is not optimal)\n")
    P(t.round(2).to_markdown() + "\n")
P("## Mean gap to chi on the hard instances, by budget\n")
P(pd.DataFrame(summary).rename(columns=lambda b: f"{b:g} s").round(2).to_markdown() + "\n")
B = max(budgets); v = at(B); hard = v.index[(v.get("dsatur", v.min(axis=1)) - chi.reindex(v.index)) > 0]
short = {"dsatur": "DSATUR", "exact_dsatur_bb": "exact B&B", "mcts_degree_dsatur_c0.5": "MCTS (report)",
         "mcts_topk_elitetabu_c0.5": "MCTS hybrid", "tabucol": "TabuCol", "hea": "HEA"}
cell = lambda x, c: f"{x:g} ({x - c:+.1f})" if x != c else f"{x:g} (=)"
for b in budgets:
    vb = at(b).loc[hard, [m for m in methods if m in at(b)]].round(1)
    c = chi.reindex(hard)
    tab = vb.apply(lambda col: [cell(x, ci) for x, ci in zip(col, c)]).rename(columns=lambda m: short.get(m, m))
    tab.insert(0, "chi", c)
    P(f"## Per instance at {b:g} s: colours (delta from chi), mean over runs\n"); P(tab.to_markdown() + "\n")
out = "\n".join(L); open(f"{D}/budgets.md", "w").write(out); print(out)
