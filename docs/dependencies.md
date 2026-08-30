# Bootstrap dependency review

The project itself has no selected license. This table records the initial
tooling dependency licenses; it is not a project-license decision.

| Dependency | Pinned version | Purpose | Upstream license |
| --- | ---: | --- | --- |
| Rust | 1.94.0 | Compiler and standard test harness | Apache-2.0 OR MIT components |
| cargo-nextest | 0.9.143 | Test execution and grouping | Apache-2.0 OR MIT |
| cargo-llvm-cov | 0.9.0 | Source coverage | Apache-2.0 OR MIT |
| BLAKE3 | 1.8.7 | Deterministic canonical state-root hashing | CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception |
| serde | 1.0.229 | Versioned public manifest values | Apache-2.0 OR MIT |
| serde_json | 1.0.151 | JSON conformance fixtures | Apache-2.0 OR MIT |
| proptest | 1.11.0 | Property/model tests and shrinking | Apache-2.0 OR MIT |
| Tokio | 1.53.1 | Async I/O traits used by simulation tests | MIT |
| Turmoil | 0.7.2 | Deterministic distributed-system simulation | MIT |
| Criterion | 0.8.2 | Statistical Rust microbenchmarks | Apache-2.0 OR MIT |

Review transitive dependencies and redistribution requirements again before a
release or project-license selection.
