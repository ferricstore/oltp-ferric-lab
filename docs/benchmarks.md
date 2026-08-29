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

## Commands

```bash
# Very short compilation/execution check; never publish its numbers.
mise run bench:smoke

# Full Criterion microbenchmark suite.
mise run bench
```

The initial `validate_summary` benchmark proves the benchmark toolchain and
output path. It is not a product-performance claim.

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
