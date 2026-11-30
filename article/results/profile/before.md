Times in microseconds (states sampled along random Zykov walks; tabu = tabu_bound with 20000 iterations)

| instance | n | clone root | contraction | addition | clique check | moves (degree) | moves (top-16) | DSATUR | tabu |
|---|---|---|---|---|---|---|---|---|---|
| DSJC125.5 | 125 | 0.2 | 2.6 | 0.1 | 0.0 | 1.7 | 82 | 71 | 29586 |
| DSJR500.5 | 500 | 1.4 | 6.3 | 0.1 | 0.0 | 5.2 | 1267 | 714 | 82036 |
| flat300_28_0 | 300 | 0.2 | 3.4 | 0.1 | 0.0 | 2.4 | 411 | 309 | 38408 |
| le450_15c | 450 | 1.0 | 3.4 | 0.1 | 0.0 | 4.1 | 1294 | 405 | 44416 |
| queen12_12 | 144 | 0.1 | 1.2 | 0.1 | 0.0 | 1.3 | 91 | 64 | 20129 |

MCTS iteration breakdown (5s per method; % of wall time, mean per call)

| instance | method | iterations | ub | iter/s | do_move (replay) | legals_moves | playout | other |
|---|---|---|---|---|---|---|---|---|
| DSJC125.5 | mcts_degree_dsatur_c0.5_rexp2 | 47085 | 19 | 9410 | 13.1% (1.0 us) | 1.7% (2 us) | 81.4% (86 us) | 3.8% |
| DSJC125.5 | mcts_topk_dsatur_c0.5_rexp2 | 24661 | 20 | 4929 | 2.8% (1.3 us) | 51.8% (105 us) | 44.0% (89 us) | 1.4% |
| DSJC125.5 | mcts_topk_elitetabu_c0.5_rexp2 | 1034 | 18 | 207 | 0.1% (1.9 us) | 3.5% (169 us) | 96.3% (4657 us) | 0.1% |
| DSJR500.5 | mcts_degree_dsatur_c0.5_rexp2 | 4598 | 127 | 919 | 3.0% (3.2 us) | 0.7% (8 us) | 95.8% (1042 us) | 0.5% |
| DSJR500.5 | mcts_topk_dsatur_c0.5_rexp2 | 1602 | 127 | 320 | 0.5% (4.4 us) | 66.1% (2060 us) | 33.1% (1034 us) | 0.3% |
| DSJR500.5 | mcts_topk_elitetabu_c0.5_rexp2 | 325 | 127 | 65 | 0.1% (6.4 us) | 17.1% (2612 us) | 82.7% (12735 us) | 0.1% |
| flat300_28_0 | mcts_degree_dsatur_c0.5_rexp2 | 9732 | 39 | 1946 | 4.4% (2.0 us) | 0.8% (4 us) | 94.0% (483 us) | 0.8% |
| flat300_28_0 | mcts_topk_dsatur_c0.5_rexp2 | 3836 | 39 | 767 | 0.9% (2.9 us) | 59.6% (777 us) | 39.0% (508 us) | 0.4% |
| flat300_28_0 | mcts_topk_elitetabu_c0.5_rexp2 | 446 | 34 | 89 | 0.1% (3.6 us) | 9.3% (1041 us) | 90.5% (10158 us) | 0.1% |
| le450_15c | mcts_degree_dsatur_c0.5_rexp2 | 7476 | 23 | 1495 | 3.5% (2.2 us) | 1.1% (7 us) | 94.6% (633 us) | 0.8% |
| le450_15c | mcts_topk_dsatur_c0.5_rexp2 | 1836 | 23 | 367 | 0.4% (2.7 us) | 75.2% (2045 us) | 24.1% (658 us) | 0.3% |
| le450_15c | mcts_topk_elitetabu_c0.5_rexp2 | 436 | 22 | 87 | 0.1% (3.0 us) | 26.5% (3030 us) | 73.3% (8423 us) | 0.1% |
| queen12_12 | mcts_degree_dsatur_c0.5_rexp2 | 52635 | 14 | 10518 | 11.6% (0.8 us) | 2.3% (2 us) | 82.4% (78 us) | 3.7% |
| queen12_12 | mcts_topk_dsatur_c0.5_rexp2 | 20002 | 15 | 3999 | 1.7% (1.0 us) | 63.6% (159 us) | 33.5% (84 us) | 1.2% |
| queen12_12 | mcts_topk_elitetabu_c0.5_rexp2 | 1026 | 13 | 205 | 0.1% (1.6 us) | 5.0% (245 us) | 94.8% (4620 us) | 0.1% |
