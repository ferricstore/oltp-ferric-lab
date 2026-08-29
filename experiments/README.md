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

Use `NNNN-short-title/README.md`. Machine-generated runs go beneath `runs/`
and remain ignored. A protocol amendment made after any scored run must state
why and must use a new result ID.

## Experiment index

| ID | Question | Status | Reviewed result |
| --- | --- | --- | --- |
| [EXP-0001](0001-bootstrap-validation/README.md) | Can the pinned lab bootstrap pass locally and on a clean host? | Complete | [R-0001](../docs/results/2026-08-29-bootstrap-validation.md) |
