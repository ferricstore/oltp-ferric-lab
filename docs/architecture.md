# Architecture

Status: bootstrap architecture. Update this document whenever responsibility,
dependency direction, or a material data/control flow changes.

## Governing shape

The laboratory uses a functional core and an imperative shell. One canonical
model owns semantics. Every substrate and engine is an adapter to that model,
and every experiment uses one shared runner and result contract.

```mermaid
flowchart TB
    W[Deterministic workloads and saved traces] --> C[Canonical commands and pure model]
    C --> V[Conformance and state-root verification]
    C --> P[Ports: storage, clock, random, transport, faults, metrics]
    P --> A1[PostgreSQL and mature-substrate adapters]
    P --> A2[Physical-engine adapters]
    P --> A3[Deterministic simulation adapters]
    P --> A4[Real process and network adapters]
    A1 --> R[Experiment runner]
    A2 --> R
    A3 --> R
    A4 --> R
    W --> R
    V --> R
    R --> E[Manifest, metrics, state root, and reviewed disposition]
```

Dependencies point toward the canonical model and narrow ports. The canonical
model never depends on PostgreSQL, a physical engine, Tokio, Elixir, Docker, a
CLI, or a benchmark implementation.

## Intended repository boundaries

| Boundary | Responsibility | Must not own |
| --- | --- | --- |
| `crates/experiment-contract` | Public-safe evidence labels, result summaries, and pure validation | Product semantics or candidate-specific metrics |
| `crates/canonical-model` | Object/reference values, immutable point transactions, commit plans, conflicts/rejections, and deterministic state roots | I/O, clocks, network, database clients, locks, async runtimes, or orchestration |
| `crates/cluster-sim` | Deterministic multi-host test fixtures and failure schedules | A second production protocol implementation |
| Future `crates/workload-*` | Generated and replayed logical operation schedules | Candidate tuning or hidden retries |
| Future `adapters/*` | Translate common ports to one substrate or engine | Redefine commands, outcomes, or the primary measurement unit |
| Future `runner` | Setup, scheduling, collection, validation, and manifests | Candidate-specific semantics |
| Future `elixir/` | Gateway/control-plane probes and public boundary measurements | Commit or terminal-outcome authority |
| `experiments/` | One preregistered question, protocol, and acceptance rule per directory | Raw runs or retrospective success criteria |
| `docs/designs/` | Living descriptions of the intended system | Decision history or measured claims |
| `docs/decisions/` | Append-only rationale for consequential choices | A second living design or raw evidence |
| `docs/results/` | Reviewed, public-safe result summaries tied to a revision and protocol | Raw machine output or unsupported extrapolation |

## Testability boundary

Production logic must receive explicit ports for transport, time, randomness,
persistence, and failure hooks. The same logic can then run with:

- pure in-memory ports for unit and property tests;
- deterministic Turmoil hosts for network, time, partition, and restart tests;
- disposable PostgreSQL/containers for integration tests; and
- real native processes for system experiments.

The simulator is not a separate product implementation. If production logic
cannot run under deterministic ports, change its boundary instead of copying
the logic into a test-only model.

## Decision records

Architecture decisions go in `docs/decisions/NNNN-short-title.md`. A decision
record states context, options, choice, consequences, and a falsification or
replacement trigger. Experimental choices remain revisable; code existence
does not make them accepted product decisions.

The complete record flow is defined in the [laboratory repository and evidence
design](designs/0001-laboratory-repository-and-evidence-flow.md). A question is
specified in `experiments/` before a scored run. Raw output remains outside Git;
only a reviewed result in `docs/results/` may influence a decision.
