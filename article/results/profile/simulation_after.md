TabuCol iteration cost: fixed k = (best known chi, or DSATUR - 1) on the original graph, 100000 iterations, median of 3

| instance | n | k | ns per iteration (previous loop) | ns per iteration (current) | mean conflicting vertices | ns per (vertex, colour) checked |
|---|---|---|---|---|---|---|
| DSJC125.5 | 125 | 17 | 3086 | 1497 | 38.8 | 2.41 |
| DSJR500.5 | 500 | 122 | 13105 | 4628 | 21.2 | 1.80 |
| flat300_28_0 | 300 | 28 | 13164 | 4932 | 167.7 | 1.09 |
| le450_15c | 450 | 15 | 9773 | 4651 | 351.9 | 0.94 |
| queen12_12 | 144 | 12 | 2566 | 1273 | 70.0 | 1.65 |

Moves: ns per move, mean over a whole sequence of degree-rule moves replayed from the root (sequence length in brackets).
Others: states sampled along random Zykov walks; tabu = tabu_bound with 20000 iterations.

| instance | n | clone root (ns) | contraction (ns) | addition (ns) | degree move choice (ns) | top-16 full scan (us) | top-16 fast (us) | DSATUR (us) | tabu (us) |
|---|---|---|---|---|---|---|---|---|---|
| DSJC125.5 | 125 | 107 | 153 (103) | 8 (250) | 263 | 81 | 58 | 63 | 12611 |
| DSJR500.5 | 500 | 1263 | 749 (365) | 8 (1000) | 961 | 1350 | 235 | 802 | 53579 |
| flat300_28_0 | 300 | 277 | 418 (256) | 11 (600) | 654 | 656 | 194 | 324 | 27878 |
| le450_15c | 450 | 987 | 280 (425) | 9 (900) | 933 | 1477 | 344 | 406 | 26838 |
| queen12_12 | 144 | 138 | 150 (127) | 9 (288) | 338 | 127 | 73 | 62 | 10314 |

MCTS iteration breakdown (10s per method; % of wall time, mean per call)

| instance | method | iterations | ub | iter/s | do_move (replay) | legals_moves | playout | other |
|---|---|---|---|---|---|---|---|---|
| DSJC125.5 | mcts_topk_elitetabu_c0.5_rexp2 | 398 | 17 | 40 | 0.0% (0.6 us) | 0.4% (95 us) | 99.6% (25060 us) | 0.0% |
| DSJR500.5 | mcts_topk_elitetabu_c0.5_rexp2 | 135 | 126 | 13 | 0.0% (2.1 us) | 0.4% (292 us) | 99.6% (74048 us) | 0.0% |
| flat300_28_0 | mcts_topk_elitetabu_c0.5_rexp2 | 240 | 32 | 24 | 0.0% (1.1 us) | 0.6% (242 us) | 99.4% (41519 us) | 0.0% |
| le450_15c | mcts_topk_elitetabu_c0.5_rexp2 | 374 | 16 | 37 | 0.0% (1.2 us) | 2.0% (525 us) | 98.0% (26297 us) | 0.0% |
| queen12_12 | mcts_topk_elitetabu_c0.5_rexp2 | 378 | 13 | 38 | 0.0% (0.6 us) | 0.6% (157 us) | 99.4% (26331 us) | 0.0% |

Tabu simulation breakdown (% of simulation time; tabu iterations per simulation)

| instance | method | us per simulation | adjacency lists | DSATUR | elite repair | successful levels | failing level | lift + elite | ns per tabu iteration |
|---|---|---|---|---|---|---|---|---|---|
| DSJC125.5 | mcts_topk_elitetabu_c0.5_rexp2 | 25060 | 0.7% | 0.4% | 27.2% (9800 it) | 4.5% (1723 it, 1.8 levels) | 67.1% (20000 it) | 0.0% | 785 |
| DSJR500.5 | mcts_topk_elitetabu_c0.5_rexp2 | 74048 | 3.0% | 1.5% | 25.2% (8382 it) | 6.8% (2471 it, 1.0 levels) | 63.4% (20000 it) | 0.0% | 2289 |
| flat300_28_0 | mcts_topk_elitetabu_c0.5_rexp2 | 41519 | 2.3% | 1.3% | 21.5% (8093 it) | 11.0% (4151 it, 2.7 levels) | 63.5% (20000 it) | 0.0% | 1238 |
| le450_15c | mcts_topk_elitetabu_c0.5_rexp2 | 26297 | 3.9% | 2.8% | 18.7% (5590 it) | 5.5% (1789 it, 0.5 levels) | 69.0% (20000 it) | 0.0% | 895 |
| queen12_12 | mcts_topk_elitetabu_c0.5_rexp2 | 26331 | 0.6% | 0.5% | 26.6% (10501 it) | 2.1% (834 it, 1.3 levels) | 70.2% (20000 it) | 0.0% | 831 |
