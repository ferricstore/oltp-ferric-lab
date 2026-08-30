# Reviewed results

This directory contains public-safe conclusions, not raw benchmark output.
Each result is tied to one preregistered experiment and exact source revision.
A failure or inconclusive result is as important as a pass.

## Required result fields

- stable result ID, date, review status, and evidence class;
- experiment protocol and exact source revision;
- question and procedure actually executed;
- environment and material deviations from the protocol;
- correctness preflight and complete terminal outcome accounting where
  operations were scheduled;
- observations without unsupported causal language;
- disposition: pass, fail, invalid, or inconclusive;
- for performance results, separate correctness disposition from performance
  verdict and name the best qualified baseline;
- claims supported and explicitly not supported;
- impact on a design or decision; and
- exact reproduction commands or the retained manifest location.

Raw logs, profiles, datasets, coverage HTML, and benchmark samples belong in
ignored `results/`, `evidence/raw/`, or an approved external evidence store.
Do not paste machine-local paths, secrets, private inputs, or unreviewed numbers
into a summary.

Reviewed results are historical records. Correct an error with a new result
that declares which earlier result it supersedes.

A performance summary must use the
[performance result template](PERFORMANCE_RESULT_TEMPLATE.md). It may call a
candidate a **qualified local winner** only when every hard gate and the
preregistered practical/statistical win rule pass. A correctness pass alone is
not a performance win.

## Result index

| ID | Date | Experiment | Disposition | Evidence |
| --- | --- | --- | --- | --- |
| [R-0001](2026-08-29-bootstrap-validation.md) | 2026-08-29 | [EXP-0001](../../experiments/0001-bootstrap-validation/README.md) | Pass | Local correctness and deterministic simulated network |
| [R-0002](2026-08-30-canonical-model-semantics.md) | 2026-08-30 | [EXP-0002](../../experiments/0002-canonical-model-semantics/README.md) | Pass | Local canonical point-transaction correctness |
