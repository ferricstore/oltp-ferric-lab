# ADR 0003: Performance winner policy

Status: accepted for local laboratory selection; revisable with evidence.

## Context

FerricStore is performance-oriented, but choosing the largest observed
throughput would reward dropped work, high tail latency, relaxed durability,
unbounded compaction debt, favorable run selection, and benchmark-specific
tuning. The laboratory needs a demanding default that can reject a fast but
unusable candidate and distinguish a useful improvement from host noise.

## Options considered

1. Select the largest throughput point from any valid run.
2. Rank candidates with one weighted score across speed and resources.
3. Qualify candidates through non-compensating gates, then rank one primary
   metric using paired runs, a practical margin, and statistical confidence.

The first option is easy to game. The second hides critical losses through
weights. The third makes tradeoffs explicit and keeps “best” scoped to the
conditions actually tested.

## Decision

- Correctness, safety, terminal accounting, service objectives, steady state,
  durability where claimed, and resource envelopes are hard gates.
- Each experiment ranks exactly one primary mode: capacity at fixed service,
  latency at fixed load, or efficiency at fixed service.
- The baseline is the strongest correctly tuned qualified candidate available
  for the same boundary.
- The default local selection uses at least seven randomized paired runs across
  two clean sessions and the median paired relative change with a 95% bootstrap
  confidence interval.
- A qualified local winner improves its primary metric by at least 15%, with
  the full confidence interval beyond 10%, has no required capacity or p99
  regression beyond 5%, and remains inside every resource envelope. The default
  resource non-regression envelope is 10% when no stricter justified value is
  preregistered.
- Required workloads are non-compensating. Aggregate summaries cannot hide a
  failed gate or workload.
- Local results remain local. External topology and production claims require
  later qualification.

## Consequences

The selected design must be meaningfully faster, not merely ahead by noise.
Some real but small improvements will be labeled promising or qualified
non-winners. Experiments take longer and require complete resource collection,
but losing and disqualified results become useful engineering evidence rather
than disappearing behind a headline number.

The default percentages are promotion thresholds, not universal truths. A
protocol may change them only before execution and must explain the product or
measurement reason.

## Replacement trigger

Revisit the policy when repeated experiments show that the default margins are
below or far above measured host variability, product service/resource
objectives are formally accepted, or a dedicated benchmark host enables a
stronger sequential or Bayesian decision rule.
