# EXP-0001: Bootstrap validation

- Status: complete
- Record reconstructed: 2026-08-29
- Evidence class: local correctness and deterministic simulated network

This non-scored bootstrap validation predates ADR 0002 and is recorded
retrospectively from the committed checks and hosted run. It is the only
bootstrap exception to the normal preregistration flow; future scored or
product-semantic experiments must freeze their protocol before execution.

## Question and hypothesis

Can the pinned laboratory bootstrap execute its complete fast quality gate both
on the development computer and on a clean hosted Linux runner?

The hypothesis passes if the same committed revision installs through `mise`
and all format, strict lint, contract/property, and deterministic cluster tests
pass without retries. Coverage and benchmark smoke must compile and execute
locally, but their numeric output is not scored.

## Scope

The experiment validates repository machinery only:

- pinned tool and dependency installation;
- pure result-contract validation;
- generated terminal-count cases;
- deterministic three-host partition and repair; and
- coverage and microbenchmark entry points.

It does not validate product semantics, physical storage, real processes,
durability, endpoint performance, or independent failure domains.

## Protocol

1. From the exact candidate revision, run `mise install`.
2. Run `mise run check` locally with retries disabled.
3. Run `mise run coverage` and confirm instrumentation completes.
4. Run `mise run bench:smoke` and retain no timing claim.
5. Push the same revision and require the GitHub `CI / check` job to execute
   `mise run check` on a clean hosted Linux runner.

The deterministic cluster scenario uses the committed seed set `0..16` and
simulated time. There is no workload dataset and no cache-state comparison.

## Disposition rules

- **Pass:** every required command and the hosted check pass at the same
  revision without retry.
- **Fail:** a correctness, property, simulation, lint, or formatting check
  fails because of repository behavior.
- **Invalid:** installation or execution fails for a documented external host
  outage that does not exercise repository behavior.
- **Inconclusive:** local and hosted behavior disagree without an identified
  repository or environment cause.

## Result

[R-0001](../../docs/results/2026-08-29-bootstrap-validation.md) records the
reviewed observations and limitations.
