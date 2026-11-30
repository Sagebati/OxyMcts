Moves: ns per move, mean over a whole sequence of degree-rule moves replayed from the root (sequence length in brackets).
Others: states sampled along random Zykov walks; tabu = tabu_bound with 20000 iterations.

| instance | n | clone root (ns) | contraction (ns) | addition (ns) | degree move choice (ns) | top-16 full scan (us) | top-16 fast (us) | DSATUR (us) | tabu (us) |
|---|---|---|---|---|---|---|---|---|---|
| DSJC125.5 | 125 | 115 | 193 (103) | 8 (250) | 266 | 88 | 56 | 61 | 20548 |
| DSJR500.5 | 500 | 1054 | 774 (365) | 9 (1000) | 984 | 1436 | 221 | 710 | 85508 |
| flat300_28_0 | 300 | 203 | 358 (256) | 8 (600) | 592 | 557 | 148 | 323 | 62006 |
| le450_15c | 450 | 984 | 349 (425) | 18 (900) | 995 | 1825 | 448 | 403 | 38003 |
| queen12_12 | 144 | 148 | 148 (127) | 8 (288) | 331 | 136 | 72 | 62 | 20835 |

MCTS iteration breakdown (5s per method; % of wall time, mean per call)

| instance | method | iterations | ub | iter/s | do_move (replay) | legals_moves | playout | other |
|---|---|---|---|---|---|---|---|---|
| DSJC125.5 | mcts_degree_dsatur_c0.5_rexp2 | 56246 | 19 | 11242 | 3.3% (0.2 us) | 0.5% (0 us) | 92.1% (82 us) | 4.0% |
| DSJC125.5 | mcts_topk_dsatur_c0.5_rexp2 | 23789 | 20 | 4755 | 0.6% (0.3 us) | 54.7% (115 us) | 43.1% (91 us) | 1.5% |
| DSJC125.5 | mcts_topk_elitetabu_c0.5_rexp2 | 1042 | 18 | 208 | 0.0% (0.4 us) | 2.0% (97 us) | 97.9% (4698 us) | 0.1% |
| DSJR500.5 | mcts_degree_dsatur_c0.5_rexp2 | 4840 | 128 | 968 | 0.8% (0.8 us) | 0.2% (2 us) | 98.6% (1018 us) | 0.5% |
| DSJR500.5 | mcts_topk_dsatur_c0.5_rexp2 | 1674 | 127 | 335 | 0.1% (1.1 us) | 65.5% (1954 us) | 34.1% (1019 us) | 0.3% |
| DSJR500.5 | mcts_topk_elitetabu_c0.5_rexp2 | 338 | 126 | 68 | 0.0% (1.6 us) | 1.5% (226 us) | 98.3% (14550 us) | 0.1% |
| flat300_28_0 | mcts_degree_dsatur_c0.5_rexp2 | 9986 | 39 | 1997 | 1.1% (0.5 us) | 0.2% (1 us) | 97.9% (490 us) | 0.9% |
| flat300_28_0 | mcts_topk_dsatur_c0.5_rexp2 | 3812 | 39 | 762 | 0.2% (0.7 us) | 60.8% (797 us) | 38.6% (506 us) | 0.5% |
| flat300_28_0 | mcts_topk_elitetabu_c0.5_rexp2 | 397 | 33 | 79 | 0.0% (0.9 us) | 1.7% (217 us) | 98.2% (12378 us) | 0.1% |
| le450_15c | mcts_degree_dsatur_c0.5_rexp2 | 8075 | 23 | 1615 | 0.9% (0.5 us) | 0.2% (1 us) | 98.2% (608 us) | 0.7% |
| le450_15c | mcts_topk_dsatur_c0.5_rexp2 | 2031 | 23 | 406 | 0.1% (0.7 us) | 74.4% (1831 us) | 25.2% (620 us) | 0.3% |
| le450_15c | mcts_topk_elitetabu_c0.5_rexp2 | 585 | 22 | 117 | 0.0% (0.8 us) | 5.7% (488 us) | 94.1% (8047 us) | 0.1% |
| queen12_12 | mcts_degree_dsatur_c0.5_rexp2 | 59881 | 14 | 11958 | 3.7% (0.2 us) | 0.7% (1 us) | 91.6% (77 us) | 4.0% |
| queen12_12 | mcts_topk_dsatur_c0.5_rexp2 | 20322 | 15 | 4063 | 0.5% (0.3 us) | 64.6% (159 us) | 33.7% (83 us) | 1.2% |
| queen12_12 | mcts_topk_elitetabu_c0.5_rexp2 | 1015 | 13 | 203 | 0.0% (0.4 us) | 2.4% (118 us) | 97.5% (4805 us) | 0.1% |
