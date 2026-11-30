#!/bin/sh
# Benchmark build: lets the compiler use the CPU's SIMD (AVX2/AVX-512) in the TabuCol inner loop
# (2-3x faster per iteration than the portable build on the test machine).
# Binary: target/native/release/examples/graph_coloring
RUSTFLAGS="-C target-cpu=native" CARGO_TARGET_DIR=target/native cargo build --release --example graph_coloring
