# R-NNNN: Performance result

- Status: pending review
- Date: YYYY-MM-DD
- Correctness disposition: pass, fail, invalid, or inconclusive
- Performance verdict: qualified local winner, qualified non-winner,
  disqualified, inconclusive, or invalid
- Evidence class: local relative performance

## Traceability

Link the frozen experiment protocol, exact revisions, manifests, and retained
raw evidence.

## Question and primary comparison mode

Restate the preregistered question without changing its success criteria.

## Environment and deviations

Summarize material host conditions and every deviation. Apply the protocol's
invalidation rule before interpreting performance.

## Qualification gates

Report semantic equivalence, safety, terminal accounting, service objectives,
steady-state debt, durability where applicable, and resource-envelope results.

## Observations

Report all candidates and repetitions: offered/achieved throughput, terminal
outcomes, p50/p95/p99/p99.9/max latency, CPU, RSS, physical I/O,
read/write amplification, footprint, recovery, and maintenance debt. Report
the median paired primary change and its 95% confidence interval.

## Verdict

Name the strongest qualified baseline and apply the frozen winner,
non-regression, disqualification, inconclusive, and invalid rules mechanically.

## Claims supported and not supported

Scope the conclusion to the measured workload, topology, service objective,
resource envelope, and evidence class.

## Design impact

State whether the candidate advances, remains a fallback, requires another
experiment, or is rejected at this configuration. A local winner is not a
production acceptance decision.
