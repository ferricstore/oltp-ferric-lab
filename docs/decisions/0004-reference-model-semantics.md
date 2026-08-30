# ADR 0004: Reference-model semantics

Status: accepted for canonical point semantics by R-0002.

## Context

Storage and cluster candidates cannot be compared until they implement the
same observable behavior. The first model must cover object identity, graph
integrity, atomic mutation, concurrent writes, point-read dependencies, and
deterministic comparison without prematurely selecting a physical layout or
distributed protocol.

## Options considered

1. Last-writer-wins replacement with no conflict outcome.
2. Global state-revision conflict detection for every concurrent writer.
3. Per-object optimistic validation over an immutable snapshot.

Last-writer-wins loses acknowledged application intent unless a higher layer
implements conflict control. Global revision validation is simple but turns
independent writes into conflicts and would distort scalability experiments.
Per-object validation preserves independent concurrency while keeping the
reference model deterministic.

## Decision

- Use stable non-zero 128-bit object and transaction identifiers.
- Treat payload bytes as opaque and references as a deterministic named map.
- Allow cycles and self-references, but reject every committed dangling
  reference.
- Build transactions from one exact immutable snapshot.
- Record observed version or absence for every point read and mutated object.
- Validate observations against current state at commit.
- Permit independent point writes from the same snapshot; conflict overlapping
  writes and stale point reads.
- Project and validate the entire write set atomically before applying it.
- Separate pure commit planning from pure plan application.
- Generate a deterministic state root over the canonical logical and versioned
  state.

## Consequences

The model can test meaningful concurrency without a global write lock and can
serve as an oracle for storage adapters. Graph-integrity validation in the
simple reference implementation may scan more state than a physical engine;
this is acceptable because candidates will need indexes or ownership metadata
while preserving the result.

The model does not yet cover phantoms, idempotent transaction retries,
reachability collection, or distributed commit. Those remain visible open
questions rather than accidental behavior.

## Acceptance rule

Accept this ADR when EXP-0002 passes black-box examples and generated histories
for deterministic roots, atomicity, graph integrity, same-object conflict,
read/write dependency conflict, and independent-write progress. Otherwise keep
it proposed and record the counterexample.

EXP-0002 satisfied this rule at revision
`48e06eba0150c1712bb79041f198a57182edb1f6`; see
[R-0002](../results/2026-08-30-canonical-model-semantics.md). Acceptance does
not extend to the explicitly excluded range, retry, persistence, recovery, or
distributed semantics.

## Replacement trigger

Revisit the decision if the product requires last-writer-wins semantics, range
predicates cannot compose with the validation model, graph integrity requires a
different ownership contract, or physical candidates cannot preserve the
semantics within the accepted performance envelope.
