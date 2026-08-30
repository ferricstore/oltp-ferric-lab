# EXP-NNNN: Performance question

- Status: proposed
- Protocol version: 1
- Evidence class: local relative performance

## Question and falsifiable hypothesis

State one answerable performance question and the minimum useful effect.

## Common operation and semantics

Define the canonical command, terminal outcomes, conflict behavior, state-root
check, and exact client-visible measurement boundary.

## Primary comparison mode

Choose exactly one: capacity at fixed service, latency at fixed load, or
efficiency at fixed service.

## Candidates and strongest baseline

Record revisions, build profiles, configurations, allowed tuning effort, and
why the baseline is the strongest fair qualified comparison.

## Workload matrix

Record operation mix, object sizes, reference fan-out, transaction sizes,
conflict distribution, working-set size, concurrency, offered load, seeds,
data age, cache state, and maintenance state.

## Hard gates

Specify semantic, safety, accounting, error/timeout, p99/p99.9, steady-state,
durability, CPU, RSS, physical I/O, amplification, footprint, and recovery
requirements. Mark a gate not applicable only with a reason.

## Procedure

Specify host controls, warmup, capacity-search procedure, run duration,
randomized pair order, at least seven valid pairs over two sessions, collection
tools, histogram range/precision, and raw-output retention.

## Winner and non-regression rules

Use the default 15% primary improvement with the full 95% confidence interval
beyond 10%, required-workload capacity/p99 non-regression within 5%, and
resource envelopes within 10%, or preregister justified stricter alternatives.

## Verdict rules

Define qualified local winner, qualified non-winner, disqualified,
inconclusive, and invalid outcomes before execution.

## Claims outside scope

List topology, durability, workload, hardware, and production claims this
experiment cannot support.

## Results

Link reviewed result records after execution. Never add acceptance criteria
retrospectively.
