# R-0001: Bootstrap validation

- Status: reviewed
- Date: 2026-08-29
- Disposition: pass
- Evidence class: local correctness and deterministic simulated network

This is a retrospective, non-scored bootstrap record. The checks were executed
before ADR 0002 introduced formal experiment preregistration. The procedure and
observations are reconstructed from the committed code and hosted run; no
performance measurement from that run is retained or claimed.

## Traceability

- Experiment: [EXP-0001](../../experiments/0001-bootstrap-validation/README.md)
- Revision: `be6bfd0507d07ddc63bc833b88203104a3b1c0c5`
- Hosted run: [GitHub Actions run 33252680245](https://github.com/ferricstore/oltp-ferric-lab/actions/runs/33252680245)
- Relevant decision: [ADR 0001](../decisions/0001-testing-and-benchmark-stack.md)

## Question

Can a clean host install the pinned toolchain and pass the repository's
functional architecture, test, simulation, and benchmark-tooling bootstrap?

## Procedure executed

The repository ran its format check, Clippy with warnings denied, pure and
property tests, and deterministic cluster simulation through `mise run check`.
Coverage generation and the Criterion smoke lane were also executed locally.
The same checked-in lockfiles and `mise run check` were then exercised on a
clean GitHub-hosted Linux runner.

## Observations

- Four contract tests passed: three example tests and one generated property
  test covering exact terminal-outcome accounting.
- One deterministic three-host network scenario passed across the frozen seeds
  `0..16`. It exercised reachability of two hosts, isolation of the third, and
  reachability after repair using simulated transport and logical time.
- Coverage instrumentation completed and produced a local HTML report. No
  coverage percentage threshold was preregistered, so no coverage sufficiency
  claim is made.
- The Criterion smoke lane compiled and executed. Its wall-clock measurements
  were intentionally discarded because the protocol defines smoke output as
  toolchain validation, not performance evidence.
- The clean hosted check passed at the linked revision. Earlier hosted attempts
  exposed missing Rust component metadata in the lockfile; the revision above
  includes the correction and is the only hosted run used for this disposition.

No logical OLTP workload was scheduled, so terminal operation counts and a
canonical product state root do not apply to this bootstrap-only experiment.

## Decision impact

The result supports retaining the testing and benchmark stack selected by ADR
0001 for the next laboratory increment. It also demonstrates that deterministic
multi-host behavior can run in the ordinary fast test gate on one computer.

## Claims not supported

This result does not establish object-graph semantics, transaction correctness,
durability, recovery, consensus safety, real-process behavior, throughput,
latency, storage efficiency, multi-machine availability, or any FerricStore
product-performance claim.

## Reproduction

```bash
mise install
mise run check
mise run coverage
mise run bench:smoke
```

The benchmark smoke command verifies compilation and execution only; do not
publish or compare its timing output.
