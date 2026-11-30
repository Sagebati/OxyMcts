# Transposition cache on the playout (60 s, 13 hard instances, 3 runs)

Uncached top-K + elite tabu runs come from article/results/budgets (same settings).
Mean gap to best-known chi over the 13 instances:

| method | mean gap | MCTS iterations vs uncached | playouts answered by the cache |
|---|---|---|---|
| top-16 + DSATUR | 4.08 | | |
| top-16 + DSATUR, cached | 4.08 | +10 to +135 % | 61-88 % |
| top-16 + elite tabu (hybrid) | 1.74 | | |
| top-16 + elite tabu, cached | 1.74 | +0 to +200 % | 22-65 % |

The cache saves time (more iterations) but does not change the quality: duplicate states are
still separate tree nodes, and a cached reward brings no new information to UCT.
Per instance: le450_15d 18.0 -> 16.7, queen14_14 15.3 -> 15.0, queen16_16 17.3 -> 18.0,
DSJR500.5 125.7 -> 126.3, le450_15c 17.7 -> 18.0; others equal.
