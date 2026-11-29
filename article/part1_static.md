## 1. Introduction

Graph colouring asks for an assignment of colours to the vertices of a graph such that adjacent vertices differ. Deciding whether k colours suffice is NP-complete, and computing the chromatic number χ(G) is NP-hard. Exact solvers (DSATUR-based branch and bound, SAT/CP, branch-and-price) scale to a few hundred vertices on hard instances; larger ones are handled by heuristics (greedy constructions, tabu search, hybrid evolutionary algorithms).

Monte Carlo Tree Search (MCTS), popularised by computer Go, has been proposed as a way to bring "learning from rollouts" to combinatorial optimisation. This note revisits an MCTS formulation for colouring that casts the problem as a one-player game over **Zykov's operations**, originally developed in a 2020 internship report (Huawei / Université de Paris), and asks the question the report could not answer cleanly: **does the tree search actually matter, or would the same playouts without a tree do just as well?**

## 2. Related work (what we found, and what we did not)

A literature search (web search, November 2026; not a systematic review) found:

* **MCTS for the weighted vertex colouring problem.** Grelier, Goudet and Hao (EvoCOP 2022, arXiv:2202.01665) and the journal extension (arXiv:2304.12146, *SN Computer Science*) build a tree in which each node colours one more vertex in a fixed order, and study replacing random simulations with greedy/local-search heuristics. Different problem (weights), different tree (vertex-by-vertex), but the closest prior art on "MCTS + heuristic playouts + colouring".
* **Nested Monte Carlo Search and NRPA for graph colouring.** Cazenave, Negrevergne and Sikora, *Monte Carlo Graph Coloring* (arXiv:2504.03277, 2025), and earlier Edelkamp et al. (2017), apply nested search / policy adaptation, not UCT trees.
* **Zykov's recurrence in solvers.** χ(G) = min(χ(G/uv), χ(G+uv)) underlies ZykovColor (Hébrard & Katsirelos, CP 2018 / IJCAI 2019), a SAT-based solver, and the dynamic-symmetry-breaking SAT encoding of Heule and Kullmann. These are exact/SAT methods.

We **did not find** a publication that runs UCT-based MCTS over the **Zykov game** (moves = contract or add-edge on a non-adjacent pair, playout = heuristic colouring of the reduced graph) on the standard DIMACS instances. We cannot prove absence — the search tool is limited and the literature is large — so the claim in the paper should be phrased "to the best of our knowledge", and a proper search (Google Scholar, DBLP, Semantic Scholar with backward/forward citations of the three works above) should be done before submission.

## 3. Method

### 3.1 Colouring as a one-player game
State: a graph G' obtained from G by a sequence of operations. Move: a non-adjacent pair (u,v) with either *Contraction* (u and v receive the same colour: merge them) or *Addition* (u and v receive different colours: add edge uv). Terminal: G' is a clique; its order |V(G')| is then an upper bound on χ(G) because the contractions give a proper colouring of G with that many colours. A playout may also stop early by colouring the reduced graph G' with a constructive heuristic; any proper colouring of G' lifts to a proper colouring of G, so the number of colours is again a valid upper bound. (Our test-suite checks this lifting on random Zykov walks.)

The report's reward is `n − ub`. UCT needs rewards in [0,1] and is scale-sensitive, so we use the affine rescaling `(ub₀+1 − ub)/(ub₀+1 − ω)` where ub₀ is the DSATUR bound at the root and ω a greedy clique (lower bound). This is the only deviation from the report's formulation.

### 3.2 Search variants (as in the report)
* **Full UCT**: every non-adjacent pair × {contract, add} is a child (branching factor up to ~n²).
* **Binary / degree** (report §3.3.1.1): a single pair — the maximum-degree vertex with a non-adjacent maximum-degree partner — so every node has exactly two children.
* **Binary / Dutton** (report §3.3.1.2): the pair with the most common neighbours.
* **Playouts**: random Zykov moves to a clique (default playout), random-order greedy (Seq), deterministic DSATUR.

All variants are implemented on top of the `oxymcts` crate (`LazyMcts`, `DefaultLazyTreePolicy`, `DefaultBackProp`, UCT); only the game state, the evaluator and the two heuristic playouts are new (`examples/graph_coloring/`). Graph states use bitset adjacency matrices.

### 3.3 Controls: does the tree matter?
Every method gets the same wall-clock budget and the same incumbent (the DSATUR bound):

* **restart_dsatur** — DSATUR with random tie-breaking, restarted until time is up (no Zykov moves, no tree).
* **restart_seq** — greedy in random order, restarted.
* **zykov_walk_dsatur** — apply a uniformly random number of random binary Zykov moves, then DSATUR (the same playout distribution *without* tree statistics).
