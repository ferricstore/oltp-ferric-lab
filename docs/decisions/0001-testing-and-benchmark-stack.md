# ADR 0001: Testing and benchmark stack

Status: accepted for the laboratory bootstrap; revisable with evidence.

## Context

The laboratory must test a distributed object-graph OLTP design on one computer
without confusing simulation with production qualification. Protocol logic
must be deterministic and replayable, while real adapters and process boundaries
still need separate integration and system tests. Benchmarks must distinguish
micro-mechanisms from scheduled endpoint operations.

## Decision

- Pin runtimes and developer tools with `mise`.
- Run Rust tests with Cargo and `cargo-nextest`, with retries disabled.
- Use `proptest` for generated and shrinkable state/model tests.
- Use Tokio's `turmoil` for deterministic multi-host network and logical-time
  simulation behind explicit ports.
- Use Loom only for bounded shared-memory interleavings.
- Use Testcontainers or native disposable services for real adapter integration.
- Use Criterion for Rust microbenchmarks and a custom open-loop experiment
  runner for endpoint capacity and latency.
- Use ExUnit, StreamData, and Benchee when the Elixir subtree is introduced.

## Consequences

Production protocol logic must not bind directly to ambient time, randomness,
network, or storage. Simulation can test elections, partitions, retries, and
crashes quickly, but external qualification remains mandatory for independent
failure domains, device behavior, and cloud topology. The repository carries
multiple focused tools instead of pretending one runner proves everything.

## Replacement trigger

Revisit the stack if a selected production runtime cannot execute under the
ports, deterministic replay fails, the simulator diverges materially from the
real protocol behavior, or another maintained framework demonstrates broader
fault coverage with less test-only adaptation.
