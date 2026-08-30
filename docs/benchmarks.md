# Benchmark strategy

Benchmarks are executable experiments with correctness preflights. They are not
tests that merely print operations per second.

## Benchmark lanes

| Lane | Tool | Intended use | Not valid for |
| --- | --- | --- | --- |
| Pure microbenchmark | Criterion | Codec, hash, validation, transition-planning, allocation, and data-structure mechanisms | Product throughput or tail latency |
| Deterministic work count | Unit/model harness and optional instruction counters on qualified Linux | Comparisons that should not depend on wall-clock scheduling | I/O or endpoint latency |
| Same-host adapter | Shared experiment runner | Physical engines or substrates behind an equivalent operation | Cross-machine/vendor claims |
| Endpoint open-loop | Shared experiment runner plus mergeable histograms | Scheduled logical operations through terminal outcome | Criterion-style per-call timing |
| Cluster functional/performance | Real processes or deterministic simulation, clearly separated | Protocol mechanisms and later real local throughput | Multi-AZ availability from one host |

Criterion is the default Rust microbenchmark framework. Benchee is the future
Elixir microbenchmark framework. Neither replaces the open-loop endpoint runner.

## Required benchmark contract

Every scored benchmark declares:

- question and falsifiable hypothesis;
- exact common operation and primary metric;
- baseline and candidate revisions/configurations;
- correctness and result-equivalence preflight;
- workload seed, data shape/size/age, cache state, and background work;
- warmup, duration, repetitions, pair randomization, and invalid-run rules;
- scheduled/outcome/error/conflict counts and full latency histogram;
- CPU, RSS, logical/physical bytes, and relevant maintenance debt;
- evidence class and claims explicitly outside the run; and
- pass, fail, invalid, or inconclusive disposition.

No benchmark may discard scheduled work, conflicts, overload, timeouts, or
errors to improve its score. No result is selected from the best run, and
percentiles from different runs are not averaged.

## What “best” means

There is no honest globally fastest database result from one computer. The
strongest claim this laboratory can initially make is **qualified local winner
for a named workload, topology, service objective, and resource envelope**.

Every performance experiment selects exactly one primary comparison mode:

1. **Capacity at fixed service:** highest sustainable offered load while all
   latency, error, durability, and resource gates pass.
2. **Latency at fixed load:** lowest tail latency at the same offered load and
   terminal-outcome mix.
3. **Efficiency at fixed service:** lowest CPU, memory, physical I/O, or storage
   cost while capacity and latency remain non-inferior.

Report every dimension in all modes. The primary mode determines the winner;
it does not permit regressions through the hard gates.

## Hard qualification gates

A candidate is disqualified before statistical ranking if any applicable gate
fails.

| Gate | Requirement |
| --- | --- |
| Semantics | Same canonical command stream, terminal outcomes, conflict rules, and verified state root as the reference model |
| Safety | Zero invariant, corruption, lost-acknowledgement, or acknowledged-write-loss violations |
| Accounting | Every scheduled operation has one terminal outcome; retries and overload remain visible |
| Service | Preregistered timeout/error ceilings and p99/p99.9 latency objectives pass at the scored offered load |
| Load | Open-loop offered load is preserved; achieved throughput alone cannot hide queuing or dropped work |
| Steady state | Warmup is complete and compaction, checkpoint, cache, and queue debt do not grow without bound |
| Durability | If durability is claimed, acknowledged results survive the specified crash/restart boundary |
| Resources | CPU, peak RSS, physical bytes, write/read amplification, storage footprint, and recovery time stay inside preregistered envelopes |
| Generality | The optimization applies to the declared workload class and is not triggered by benchmark identity or a single frozen fixture |

If a gate is not relevant, the protocol must explain why before execution.
An omitted gate is not an implicit pass.

## Default local winner policy

A protocol may set stricter rules. Changing these defaults requires a written
reason before the first scored run.

- Compare against the strongest correctly tuned qualified baseline, not merely
  the easiest baseline to beat. Retain every baseline result.
- Run at least seven valid randomized baseline/candidate pairs across at least
  two clean measurement sessions on the same machine.
- Use identical workload traces or paired seeds, data age, cache policy,
  durability mode, build profile, CPU allocation, and background-work policy.
- Report the median paired relative change and a 95% bootstrap confidence
  interval. Preserve per-run histograms and resource counters.
- A **qualified local winner** must improve the preregistered primary metric by
  at least 15%, with the full 95% confidence interval showing at least a 10%
  improvement over the best qualified baseline.
- No required workload may have a statistically supported regression greater
  than 5% in capacity or p99 latency at equivalent service.
- No constrained resource metric may regress by more than its preregistered
  envelope. If no special envelope is justified, the default is 10%.
- Repeat the full canonical workload matrix. A geometric mean may summarize
  qualified results, but it cannot compensate for a failed gate or required
  workload.

The 15%/10% rule deliberately demands both a useful effect and separation from
ordinary single-host noise. A smaller effect can be recorded as promising, but
it is not sufficient to select a product direction.

## Performance verdicts

| Verdict | Meaning | Design consequence |
| --- | --- | --- |
| Qualified local winner | All gates pass and the default or preregistered win margin is met against the best baseline | Eligible for the next experiment stage; not yet a production claim |
| Qualified non-winner | All gates pass, but another candidate is faster or the practical win margin is not met | Retain as a valid fallback; do not select for performance |
| Disqualified | A correctness, safety, service, steady-state, or resource gate fails | Reject at this configuration even if one headline metric is faster |
| Inconclusive | The point estimate looks promising but uncertainty, noise, or conflicting workloads prevent ranking | Improve the protocol or collect the preregistered additional runs |
| Invalid | Setup, instrumentation, environment, or protocol execution is not comparable | Fix the cause and run a new result; never reinterpret as pass or fail |

“Pass” by itself means only that the stated correctness or functional protocol
passed. It never means “fastest” or “chosen.”

## Endpoint measurement rules

- Generate work open-loop from the preregistered schedule. Record offered and
  achieved throughput separately.
- Measure from scheduled send time through the terminal client-visible outcome
  so queueing is included and coordinated omission is not hidden.
- Retain a mergeable histogram for every run and report at least p50, p95, p99,
  p99.9, maximum, timeout count, and overflow count.
- Determine sustainable capacity with a fixed, preregistered search procedure;
  do not manually stop at a favorable load.
- Run long enough to cross the applicable flush, checkpoint, compaction,
  garbage-collection, and cache-aging boundaries.
- Start candidates in randomized order and record thermals, competing load,
  CPU frequency policy, and other material host conditions.

## Commands

```bash
# Very short compilation/execution check; never publish its numbers.
mise run bench:smoke

# Full Criterion microbenchmark suite.
mise run bench

# Canonical-model mechanism smoke only; never publish its numbers.
mise run bench:canonical:smoke
```

The initial `validate_summary` benchmark proves the benchmark toolchain and
output path. Canonical-model mechanism benchmarks cover snapshot validation and
single-update commit planning over multiple state sizes. Neither smoke lane is
a product-performance claim.

## Adding a microbenchmark

1. Put the mechanism behind a pure function or narrow port.
2. Add equivalence/unit/property tests first.
3. Benchmark representative small, normal, and adversarial shapes.
4. Use `std::hint::black_box` only to prevent elimination, never to hide setup
   that belongs in the measured operation.
5. Keep fixture construction outside the measured closure unless construction
   is the operation being studied.
6. Record allocation and byte counts when they explain the result.
7. Promote an endpoint claim only through the shared experiment runner.

## Performance-regression policy

Ordinary CI compiles benchmarks but does not gate on noisy wall-clock numbers.
A regression gate requires a dedicated stable host, randomized paired runs,
retained raw results, and a preregistered statistical rule. Correctness,
capacity, and tail non-inferiority remain non-compensating gates.

## Method references

- [SPEC CPU 2026 run and reporting rules](https://www.spec.org/cpu2026/docs/runrules.html)
  motivate repeatability, complete conditions of observation, output
  validation, reproducibility, and avoiding benchmark-special optimizations.
- [Criterion.rs statistical output](https://bheisler.github.io/criterion.rs/book/user_guide/command_line_output.html)
  documents confidence intervals, bootstrap resampling, noise thresholds, and
  outlier diagnostics for mechanism-level benchmarks.
- [The Tail at Scale](https://research.google/pubs/the-tail-at-scale/) explains
  why tail latency and utilization must be treated as first-class service
  properties rather than replaced by averages.
- [HdrHistogram](https://github.com/HdrHistogram/HdrHistogram) provides the
  mergeable high-dynamic-range histogram model and coordinated-omission
  correction used as design guidance for the future endpoint runner.
