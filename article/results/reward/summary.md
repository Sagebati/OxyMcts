# Reward shape (60 s, 13 hard instances, 3 runs)

x = (ub - lb) / (ub0 + 1 - lb). linear: 1 - x; quadpen: 1 - x^2; quadrew: (1 - x)^2.
Linear runs and TabuCol/HEA from article/results/budgets (same settings).

Mean gap to best-known chi:

| method | linear | quadpen | quadrew |
|---|---|---|---|
| MCTS degree + DSATUR (report) | 4.05 | 3.92 | 4.00 |
| MCTS top-16 + elite tabu (hybrid) | 1.74 | 1.77 | **1.44** |
| TabuCol | 1.36 | | |
| HEA | 1.41 | | |

Hybrid with quadrew vs linear: better 5, tie 6, worse 2. The 21-colour runs on le450_15c/d
are gone (16, 16, 16 on both). vs TabuCol: better 1 (le450_15d), tie 10, worse 2
(DSJR500.5, flat300_28_0). vs HEA: better 4, tie 7, worse 2.

## Reward depending on the number of vertices n

npow: ((n - ub)/(n - lb))^n ~ exp(-g); npow4: ((n - ub)/(n - lb))^(n/4) ~ exp(-g/4), g = ub - lb.

| hybrid reward | mean gap (13 hard, 60 s, 3 runs) |
|---|---|
| linear | 1.74 |
| quadpen 1 - x^2 | 1.77 |
| **quadrew (1 - x)^2** | **1.44** |
| npow | 1.54 |
| npow4 | 1.56 |
| TabuCol | 1.36 |
| HEA | 1.41 |

All convex shapes (quadrew, npow, npow4) remove the 21-colour runs on le450_15c/d. The n-dependent
ones are not better than quadrew (differences of 0.1 = ~1.3 colours summed over 13 instances,
within the noise of 3 runs). Nothing helps on flat300_28_0 (lb far below chi).

## One-parameter encoding: exponential reward with a temperature (and alternatives)

| hybrid reward | mean gap | mean within-instance sd over runs | vs TabuCol (better/tie/worse) |
|---|---|---|---|
| linear | 1.74 | 0.53 | 1/6/6 |
| quadrew (1 - x)^2 | 1.44 | 0.04 | 1/10/2 |
| **exp2: exp(-(ub - lb)/2)** | **1.41** | 0.15 | **2/9/2** |
| expbest1: exp(-(ub - best)/1) | 1.74 | 0.40 | 1/8/4 |
| expsd: exp(-(ub - lb)/sd of last 100) | 1.64 | 0.33 | 1/6/6 |
| rank (fraction of earlier playouts beaten) | 1.74 | 0.41 | 0/8/5 |
| TabuCol | 1.36 | 0.11 | |
| HEA | 1.41 | 0.15 | |

exp2 ties HEA; one exp2 run reached chi = 15 on le450_15c. Rewards whose reference moves during the
run (expbest1, rank, and expsd's adaptive T) bring the 21-colour runs back: a node rewarded early
keeps a mean measured against a worse reference (non-stationary rewards, as predicted for UCT).
flat300_28_0 stays at 32 with every reward, including those that do not use lb: its gap is not
caused by the reward reference.
