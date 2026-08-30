# Repository working agreement

This file applies to the entire repository. A more specific `AGENTS.md` may add
rules for a subtree, but it may not weaken the architecture, correctness,
functional-style, reproducibility, or public-data rules below.

## Priorities

Work in this order:

1. Preserve semantic correctness and reproducibility.
2. Keep component boundaries and dependency direction obvious.
3. Prefer a functional core with side effects isolated at the edges.
4. Measure performance at the real operation boundary.
5. Optimize only with equivalence tests and retained evidence.

Performance matters throughout this repository, but a faster implementation
that changes semantics, hides work, loses evidence, or weakens a safety
invariant is a failed experiment.

## Architecture must stay explicit

Use these conceptual layers:

1. **Canonical domain:** commands, object/reference semantics, transaction
   identities, terminal outcomes, invariants, and canonical state roots.
2. **Pure mechanisms:** deterministic transition planning, workload generation,
   validation, comparison, statistics, and replay models.
3. **Ports:** narrow interfaces for storage, clock, randomness, networking,
   scheduling, metrics, and fault injection.
4. **Adapters:** PostgreSQL, physical engines, files, processes, network
   proxies, and other external systems.
5. **Experiment orchestration:** manifests, setup, load generation, collection,
   qualification, and reviewed summaries.

Dependencies point inward. The canonical domain must not import an adapter,
database, runtime, CLI, or experiment implementation. Adapters implement the
shared contract; they must not redefine commands, outcomes, correctness, or the
measurement unit to fit their native API.

Before adding a module or dependency, state which layer owns it and why. Keep
public interfaces small and typed. Avoid circular dependencies and generic
dumping grounds named `common`, `misc`, `helpers`, or `utils`; name modules for
the capability they own.

When a change adds a component, moves responsibility, changes dependency
direction, or alters a data/control flow, update `docs/architecture.md` and the
relevant living design in `docs/designs/` in the same change. Record
consequential or hard-to-reverse choices as a short ADR in `docs/decisions/`.
Do not let code become the only architecture description.

Keep four records distinct:

- `docs/designs/` describes the current intended system and may evolve.
- `docs/decisions/` records why a consequential choice was made and is
  superseded rather than silently rewritten.
- `experiments/` preregisters one answerable question and its protocol.
- `docs/results/` contains reviewed, immutable, public-safe conclusions linked
  to the exact experiment and revision. Raw output never belongs there.

## Functional core, imperative shell

Keep decisions as deterministic transformations from explicit input to
explicit output. Move I/O, time, randomness, process lifecycle, retries, and
mutation into a thin imperative shell.

- Prefer immutable values and value-oriented APIs.
- Represent alternatives and failures with explicit tagged types.
- Make invalid states difficult or impossible to construct.
- Pass configuration, clocks, random seeds, and dependencies explicitly.
- Return commands, transition plans, or effects to execute; do not perform
  hidden I/O from domain logic.
- Keep mutation local, bounded, and encapsulated when it is required for
  performance. Functional style does not require cloning large states.
- Avoid global mutable state, ambient singletons, hidden caches, and implicit
  initialization order.
- Separate validation, decision, and effect execution so each can be replayed
  and tested independently.
- Make concurrency ownership explicit. Shared mutable state requires a written
  invariant and a measured reason.

The preferred shape is:

```text
input -> decode -> validate -> pure decision/transition plan
      -> execute explicit effects -> observe result -> verify invariants
```

### Rust

- Use structs and enums to model the domain; exhaustively match state and
  outcome variants.
- Use `Result` and `Option` for expected failure. Do not use `panic!`, `unwrap`,
  or `expect` on workload-controlled paths.
- Keep async, locks, channels, filesystem calls, sockets, and database clients
  outside canonical transition logic.
- Prefer pure functions and iterators where they remain clear. Do not introduce
  allocation-heavy iterator chains into a hot path without measurement.
- Restrict interior mutability and unsafe code to small modules with documented
  invariants, focused tests, and a demonstrated performance need.
- Make ownership and lifetime boundaries reflect architectural ownership rather
  than bypassing them with broad cloning or shared references.

### Elixir

- Put domain transformations in ordinary pure modules using immutable data,
  pattern matching, pipelines, and explicit tagged results.
- Use processes and `GenServer` for lifecycle, isolation, and coordination—not
  as the only place domain rules exist. Callbacks should delegate decisions to
  pure functions.
- Keep supervision and restart behavior explicit. Message formats are versioned
  contracts, not ad hoc maps shared by convention.
- Do not use the process dictionary or application environment as hidden domain
  state.
- Do not create atoms from workload- or network-controlled strings.
- The Elixir gateway may authenticate, route, budget, and coordinate, but it
  must never invent a commit or terminal transaction outcome.

## One semantic and measurement boundary

All candidates use the same canonical commands, workload schedules, terminal
outcomes, state-root validation, and metrics definitions. Candidate-specific
diagnostics are additional fields, never replacements for the common boundary.

- Validate semantic equivalence before timing.
- Count one scheduled logical operation through terminal client-visible outcome
  as the primary unit. Attempts, RPCs, retries, object mutations, and log entries
  are diagnostics.
- Preserve scheduled work, conflicts, overload, timeouts, and errors in the
  denominator.
- Use deterministic seeds and replayable fault traces.
- Keep baseline and candidate setup symmetric and record every material
  difference.
- Label single-host, Docker, simulated-fault, and external evidence separately.
- Never turn a local result into a production, multi-machine, or durability
  claim.
- Call a candidate a performance winner only under the qualification and
  statistical rules in `docs/benchmarks.md`. A correctness pass is not a
  performance win, and a local winner is not a global or production winner.
- Do not collapse throughput, tail latency, CPU, memory, I/O amplification,
  storage footprint, recovery, and maintenance debt into one score that can
  hide a critical regression.

Every scored run must emit a manifest containing source revisions, dependency
locks, build profile, host/runtime details, exact configuration, command,
workload seed and hash, dataset age, cache state, scheduled/outcome counts,
latency histogram, resource metrics, safety checks, and disposition.

## Testing and change discipline

- Add deterministic unit tests for pure transformations and invariants.
- Add shared conformance tests that every adapter must pass.
- Add property or model-based tests for state-machine and serialization logic.
- Add fault tests at each durable activation boundary before making durability
  claims.
- Keep wall-clock performance thresholds out of ordinary unit tests. Performance
  experiments use the scored harness and retained evidence.
- Run formatting, static analysis, unit/conformance tests, and relevant smoke
  experiments before handing off a change.
- Any optimization must identify its hypothesis, common-operation boundary,
  correctness preflight, measured result, and rollback condition.
- Do not mix unrelated refactors with a scored candidate change.

## Public repository and data safety

This repository is public.

- Use synthetic, generated, or explicitly public inputs only.
- Do not copy private design text, customer traces, production payloads,
  credentials, tokens, host secrets, or proprietary third-party code here.
- Keep raw datasets and machine-local results in ignored external storage.
  Commit only public-safe protocols, fixtures, manifests, and reviewed summaries.
- Review diffs for paths, environment values, logs, and payload samples before
  committing.
- No project license has been selected. Do not add copied source or introduce a
  dependency whose redistribution obligations have not been reviewed.

## Completion standard

A change is complete only when its architecture location is clear, dependency
direction remains valid, the functional core stays independently testable,
side effects are explicit, conformance checks pass, performance claims carry
reproducible evidence, and public-data safety has been reviewed.
