Times in microseconds (states sampled along random Zykov walks; tabu = tabu_bound with 20000 iterations)

| instance | n | clone root | contraction | addition | clique check | moves (degree) | top-16 (full scan) | top-16 (fast) | DSATUR | tabu |
|---|---|---|---|---|---|---|---|---|---|---|
| DSJC125.5 | 125 | 0.1 | 1.3 | 0.1 | 0.0 | 0.9 | 94 | 61 | 63 | 24020 |
| DSJR500.5 | 500 | 1.2 | 8.2 | 0.1 | 0.0 | 7.0 | 1787 | 233 | 880 | 108434 |
| flat300_28_0 | 300 | 0.2 | 2.9 | 0.1 | 0.0 | 2.5 | 674 | 157 | 398 | 59457 |
| le450_15c | 450 | 1.0 | 3.2 | 0.1 | 0.0 | 4.3 | 1766 | 341 | 403 | 48088 |
| queen12_12 | 144 | 0.2 | 1.2 | 0.0 | 0.0 | 1.3 | 142 | 73 | 64 | 21074 |

MCTS iteration breakdown (5s per method; % of wall time, mean per call)

| instance | method | iterations | ub | iter/s | do_move (replay) | legals_moves | playout | other |
|---|---|---|---|---|---|---|---|---|
| DSJC125.5 | mcts_degree_dsatur_c0.5_rexp2 | 49259 | 19 | 9844 | 12.5% (0.9 us) | 1.6% (2 us) | 81.9% (83 us) | 4.0% |
| DSJC125.5 | mcts_topk_dsatur_c0.5_rexp2 | 24167 | 20 | 4830 | 2.7% (1.3 us) | 52.8% (109 us) | 43.1% (89 us) | 1.4% |
| DSJC125.5 | mcts_topk_elitetabu_c0.5_rexp2 | 1039 | 18 | 208 | 0.2% (2.1 us) | 2.0% (95 us) | 97.8% (4706 us) | 0.1% |
| DSJR500.5 | mcts_degree_dsatur_c0.5_rexp2 | 4525 | 128 | 905 | 3.0% (3.3 us) | 0.7% (8 us) | 95.8% (1058 us) | 0.5% |
| DSJR500.5 | mcts_topk_dsatur_c0.5_rexp2 | 1618 | 127 | 323 | 0.6% (4.6 us) | 64.8% (2002 us) | 34.3% (1061 us) | 0.3% |
| DSJR500.5 | mcts_topk_elitetabu_c0.5_rexp2 | 350 | 126 | 70 | 0.2% (8.0 us) | 1.6% (230 us) | 98.1% (14030 us) | 0.1% |
| flat300_28_0 | mcts_degree_dsatur_c0.5_rexp2 | 9583 | 39 | 1916 | 4.5% (2.1 us) | 0.8% (4 us) | 93.8% (489 us) | 0.9% |
| flat300_28_0 | mcts_topk_dsatur_c0.5_rexp2 | 3739 | 39 | 747 | 0.9% (2.9 us) | 60.6% (811 us) | 38.0% (509 us) | 0.5% |
| flat300_28_0 | mcts_topk_elitetabu_c0.5_rexp2 | 501 | 34 | 100 | 0.1% (3.6 us) | 2.3% (230 us) | 97.5% (9737 us) | 0.1% |
| le450_15c | mcts_degree_dsatur_c0.5_rexp2 | 7601 | 23 | 1520 | 3.7% (2.2 us) | 1.1% (7 us) | 94.4% (621 us) | 0.8% |
| le450_15c | mcts_topk_dsatur_c0.5_rexp2 | 1891 | 23 | 378 | 0.4% (2.8 us) | 74.8% (1976 us) | 24.5% (647 us) | 0.3% |
| le450_15c | mcts_topk_elitetabu_c0.5_rexp2 | 584 | 21 | 117 | 0.1% (3.3 us) | 5.4% (464 us) | 94.3% (8091 us) | 0.1% |
| queen12_12 | mcts_degree_dsatur_c0.5_rexp2 | 50924 | 14 | 10177 | 11.7% (0.8 us) | 2.5% (2 us) | 82.1% (81 us) | 3.7% |
| queen12_12 | mcts_topk_dsatur_c0.5_rexp2 | 20272 | 15 | 4050 | 1.7% (1.0 us) | 63.6% (157 us) | 33.6% (83 us) | 1.2% |
| queen12_12 | mcts_topk_elitetabu_c0.5_rexp2 | 1019 | 13 | 204 | 0.1% (1.6 us) | 2.3% (112 us) | 97.5% (4786 us) | 0.1% |
