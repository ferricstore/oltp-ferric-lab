# EXP-0002: Canonical model semantics

- Status: complete
- Protocol version: 1
- Protocol frozen: 2026-08-30
- Evidence class: local correctness

## Question and hypothesis

Can one deterministic, pure Rust model define object-graph point-transaction
semantics strongly enough that future storage and cluster candidates can share
the same conformance oracle?

The hypothesis passes if black-box and generated tests establish the required
properties without runtime, storage, clock, network, or hidden mutable state.

## Scope

- Stable object and transaction identity.
- Opaque typed objects with named outgoing references.
- Immutable state and transaction values.
- Per-object optimistic validation of explicit point reads and mutations.
- Atomic create, replace, and delete operations.
- Cycles with no committed dangling references.
- Deterministic state roots and conflict ordering.
- Separate pure commit planning and plan application.

Range predicates, indexes, persistence, recovery, retry deduplication,
distributed commit, sharding, and performance selection are outside scope.

## TDD protocol

1. Freeze the behavior in this protocol and Design 0003.
2. Add black-box tests using only the intended public API.
3. Run the tests before implementation and retain the failing test commit.
4. Implement the smallest pure modules that make the examples pass.
5. Add generated histories and invariant checks without weakening examples.
6. Run formatting, strict Clippy, unit/property tests, deterministic cluster
   tests, documentation tests, and coverage instrumentation.

Production code may not be added solely to expose internals to a test. Tests
assert terminal outcomes, state values, revisions, and state roots.

## Required examples

- create and read a typed object;
- atomically create a two-object cycle;
- reject a dangling reference without changing state;
- reject deletion of a still-referenced object;
- allow deletion when the same transaction removes the inbound reference;
- allow two non-overlapping writes from one snapshot;
- conflict concurrent updates to the same object;
- conflict a transaction whose point read became stale;
- keep state roots independent of draft/reference insertion order; and
- reject applying a valid plan to a changed base state.

## Generated properties

- Every committed reference resolves.
- A conflict or rejection preserves the exact input state and root.
- Replaying an identical accepted command history yields the same root.
- Conflict identifiers are sorted and contain no duplicates.
- Object versions and writing state revisions increase monotonically.

Every generated failure must shrink to a replayable case retained by Proptest.

## Pass, fail, invalid, and inconclusive

- **Pass:** all required examples and generated properties pass through the
  public API, the crate forbids unsafe code, and the full repository check and
  coverage commands complete.
- **Fail:** a required property has a counterexample or needs hidden I/O,
  nondeterminism, global mutation, or adapter knowledge.
- **Invalid:** the toolchain cannot execute for a documented external reason.
- **Inconclusive:** the public model cannot express a required property without
  choosing an explicitly out-of-scope product contract.

No performance result is produced by this experiment. Microbenchmarks may be
added only as non-scored instrumentation for later hypotheses. The initial
mechanism smoke covers snapshot validation plus staging and single-update commit
planning over several state sizes; its numbers are discarded.

## Result

[R-0002](../../docs/results/2026-08-30-canonical-model-semantics.md) records a
local correctness pass and the exact claims that remain outside this model.
