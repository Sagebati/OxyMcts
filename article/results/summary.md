# Results (67 instances, 35 where methods differ)

## Mean gap to best known chromatic number (colours above best known)

| method                   |   mean gap (all) |   mean gap (non-trivial) |   #instances at best known |
|:-------------------------|-----------------:|-------------------------:|---------------------------:|
| mcts_full_dsatur_c0.5    |             1.81 |                     3.43 |                         40 |
| mcts_degree_dsatur_c0.1  |             1.83 |                     3.47 |                         36 |
| mcts_dutton_dsatur_c0.5  |             1.84 |                     3.49 |                         39 |
| mcts_degree_dsatur_c0.5  |             1.86 |                     3.53 |                         38 |
| mcts_degree_dsatur_c1.41 |             1.87 |                     3.55 |                         38 |
| zykov_walk_dsatur        |             2    |                     3.81 |                         37 |
| restart_dsatur           |             2.34 |                     4.45 |                         33 |
| restart_seq              |             3    |                     5.72 |                         32 |
| mcts_degree_greedy_c0.5  |             3.04 |                     5.79 |                         32 |
| mcts_degree_random_c0.5  |             3.26 |                     6.21 |                         31 |
| dsatur                   |             3.27 |                     6.23 |                         31 |

## Paired comparisons on instance means (negative diff = A uses fewer colours)

| A                        | B                       |   A better |   B better |   tie |   mean diff (A-B) |   Wilcoxon p |   p (Bonferroni x10) |
|:-------------------------|:------------------------|-----------:|-----------:|------:|------------------:|-------------:|---------------------:|
| mcts_degree_dsatur_c0.5  | dsatur                  |         35 |          0 |     0 |            -2.697 |        0     |                0     |
| mcts_degree_dsatur_c0.5  | restart_dsatur          |         18 |          1 |    16 |            -0.92  |        0     |                0.003 |
| mcts_degree_dsatur_c0.5  | zykov_walk_dsatur       |         16 |          2 |    17 |            -0.274 |        0.022 |                0.22  |
| mcts_degree_dsatur_c0.5  | restart_seq             |         33 |          0 |     2 |            -2.189 |        0     |                0     |
| mcts_degree_dsatur_c0.5  | mcts_full_dsatur_c0.5   |          9 |          8 |    18 |             0.103 |        0.775 |                1     |
| mcts_degree_dsatur_c0.5  | mcts_dutton_dsatur_c0.5 |          2 |          6 |    27 |             0.046 |        0.453 |                1     |
| mcts_degree_greedy_c0.5  | restart_seq             |          0 |          6 |    29 |             0.074 |        0.031 |                0.312 |
| mcts_degree_random_c0.5  | dsatur                  |          1 |          0 |    34 |            -0.023 |      nan     |              nan     |
| mcts_degree_dsatur_c0.1  | mcts_degree_dsatur_c0.5 |          6 |          5 |    24 |            -0.057 |        0.469 |                1     |
| mcts_degree_dsatur_c1.41 | mcts_degree_dsatur_c0.5 |          2 |          1 |    32 |             0.023 |      nan     |              nan     |

## Median iterations (playouts) per 3 s run

| method                   |   iters |
|:-------------------------|--------:|
| mcts_degree_dsatur_c0.1  |   37517 |
| mcts_degree_dsatur_c0.5  |   34552 |
| mcts_degree_dsatur_c1.41 |   34923 |
| mcts_degree_greedy_c0.5  |   30902 |
| mcts_degree_random_c0.5  |    7317 |
| mcts_dutton_dsatur_c0.5  |   13651 |
| mcts_full_dsatur_c0.5    |    7881 |
| restart_dsatur           |   28044 |
| restart_seq              |   33102 |
| zykov_walk_dsatur        |   13017 |

## Mean colours per instance (non-trivial instances)

| instance     |   n |   best |   dsatur |   restart_dsatur |   zykov_walk_dsatur |   restart_seq |   mcts_degree_dsatur_c0.5 |   mcts_dutton_dsatur_c0.5 |   mcts_full_dsatur_c0.5 |   mcts_degree_greedy_c0.5 |   mcts_degree_random_c0.5 |
|:-------------|----:|-------:|---------:|-----------------:|--------------------:|--------------:|--------------------------:|--------------------------:|------------------------:|--------------------------:|--------------------------:|
| DSJC125.1    | 125 |      5 |        6 |              6   |                 5   |           6   |                       5   |                         5 |                     5   |                       6   |                       6   |
| DSJC125.5    | 125 |     17 |       23 |             21   |                20   |          22   |                      19   |                        19 |                    19.8 |                      22   |                      23   |
| DSJC125.9    | 125 |     44 |       52 |             48   |                47.8 |          49.8 |                      47   |                        47 |                    47.2 |                      50.2 |                      52   |
| DSJC250.1    | 250 |      8 |       10 |              9   |                 9   |          10   |                       9   |                         9 |                     9   |                      10   |                      10   |
| DSJC250.5    | 250 |     28 |       37 |             35   |                35   |          37   |                      35   |                        34 |                    35   |                      37   |                      37   |
| DSJC250.9    | 250 |     72 |       90 |             84.4 |                85.2 |          89.6 |                      84   |                        84 |                    84   |                      90   |                      90   |
| DSJR500.1    | 500 |     12 |       13 |             12   |                12   |          13   |                      12   |                        12 |                    12   |                      13   |                      13   |
| DSJR500.1c   | 500 |     85 |       89 |             86   |                87.2 |          89   |                      87   |                        87 |                    86.2 |                      89   |                      89   |
| DSJR500.5    | 500 |    122 |      130 |            129   |               125.6 |         130   |                     128   |                       128 |                   127   |                     130   |                     130   |
| flat300_20_0 | 300 |     20 |       41 |             39   |                38.8 |          41   |                      38   |                        38 |                    38.2 |                      41   |                      41   |
| flat300_26_0 | 300 |     26 |       42 |             39   |                39.8 |          42   |                      39   |                        39 |                    39   |                      42   |                      42   |
| flat300_28_0 | 300 |     28 |       43 |             39   |                39.4 |          43   |                      39   |                        39 |                    39   |                      43   |                      43   |
| le450_15a    | 450 |     15 |       17 |             16   |                16   |          17   |                      16   |                        16 |                    16   |                      17   |                      17   |
| le450_15c    | 450 |     15 |       25 |             23   |                23   |          25   |                      23   |                        23 |                    22.6 |                      25   |                      25   |
| le450_15d    | 450 |     15 |       24 |             23   |                23   |          24   |                      23   |                        23 |                    23   |                      24   |                      24   |
| le450_25c    | 450 |     25 |       29 |             28   |                28   |          29   |                      27   |                        27 |                    27.8 |                      29   |                      29   |
| le450_25d    | 450 |     25 |       28 |             28   |                27.8 |          28   |                      27   |                        27 |                    27.6 |                      28   |                      28   |
| le450_5a     | 450 |      5 |       10 |              9   |                 8.2 |          10   |                       6.2 |                         6 |                     6.6 |                      10   |                      10   |
| le450_5b     | 450 |      5 |        9 |              8   |                 8.6 |           9   |                       8   |                         8 |                     6   |                       9   |                       9   |
| le450_5c     | 450 |      5 |       10 |              6   |                 5   |          10   |                       5   |                         6 |                     5   |                      10   |                      10   |
| le450_5d     | 450 |      5 |       12 |             11   |                 6   |          12   |                       6   |                         6 |                     5   |                      12   |                      12   |
| queen10_10   | 100 |     11 |       15 |             12   |                12   |          13   |                      12   |                        12 |                    12   |                      13   |                      15   |
| queen11_11   | 121 |     11 |       15 |             13   |                13.8 |          14.2 |                      13   |                        13 |                    14   |                      14.8 |                      15   |
| queen12_12   | 144 |     12 |       16 |             15   |                15   |          16   |                      14   |                        15 |                    15   |                      16   |                      16   |
| queen13_13   | 169 |     13 |       17 |             16   |                16   |          17   |                      16   |                        16 |                    16   |                      17   |                      17   |
| queen14_14   | 196 |     14 |       20 |             17   |                17.2 |          18.4 |                      17   |                        17 |                    17   |                      18.6 |                      20   |
| queen15_15   | 225 |     15 |       20 |             18.4 |                18.8 |          20   |                      18.2 |                        18 |                    18   |                      20   |                      20   |
| queen16_16   | 256 |     17 |       22 |             20   |                20   |          21   |                      20   |                        20 |                    20   |                      21   |                      22   |
| queen6_6     |  36 |      7 |        9 |              9   |                 7   |           7   |                       7   |                         7 |                     7   |                       7   |                       8.2 |
| queen7_7     |  49 |      7 |       10 |              9   |                 8   |           8   |                       8   |                         7 |                     7   |                       8.2 |                      10   |
| queen8_12    |  96 |     12 |       14 |             12   |                12   |          13   |                      12   |                        12 |                    12   |                      13   |                      14   |
| queen8_8     |  64 |      9 |       12 |             10   |                10   |          10   |                       9   |                         9 |                    10   |                      10   |                      12   |
| queen9_9     |  81 |     10 |       13 |             11   |                11   |          11.2 |                      11   |                        10 |                    11   |                      12   |                      13   |
| school1      | 385 |     14 |       17 |             17   |                14   |          17   |                      14   |                        14 |                    14   |                      17   |                      17   |
| school1_nsh  | 352 |     14 |       26 |             25   |                16   |          26   |                      17.2 |                        17 |                    14   |                      26   |                      26   |
