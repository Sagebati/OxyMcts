TabuCol iteration cost: fixed k = (best known chi, or DSATUR - 1) on the original graph, 200000 iterations

| instance | n | k | ns per iteration | mean conflicting vertices | ns per (vertex, colour) checked |
|---|---|---|---|---|---|
| DSJC125.5 | 125 | 17 | 3019 | 45.2 | 4.17 |
| DSJR500.5 | 500 | 122 | 12013 | 25.0 | 3.97 |
| flat300_28_0 | 300 | 28 | 11336 | 183.7 | 2.29 |
| le450_15c | 450 | 15 | 8741 | 358.2 | 1.74 |
| queen12_12 | 144 | 12 | 2359 | 75.0 | 2.86 |

Tabu simulation breakdown (% of simulation time; tabu iterations per simulation)

| instance | method | us per simulation | adjacency lists | DSATUR | elite repair | successful levels | failing level | lift + elite | ns per tabu iteration |
|---|---|---|---|---|---|---|---|---|---|
| DSJC125.5 | mcts_topk_elitetabu_c0.5_rexp2 | 46126 | 0.4% | 0.2% | 21.3% (7311 it) | 2.8% (1151 it, 1.3 levels) | 75.3% (20000 it) | 0.0% | 1610 |
| DSJR500.5 | mcts_topk_elitetabu_c0.5_rexp2 | 103830 | 2.1% | 1.1% | 16.0% (4659 it) | 3.3% (1049 it, 0.5 levels) | 77.4% (20000 it) | 0.0% | 3903 |
| flat300_28_0 | mcts_topk_elitetabu_c0.5_rexp2 | 91023 | 1.0% | 0.6% | 15.4% (6232 it) | 9.1% (3799 it, 2.0 levels) | 73.8% (20000 it) | 0.0% | 2979 |
| le450_15c | mcts_topk_elitetabu_c0.5_rexp2 | 57565 | 1.7% | 1.2% | 8.4% (3745 it) | 1.0% (404 it, 0.1 levels) | 87.6% (20000 it) | 0.0% | 2313 |
| queen12_12 | mcts_topk_elitetabu_c0.5_rexp2 | 53849 | 0.2% | 0.2% | 25.2% (10019 it) | 1.7% (754 it, 1.2 levels) | 72.7% (20000 it) | 0.0% | 1742 |
