# 120 s, 13 hard instances, 3 runs (tabu-iters 20000)

Mean colours (individual runs in brackets). Best-known χ in data/targets.csv.

| instance | TabuCol | HEA | MCTS top-16 + widening + elite tabu | MCTS consensus + elite tabu |
|---|---|---|---|---|
| DSJR500.1c | 87.00 | 86.67 | **86.00** | **86.00** |
| DSJR500.5 | 126.00 | **124.33** | 125.67 | 126.00 |
| flat300_28_0 | **31.00** | **31.00** | 32.00 | 33.00 |
| le450_15c | **16.00** | **16.00** | 17.33 [21,15,16] | 20.00 |
| le450_15d | **16.00** | **16.00** | 16.67 | 20.00 |
| le450_25c | 26.00 | 26.00 | 26.00 | 26.67 |
| le450_25d | 26.00 | 26.00 | 26.00 | 26.67 |
| queen11_11 | 12.00 | 12.00 | 12.00 | 12.00 |
| queen12_12 | 13.00 | 13.00 | 13.00 | 13.00 |
| queen13_13 | 14.00 | 14.00 | 14.00 | 14.00 |
| queen14_14 | 15.00 | 15.00 | 15.00 | 16.00 |
| queen15_15 | **16.00** | 16.67 | 16.33 | 17.00 |
| queen16_16 | **17.00** | 18.00 | 17.33 | 18.00 |

Top-16 hybrid vs TabuCol (means): better 1, tie 7, worse 5.
The only run reaching χ=15 on le450_15c is a top-16 hybrid run; the same method also had a 21-colour run there.
