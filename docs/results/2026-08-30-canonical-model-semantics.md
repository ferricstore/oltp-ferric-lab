# R-0002: Canonical model semantics

- Status: reviewed
- Date: 2026-08-30
- Correctness disposition: pass-local
- Performance verdict: not scored
- Evidence class: local correctness

## Traceability

- Experiment: [EXP-0002](../../experiments/0002-canonical-model-semantics/README.md)
- Design: [Design 0003](../designs/0003-canonical-object-and-transaction-model.md)
- Decision: [ADR 0004](../decisions/0004-reference-model-semantics.md)
- Exact implementation revision: `48e06eba0150c1712bb79041f198a57182edb1f6`
- Hosted validation: [GitHub Actions run 33296876379](https://github.com/ferricstore/oltp-ferric-lab/actions/runs/33296876379)

## Question

Can one deterministic, pure Rust model define object-graph point-transaction
semantics strongly enough that future physical and cluster candidates can share
the same conformance oracle?

## TDD evidence

The repository history retains the sequence instead of reconstructing it after
implementation:

1. `d484172` froze the design and EXP-0002 protocol.
2. `0594cd2` added the black-box semantic suite; execution failed because the
   public canonical API did not exist.
3. `1892975` added the minimal pure implementation that made the suite pass.
4. `48e06eb` added the remaining generated invariants, immutable root caching,
   and non-scored mechanism benchmarks.

## Procedure executed

- Ran the canonical black-box test binary before implementation and confirmed
  a compile failure caused by the absent public API.
- Implemented identifiers, objects, state, state-root hashing, transaction
  construction, commit planning, and plan application as separately owned
  modules.
- Ran `mise run check`, workspace documentation tests, `mise run coverage`, and
  `mise run bench:smoke` locally.
- Ran `mise run check` from the exact implementation revision on the linked
  clean GitHub-hosted Linux runner.

## Observations

- Fourteen black-box examples passed through only the public API.
- Five generated properties passed, covering deterministic replay roots,
  committed graph integrity, canonical conflict ordering, monotonic state and
  object versions, and state preservation after rejection.
- The examples cover valid cycles, dangling-reference rejection, atomic
  reference removal and deletion, independent concurrent writes, same-object
  conflicts, stale point reads, snapshot identity, stale plan rejection,
  read-only receipts, and invalid-value construction.
- Four existing experiment-contract tests and the deterministic three-host
  simulation continued to pass.
- Coverage instrumentation completed and produced ignored local HTML output. No
  coverage percentage was preregistered, so coverage sufficiency is not
  claimed.
- Mechanism smoke measurements identified repeated full-state hashing during
  snapshot validation. The implementation now derives the root once when a new
  immutable state is created and stores it privately. Equivalence tests passed
  before and after the change. Smoke values were discarded and are not a
  publishable performance result.
- The canonical crate forbids unsafe code, denies undocumented public API, and
  has no async runtime, I/O, clock, network, lock, channel, database, or adapter
  dependency.

## Decision impact

ADR 0004 is accepted for canonical point-addressed object transactions. Future
adapters must match this model for the covered command and outcome boundary
before any comparative performance result can qualify.

The reference implementation intentionally clones ordered maps and validates
the projected graph directly. This makes it a clarity-first oracle, not the
physical-engine implementation or its performance baseline.

## Claims supported

- Deterministic local semantics for the tested point-read/create/replace/delete
  boundary.
- Per-object optimistic conflict behavior under a serialized commit planner.
- Atomic multi-object graph projection with no committed dangling references.
- Deterministic roots for identical accepted histories.
- Functional-core separation of transaction construction, planning, and
  application.

## Claims not supported

This result does not establish range serializability, phantom prevention,
transaction retry deduplication, reachability collection, persistence,
crash consistency, recovery, corruption handling, sharding, replication,
cross-shard commit, multi-machine behavior, endpoint latency, throughput,
resource efficiency, or product performance.

## Next experiment

Before selecting a physical engine, define canonical commands and replayable
histories above these values, including terminal transaction outcomes and the
first representative object/reference workload shapes. That protocol should
then drive shared adapter conformance and real performance experiments.
