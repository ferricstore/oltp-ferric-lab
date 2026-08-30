# Design 0003: Canonical object and transaction model

- Status: active reference model; validated by EXP-0002
- Scope: pure reference semantics for point-addressed object transactions
- Last reviewed: 2026-08-30

## Purpose

Every storage, recovery, and cluster candidate needs one shared answer for what
an object, reference, transaction, conflict, commit, and canonical state mean.
This design creates that answer as a deterministic functional core before any
physical engine is compared.

It is a conformance oracle, not the optimized storage engine.

## Component boundary

```mermaid
flowchart LR
    C[Canonical command] --> T[Pure transaction builder]
    S[Immutable snapshot] --> T
    T --> P[Pure commit planner]
    N[Current immutable state] --> P
    P -->|commit plan| A[Pure plan application]
    P -->|conflict| X[Terminal conflict]
    P -->|invalid projected graph| J[Terminal rejection]
    A --> S2[New immutable state and state root]
```

The canonical-model crate may depend on value types, deterministic collections,
serialization-independent hashing, and test generators. It must not depend on
Tokio, sockets, clocks, files, databases, locks, channels, process state, or an
experiment runner.

## Object model

A committed object contains:

- a stable, non-zero 128-bit `ObjectId`;
- an application-defined non-empty type tag;
- an opaque byte payload;
- a deterministic map of non-empty reference names to target `ObjectId`s; and
- a monotonically increasing per-object version used by transaction
  validation.

Reference names are unique within an object. Self-references and cycles are
valid. The committed graph never contains a dangling reference. Payload
interpretation belongs above the storage semantics; the reference model must
not inspect or rewrite it.

## State

`DatabaseState` is an immutable value containing objects ordered by `ObjectId`
and a monotonically increasing revision. Revision zero is the empty state.
Applying a writing commit returns a new value and increments the revision once,
regardless of how many objects change. A read-only commit leaves the revision
unchanged.

The state root is derived eagerly when a new immutable state is constructed and
stored privately with that value. Snapshot identity checks are therefore
constant with database size and cannot mutate or invalidate the cache. No
public constructor can pair object data with an unrelated root.

The reference implementation may clone maps because it is an oracle. Physical
candidates must preserve the same behavior without copying the full database.

## Transaction construction

A transaction has a stable non-zero `TransactionId` and is bound to one exact
immutable snapshot revision. Point reads and staged mutations record the
observed object version or observed absence.

- Staging a create observes absence.
- Staging an update observes the existing version.
- Staging a delete requires the object to exist.
- A transaction carries at most one final mutation per object. Callers compose
  repeated application changes into that final object value.
- Reading or staging against a state other than the bound snapshot is rejected
  before commit.

The builder returns a new transaction value for every observation or mutation;
it performs no I/O or hidden mutation.

## Commit semantics

Commit planning validates every observation against the current state.

- If any observed object has a different version or presence, the transaction
  terminates as a conflict and names every conflicting object in canonical
  order.
- If all observations match, all mutations are projected atomically.
- Creates start at version one; updates increment the previous version once.
- References are validated against the complete projected state, so one
  transaction may create a cycle or remove a reference and its target
  atomically.
- A projected dangling reference rejects the entire transaction.
- A version or state-revision overflow rejects the entire transaction.

Applying a plan to a state other than the exact planned base revision fails as
a stale plan. Conflict and rejection never return a modified state.

## Isolation claim

The model provides serializable optimistic validation for explicit point reads
and writes: a transaction conflicts when an object it read or wrote changed
after its snapshot. Non-overlapping point writes may commit from the same
snapshot because validation is per object, not per global revision.

There are no range predicates in this slice, so it makes no phantom-protection
claim.

## Canonical state root

The state root uses a domain-separated BLAKE3 hash over an unambiguous binary
encoding of the revision and every object in `ObjectId` order. The encoding
includes object ID, version, type tag, payload, and every named reference in
name order. Integer and length fields use fixed documented byte order.

The root is independent of map insertion order and physical representation. It
is an equivalence checksum for identical command histories, not a substitute
for a Merkle index, authenticated storage, or corruption recovery.

## Required properties

1. Identical histories produce identical roots.
2. Collection insertion order cannot affect a root or conflict list.
3. A failed transaction cannot change state or revision.
4. Non-conflicting transactions from one snapshot can both commit.
5. Concurrent writes to one object cannot both commit.
6. A changed point read conflicts even when the transaction writes elsewhere.
7. Every committed reference resolves in the same committed state.
8. Multi-object mutation is atomic.

## Performance-sensitive boundaries

Although this is a clarity-first oracle, its external operation boundary is
the future benchmark boundary. Tests and later adapters must distinguish
logical operations from object mutations and retries. Hashing, draft creation,
transaction validation, conflict-set construction, graph validation, and plan
application will each be separately measurable mechanisms.

No optimization may move graph validation, conflict accounting, or state-root
work outside the measured terminal operation when a candidate is compared.

## Explicitly open

- Transaction retry deduplication and persisted terminal outcomes.
- Range/index predicates and phantom prevention.
- Schema evolution and payload validation.
- Referential actions other than restrict/atomic-reference-removal.
- Root-set ownership, reachability garbage collection, and orphan semantics.
- Cross-shard transaction, replication, durability, and recovery contracts.
- Whether externally visible versions are logical or adapter metadata.
- Limits for payload, transaction size, reference fan-out, and graph depth.

These require separate ADRs and experiments. They are not inferred from the
reference implementation.

## Decision and experiment links

- [ADR 0004](../decisions/0004-reference-model-semantics.md)
- [EXP-0002](../../experiments/0002-canonical-model-semantics/README.md)
