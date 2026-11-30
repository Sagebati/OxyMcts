#!/usr/bin/env python3
"""Store reference-method results (TabuCol, HEA) once, so later benchmarks don't rerun them.

usage: store_reference.py RESULT_DIR BUDGET_SECONDS [methods...]
Copies the rows of those methods from RESULT_DIR/{final,trace}.csv into
data/reference/<budget>s/{final,trace}.csv (duplicates removed)."""
import sys, os
import pandas as pd
src, budget = sys.argv[1], sys.argv[2]
methods = sys.argv[3:] or ["tabucol", "hea"]
dst = f"data/reference/{budget}s"
os.makedirs(dst, exist_ok=True)
for name, key in [("final", ["instance", "method", "run"]), ("trace", ["instance", "method", "run", "kind", "t"])]:
    new = pd.read_csv(f"{src}/{name}.csv")
    new = new[new.method.isin(methods)]
    if name == "trace":  # keep only runs that completed (have a final row)
        done = pd.read_csv(f"{src}/final.csv")[["instance", "method", "run"]]
        new = new.merge(done, on=["instance", "method", "run"])
    path = f"{dst}/{name}.csv"
    old = pd.read_csv(path) if os.path.exists(path) else new.iloc[:0]
    out = pd.concat([old, new]).drop_duplicates(subset=key, keep="first")
    out.to_csv(path, index=False)
    print(f"{path}: {len(out)} rows ({len(out) - len(old)} new)")
