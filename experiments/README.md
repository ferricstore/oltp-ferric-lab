# Experiments

Each numbered directory owns one answerable question. The protocol is written
before a scored run and links to its reviewed result afterward. Code shared by
multiple experiments belongs in a clearly owned crate or adapter, not copied
between experiment directories.

## Required protocol

1. Stable experiment ID and status.
2. Question and falsifiable hypothesis.
3. Evidence class and claims explicitly outside scope.
4. Common semantic operation and measurement boundary, when applicable.
5. Candidate and baseline with exact configuration.
6. Synthetic/public input, seed, shape, and dataset age.
7. Correctness preflight and safety invariants.
8. Procedure, warmup, repetitions, fault schedule, and collection plan.
9. Pass, fail, invalid, and inconclusive rules fixed before execution.
10. Raw-output retention location and public reviewed-result link.

For a scored performance experiment, also declare:

- capacity-at-fixed-service, latency-at-fixed-load, or
  efficiency-at-fixed-service as the single primary comparison mode;
- the strongest qualified baseline and its tuning budget;
- latency, error, durability, steady-state, and resource envelopes;
- the practical win margin and confidence rule;
- the canonical workload matrix and required non-regression limit; and
- the exact winner, non-winner, disqualified, inconclusive, and invalid rules.

Use the [performance experiment template](PERFORMANCE_TEMPLATE.md). Unless the
protocol justifies stricter or different thresholds before execution, the
default qualification and 15%/10% winner policy in
`../docs/benchmarks.md` applies.

Use `NNNN-short-title/README.md`. Machine-generated runs go beneath `runs/`
and remain ignored. A protocol amendment made after any scored run must state
why and must use a new result ID.

## Experiment index

| ID | Question | Status | Reviewed result |
| --- | --- | --- | --- |
| [EXP-0001](0001-bootstrap-validation/README.md) | Can the pinned lab bootstrap pass locally and on a clean host? | Complete | [R-0001](../docs/results/2026-08-29-bootstrap-validation.md) |
| [EXP-0002](0002-canonical-model-semantics/README.md) | Can one pure model define deterministic object-graph transaction semantics? | Complete | [R-0002](../docs/results/2026-08-30-canonical-model-semantics.md) |
