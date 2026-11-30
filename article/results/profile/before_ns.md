Moves: ns per move, mean over a whole sequence of degree-rule moves replayed from the root (sequence length in brackets).
Others: states sampled along random Zykov walks; tabu = tabu_bound with 20000 iterations.

| instance | n | clone root (ns) | contraction (ns) | addition (ns) | degree move choice (ns) | top-16 full scan (us) | top-16 fast (us) | DSATUR (us) | tabu (us) |
|---|---|---|---|---|---|---|---|---|---|
| DSJC125.5 | 125 | 122 | 957 (103) | 13 (250) | 825 | 79 | 55 | 59 | 19823 |
| DSJR500.5 | 500 | 1041 | 4321 (365) | 16 (1000) | 4696 | 1508 | 248 | 808 | 82972 |
| flat300_28_0 | 300 | 195 | 2298 (256) | 14 (600) | 2374 | 566 | 145 | 312 | 49158 |
| le450_15c | 450 | 958 | 2296 (425) | 15 (900) | 4483 | 1883 | 343 | 410 | 44301 |
| queen12_12 | 144 | 214 | 867 (127) | 15 (288) | 1299 | 169 | 74 | 82 | 29420 |

MCTS iteration breakdown (0ns per method; % of wall time, mean per call)

| instance | method | iterations | ub | iter/s | do_move (replay) | legals_moves | playout | other |
|---|---|---|---|---|---|---|---|---|
