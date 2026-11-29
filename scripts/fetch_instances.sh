#!/usr/bin/env bash
# Downloads the DIMACS graph-colouring instances (mirror kept by C. Grelier) into data/dimacs.
set -euo pipefail
mkdir -p data/dimacs && cd data/dimacs
base=https://raw.githubusercontent.com/Cyril-Grelier/gc_instances/main/original_graphs
for n in anna david homer huck jean games120 miles250 miles500 miles750 miles1000 miles1500 \
  queen5_5 queen6_6 queen7_7 queen8_8 queen9_9 queen8_12 queen10_10 queen11_11 queen12_12 \
  queen13_13 queen14_14 queen15_15 queen16_16 myciel3 myciel4 myciel5 myciel6 myciel7 \
  fpsol2.i.1 fpsol2.i.2 fpsol2.i.3 inithx.i.1 le450_5a le450_5b le450_5c le450_5d le450_15a \
  le450_15b le450_15c le450_15d le450_25a le450_25b le450_25c le450_25d school1 school1_nsh \
  zeroin.i.1 mulsol.i.1 mulsol.i.2 DSJC125.1 DSJC125.5 DSJC125.9 DSJC250.1 DSJC250.5 DSJC250.9 \
  DSJR500.1 DSJR500.1c DSJR500.5 flat300_20_0 flat300_26_0 flat300_28_0 latin_square_10 qg.order30 \
  1-FullIns_3 2-FullIns_3 3-FullIns_3 4-FullIns_3 1-Insertions_4 2-Insertions_3 3-Insertions_3; do
  [ -f "$n.col" ] || curl -sf -o "$n.col" "$base/$n.col" || echo "missing $n"
done
