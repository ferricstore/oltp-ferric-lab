# Design 0002: Performance evaluation and winner selection

- Status: active laboratory design
- Scope: single-computer candidate comparison
- Last reviewed: 2026-08-30

## Goal

Select the fastest qualified design for FerricStore's declared workload without
allowing throughput to hide incorrect results, latency collapse, unbounded
maintenance debt, or excessive resource consumption.

## Non-goals

- Claiming global database leadership from one host.
- Converting deterministic simulation into real-process performance evidence.
- Combining unrelated metrics into a score that can compensate for a critical
  regression.
- Fixing one workload mix before the canonical object and transaction semantics
  are defined.

## Selection model

```mermaid
flowchart LR
    C[Candidate and strongest baseline] --> E[Semantic equivalence]
    E -->|fail| D[Disqualified]
    E --> S[Safety and durability gates]
    S -->|fail| D
    S --> L[Service and steady-state gates]
    L -->|fail| D
    L --> R[Resource envelopes]
    R -->|fail| D
    R --> P[Paired statistical comparison]
    P -->|margin met| W[Qualified local winner]
    P -->|valid but slower| N[Qualified non-winner]
    P -->|uncertain| I[Inconclusive]
```

Correctness, safety, service, and resource limits are non-compensating gates.
Only candidates that pass all applicable gates enter performance ranking.

## Primary comparison modes

An experiment chooses one:

- capacity at a fixed service objective;
- tail latency at a fixed offered load; or
- efficiency at fixed capacity and latency.

This keeps the selection question falsifiable. All other metrics remain visible
as gates and diagnostics.

## Canonical workload matrix

The matrix will be frozen after the canonical semantic model is defined. It is
expected to cover at least:

- point object read and update;
- creation and deletion with references;
- short graph traversal;
- multi-object transaction within one shard;
- conflicting concurrent writes;
- non-conflicting concurrent writes;
- a working set that fits memory and one that exceeds the allowed cache; and
- steady-state ingestion with required maintenance active.

Cluster, cross-shard, recovery, and degraded-mode rows are added only after
their semantics and real execution boundary exist. A candidate cannot be
called the overall local winner while a required row is missing or failed.

## Measurement boundary

One logical operation is measured from its scheduled open-loop time until its
single terminal client-visible outcome. Attempts, retries, internal object
mutations, log records, and RPCs are diagnostics. Offered load, achieved
throughput, all terminal outcomes, latency histograms, CPU, RSS, logical and
physical I/O, amplification, storage footprint, and background debt are
recorded together.

## Winner rule

ADR 0003 accepts the laboratory default: at least seven randomized paired runs
across two clean sessions; median paired change with a 95% bootstrap confidence
interval; at least 15% primary improvement with the full interval beyond 10%;
no required capacity or p99 regression beyond 5%; and no resource regression
beyond the preregistered envelope, defaulting to 10%.

These are promotion thresholds, not claims that smaller improvements are
imaginary. A smaller or uncertain improvement remains a useful result but does
not choose the product direction.

## Performance-first development loop

1. Define the operation and invariant in the canonical model.
2. Add equivalence and fault tests.
3. Measure the reference mechanism and identify its limiting resource.
4. State one optimization hypothesis and rollback trigger.
5. Implement behind the same port without changing semantics.
6. Run the full qualification and workload matrix.
7. Retain the result whether it wins, loses, or is inconclusive.

## Open questions

- Exact object sizes, graph fan-out, transaction sizes, read/write ratios, and
  conflict distributions for the canonical matrix.
- Product latency and durability objectives.
- Memory, storage, CPU, and recovery envelopes for the intended deployment.
- Which mature systems form the strongest fair baselines for each layer.
- When a second physical machine is required to confirm a local winner.

Each answer changes experiment configuration materially and must be frozen in
the relevant protocol rather than inferred during a run.
