# Testing strategy

The goal is to test almost all protocol and cluster logic deterministically on
one computer, while preserving a separate lane for real external boundaries.
Calling every test a unit test would hide important evidence differences, so
the repository uses explicit layers.

## Test layers

| Layer | Default tools | Runs without Docker | What it proves |
| --- | --- | --- | --- |
| Pure unit | Rust test harness, ExUnit when Elixir arrives | Yes | Local transformations and invariants |
| Property/model | Proptest; StreamData for Elixir | Yes | Generated histories, shrinking, serialization, and state-machine equivalence |
| Deterministic cluster simulation | Turmoil with explicit transport/time/storage ports | Yes | Multi-host elections, messages, partitions, timeouts, retries, and replay under reproducible seeds |
| Concurrency interleavings | Loom, only around small shared-memory primitives | Yes | Enumerated atomic/lock schedules for the tested primitive |
| Adapter integration | Testcontainers or native disposable service | No for container-backed tests | Real PostgreSQL, filesystem, process, and protocol compatibility |
| Native system | Separate release processes and data directories | Yes, but not hermetic | Real process lifecycle, loopback network, fsync, signals, and restart |
| External qualification | Several machines/devices or selected cloud | No | Independent failure domains, device/power behavior, and production topology |

Fast CI contains the first three layers. Integration, native-system, benchmark,
and external suites are selected explicitly; they never masquerade as unit
tests.

## Selected framework

- `cargo-nextest` is the Rust test runner. It isolates tests in processes,
  supports repository profiles and test groups, and never retries by default.
- `proptest` generates and shrinks command/state cases. Every discovered failure
  must retain its smallest replayable seed or trace.
- `turmoil` runs multiple Tokio-style hosts deterministically on one thread and
  controls network partitions, holds, repairs, time, and seeded failure. The
  initial fixture proves that three hosts and a partition/repair cycle run in a
  normal test without real sockets.
- `loom` is reserved for small lock-free or synchronized primitives. It is not a
  cluster simulator and should not wrap the whole database.
- Testcontainers is reserved for real adapter integration. A PostgreSQL test is
  not converted into a unit test by hiding its container startup.
- ExUnit, StreamData, and Mox may be used in the future Elixir subtree. Prefer
  explicit behaviours and pure functions; mock only external ports.

Turmoil's simulated filesystem and barriers are still feature-gated upstream.
Use repository-owned storage and fault ports for authoritative tests until
those features are separately reviewed and pinned.

## Commands

```bash
mise install
mise run test:unit
mise run test:simulation
mise run test
mise run check
mise run coverage
```

`mise run check` is the local and CI gate: formatting, Clippy with warnings
denied, pure/property tests, and deterministic cluster simulation.

## Rules for cluster tests

1. Supply a fixed seed and include it in failure output.
2. Use logical/simulated time; do not add wall-clock sleeps.
3. Never iterate unordered collections when order affects behavior.
4. Control network and failure events through explicit test ports.
5. Assert externally visible outcomes and canonical state, not internal task
   scheduling.
6. Run important scenarios across a frozen seed set in CI and a larger seed set
   in scheduled or manual exploration.
7. Preserve a failing seed as a named regression test.
8. Test quorum-preserving and quorum-losing cases separately.

When the real cluster code arrives, the simulation suite must execute that same
state machine and protocol logic. A simplified test-only Raft or storage engine
cannot establish conformance.

## Flakiness policy

Retries are disabled. A nondeterministic failure is a test or architecture bug,
not a reason to add retries. An environmental integration test may be marked
invalid by an explicit precondition; it may not silently pass after retry.

## Coverage policy

Coverage locates unexercised code but does not measure distributed-state or
fault-space coverage. Track these separately:

- command/outcome/state-transition coverage;
- generated model histories and shrink results;
- simulation seeds and fault-event trigger counts;
- durable activation edges exercised;
- adapter conformance matrix; and
- ordinary source-line/branch coverage.
