# Time to reach the chromatic number (67 instances, budget 20s, stop at best-known chi)

## Reach chi (best known)

| method                  |   instances solved (median run) |   success rate (all runs) |   median time when solved (s) |   PAR2 mean time (s) |
|:------------------------|--------------------------------:|--------------------------:|------------------------------:|---------------------:|
| dsatur                  |                              31 |                    0.4627 |                        0.0001 |              21.4927 |
| restart_dsatur          |                              33 |                    0.4925 |                        0      |              20.2992 |
| zykov_walk_dsatur       |                              37 |                    0.5572 |                        0      |              17.9476 |
| mcts_degree_dsatur_c0.5 |                              39 |                    0.5821 |                        0.0001 |              16.7981 |
| mcts_dutton_dsatur_c0.5 |                              39 |                    0.5871 |                        0.0001 |              16.7593 |
| mcts_full_dsatur_c0.5   |                              40 |                    0.597  |                        0.0001 |              16.1651 |
| exact_dsatur_bb         |                              38 |                    0.5672 |                        0.0001 |              17.3723 |
| tabucol                 |                              54 |                    0.806  |                        0.0002 |               7.8325 |
| hea                     |                              52 |                    0.7861 |                        0.0002 |               9.0121 |
| mcts_degree_tabu_c0.5   |                              49 |                    0.7214 |                        0.0001 |              10.9646 |
| mcts_full_tabu_c0.5     |                              50 |                    0.7512 |                        0.0002 |              10.2472 |
| zykov_walk_tabu         |                              47 |                    0.7065 |                        0.0001 |              12.3976 |

## Reach chi + 1

| method                  |   instances solved (median run) |   success rate (all runs) |   median time when solved (s) |   PAR2 mean time (s) |
|:------------------------|--------------------------------:|--------------------------:|------------------------------:|---------------------:|
| dsatur                  |                              34 |                    0.5075 |                        0.0001 |              19.7017 |
| restart_dsatur          |                              42 |                    0.6269 |                        0.0001 |              14.9378 |
| zykov_walk_dsatur       |                              46 |                    0.6816 |                        0.0001 |              12.7727 |
| mcts_degree_dsatur_c0.5 |                              47 |                    0.7015 |                        0.0001 |              12.1373 |
| mcts_dutton_dsatur_c0.5 |                              47 |                    0.7015 |                        0.0001 |              12.1558 |
| mcts_full_dsatur_c0.5   |                              48 |                    0.7164 |                        0.0001 |              11.3882 |
| exact_dsatur_bb         |                              42 |                    0.6269 |                        0.0001 |              14.9293 |
| tabucol                 |                              65 |                    0.9602 |                        0.0004 |               1.4601 |
| hea                     |                              61 |                    0.9254 |                        0.0002 |               3.8626 |
| mcts_degree_tabu_c0.5   |                              56 |                    0.8259 |                        0.0003 |               6.6854 |
| mcts_full_tabu_c0.5     |                              57 |                    0.8557 |                        0.0003 |               6.0978 |
| zykov_walk_tabu         |                              54 |                    0.806  |                        0.0002 |               8.0188 |

## Reach chi + 2

| method                  |   instances solved (median run) |   success rate (all runs) |   median time when solved (s) |   PAR2 mean time (s) |
|:------------------------|--------------------------------:|--------------------------:|------------------------------:|---------------------:|
| dsatur                  |                              38 |                    0.5672 |                        0.0001 |              17.3136 |
| restart_dsatur          |                              45 |                    0.6766 |                        0.0001 |              13.14   |
| zykov_walk_dsatur       |                              49 |                    0.7463 |                        0.0001 |              11.1259 |
| mcts_degree_dsatur_c0.5 |                              54 |                    0.806  |                        0.0001 |               8.0961 |
| mcts_dutton_dsatur_c0.5 |                              55 |                    0.8209 |                        0.0001 |               7.4786 |
| mcts_full_dsatur_c0.5   |                              54 |                    0.7861 |                        0.0001 |               8.2335 |
| exact_dsatur_bb         |                              48 |                    0.7164 |                        0.0001 |              11.6841 |
| tabucol                 |                              65 |                    0.9652 |                        0.0002 |               1.2375 |
| hea                     |                              65 |                    0.9701 |                        0.0002 |               1.2485 |
| mcts_degree_tabu_c0.5   |                              62 |                    0.9254 |                        0.0003 |               3.0015 |
| mcts_full_tabu_c0.5     |                              62 |                    0.9254 |                        0.0003 |               3.0007 |
| zykov_walk_tabu         |                              62 |                    0.9254 |                        0.0003 |               3.1701 |

## Head to head on time-to-chi (median run per instance)

| A                       | B                       |   chi only by A |   chi only by B |   both |   A faster |   B faster |   geo-mean speed-up A vs B (both, non-instant) |   Wilcoxon p |
|:------------------------|:------------------------|----------------:|----------------:|-------:|-----------:|-----------:|-----------------------------------------------:|-------------:|
| mcts_degree_dsatur_c0.5 | dsatur                  |               8 |               0 |     31 |          1 |          0 |                                        61.7941 |     nan      |
| mcts_degree_dsatur_c0.5 | restart_dsatur          |               6 |               0 |     33 |          2 |          0 |                                         2.3867 |     nan      |
| mcts_degree_dsatur_c0.5 | zykov_walk_dsatur       |               2 |               0 |     37 |          6 |          0 |                                        75.1161 |       0.0312 |
| mcts_degree_dsatur_c0.5 | mcts_dutton_dsatur_c0.5 |               1 |               1 |     38 |          3 |          4 |                                         2.4409 |       0.5781 |
| mcts_degree_dsatur_c0.5 | mcts_full_dsatur_c0.5   |               2 |               3 |     37 |          6 |          0 |                                        24.431  |       0.0312 |
| mcts_degree_dsatur_c0.5 | exact_dsatur_bb         |               2 |               1 |     37 |          5 |          3 |                                         2.0406 |       0.5469 |
| mcts_degree_dsatur_c0.5 | tabucol                 |               0 |              15 |     39 |          3 |          5 |                                         0.0617 |       0.1094 |
| mcts_degree_dsatur_c0.5 | hea                     |               0 |              13 |     39 |          3 |          5 |                                         0.077  |       0.1484 |
| mcts_degree_dsatur_c0.5 | mcts_degree_tabu_c0.5   |               0 |              10 |     39 |          4 |          4 |                                         0.4072 |       0.7422 |
| mcts_degree_dsatur_c0.5 | mcts_full_tabu_c0.5     |               0 |              11 |     39 |          5 |          3 |                                         0.7518 |       0.9453 |
| mcts_degree_dsatur_c0.5 | zykov_walk_tabu         |               0 |               8 |     39 |          6 |          2 |                                         4.8421 |       0.3828 |
| tabucol                 | hea                     |               2 |               0 |     52 |         13 |          4 |                                         2.2791 |       0.0056 |
| mcts_degree_tabu_c0.5   | tabucol                 |               0 |               5 |     49 |          1 |         17 |                                         0.0983 |       0      |
| mcts_degree_tabu_c0.5   | zykov_walk_tabu         |               2 |               0 |     47 |         15 |          1 |                                        14.189  |       0.0001 |
| mcts_degree_tabu_c0.5   | mcts_degree_dsatur_c0.5 |              10 |               0 |     39 |          4 |          4 |                                         2.4561 |       0.7422 |

## Exact DSATUR branch and bound

Proved optimal within 20s on 26/67 instances (median proof time 0.002s).

## Mean gap to chi over time (36 instances where DSATUR alone is not optimal)

| method                  |   gap @ 0.01s |   gap @ 0.1s |   gap @ 1s |   gap @ 5s |   gap @ 20s |
|:------------------------|--------------:|-------------:|-----------:|-----------:|------------:|
| dsatur                  |          6.08 |         6.08 |       6.08 |       6.08 |        6.08 |
| restart_dsatur          |          4.87 |         4.56 |       4.39 |       4.31 |        4.25 |
| zykov_walk_dsatur       |          5.12 |         4.34 |       3.89 |       3.67 |        3.47 |
| mcts_degree_dsatur_c0.5 |          4.56 |         3.91 |       3.66 |       3.43 |        3.25 |
| mcts_dutton_dsatur_c0.5 |          4.89 |         3.93 |       3.51 |       3.32 |        3.24 |
| mcts_full_dsatur_c0.5   |          5.06 |         4.04 |       3.57 |       3.31 |        3.27 |
| exact_dsatur_bb         |          5    |         4.86 |       4.56 |       4.33 |        4.19 |
| tabucol                 |          2.31 |         1.38 |       0.81 |       0.59 |        0.56 |
| hea                     |          2.4  |         1.75 |       1.14 |       0.72 |        0.61 |
| mcts_degree_tabu_c0.5   |          4.13 |         1.76 |       1.6  |       1.51 |        1.47 |
| mcts_full_tabu_c0.5     |          4.58 |         1.76 |       1.47 |       1.37 |        1.3  |
| zykov_walk_tabu         |          5.31 |         3.01 |       1.9  |       1.63 |        1.51 |
