# Design 0001: Laboratory repository and evidence flow

- Status: active bootstrap design
- Scope: public OLTP experiment laboratory
- Last reviewed: 2026-08-29

## Goals

- Keep canonical semantics independent from storage, network, runtime, and
  benchmark adapters.
- Make every experiment begin with an answerable question and end with a
  traceable disposition.
- Let one computer provide strong deterministic and single-host evidence
  without presenting it as independent-machine or production evidence.
- Preserve negative and inconclusive outcomes rather than optimizing the
  repository for successful demonstrations.
- Make architecture drift visible during ordinary review.

## Non-goals

- This structure does not select the product's storage engine, consensus
  protocol, object model, Rust/Elixir boundary, or durability contract.
- It does not turn simulated faults into real-machine availability evidence.
- It does not permit local benchmark numbers to become product claims.

## Repository layout

```text
oltp-ferric-lab/
├── crates/                  # Rust components, inward dependencies only
│   ├── experiment-contract/ # Evidence vocabulary and pure validation
│   └── cluster-sim/         # Deterministic multi-host test fixtures
├── experiments/             # Preregistered questions and protocols
├── docs/
│   ├── designs/             # Living intended system
│   ├── decisions/           # Historical choice and rationale
│   └── results/             # Reviewed public-safe conclusions
├── .config/                 # Test-runner policy
├── .github/workflows/       # Fresh-host validation
├── AGENTS.md                # Repository-wide engineering contract
├── mise.toml                # Pinned entry points
└── Cargo.toml               # Rust workspace boundary
```

Directories are created when they own real content. Future adapter, runner,
canonical-model, fixture, schema, and Elixir boundaries are documented in
`../architecture.md`; they should not become empty scaffolding or generic
dumping grounds.

## Dependency and evidence flow

```mermaid
flowchart LR
    Q[Open question] --> P[Preregistered experiment]
    P --> I[Implementation and fixtures]
    I --> C[Correctness preflight]
    C -->|fails| R[Reviewed result]
    C -->|passes| M[Measurement or fault run]
    M --> R
    R --> D{Decision review}
    D -->|changes intent| L[Living design]
    D -->|consequential choice| A[ADR]
    L --> Q

    RAW[(Ignored raw output)] --> R
    I --> RAW
    M --> RAW
```

The arrows above are workflow flow, not source-code dependencies. Source-code
dependencies still point toward the canonical domain and pure mechanisms.

## Record ownership

### Living design

Owns the current intended components, behavior, invariants, and known open
questions. It may link to evidence but may not restate an observation as a
stronger claim.

### Decision record

Owns the context and rationale for a consequential choice. An ADR is accepted
only at the scope it names. Laboratory tool selection is not product
architecture selection.

### Experiment protocol

Owns one falsifiable question, the comparison boundary, procedure, acceptance
rule, invalidation rule, and claims the experiment cannot support. Criteria are
fixed before a scored run.

### Reviewed result

Owns observations from an exact protocol and revision, correctness outcome,
evidence class, limitations, and decision impact. Raw logs, datasets, profiles,
and Criterion output remain in ignored machine-local storage or an approved
external evidence store.

## Invariants

1. No scored result exists without a pre-existing experiment protocol.
2. No passing result exists without terminal outcome accounting and its
   required safety checks.
3. No result claims a stronger failure domain than the environment exercised.
4. No design choice is justified only by an unreviewed raw run.
5. No candidate adapter changes the shared semantic or measurement boundary.
6. Superseded decisions and results remain discoverable.

## Current decisions

| Decision | Scope | Design effect |
| --- | --- | --- |
| [ADR 0001](../decisions/0001-testing-and-benchmark-stack.md) | Laboratory testing and benchmark tools | Establishes deterministic test and separate benchmark lanes |
| [ADR 0002](../decisions/0002-repository-and-evidence-topology.md) | Repository records and evidence lifecycle | Establishes the layout and immutable reviewed-result flow |
| [ADR 0003](../decisions/0003-performance-winner-policy.md) | Local performance selection | Establishes hard gates and meaningful winner thresholds |

## Open questions

Product questions remain open until they receive their own experiment
protocol. The next useful protocol should define the canonical command,
transaction, object/reference, and state-root model; storage-engine or cluster
performance comparisons before that boundary exists would not be equivalent.

## Change triggers

Revise this design when a real component creates a new ownership boundary, the
result contract grows beyond reviewed Markdown summaries, external evidence
storage is selected, or the workflow cannot preserve a failing or inconclusive
experiment without ambiguity.
