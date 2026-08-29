# ADR 0002: Repository and evidence topology

Status: accepted for the laboratory bootstrap; revisable with evidence.

## Context

The repository already separated canonical logic, simulation, testing, and
benchmark concepts, but it had no durable distinction between a living design,
a decision, an experiment protocol, and a result. Storing all of them as
general documentation would make it easy to change acceptance criteria after a
run, erase decision history, or treat local smoke output as product evidence.

## Options considered

1. Keep all material as general pages under `docs/`.
2. Create a repository for every experiment.
3. Keep one laboratory repository with typed record directories and one
   self-contained directory per question.

Separate repositories would isolate dependencies well but would duplicate the
canonical contract, tooling, and evidence rules before those boundaries are
stable. General pages would be simple but would not preserve evidence lineage.

## Decision

- Keep living designs in `docs/designs/`.
- Keep append-only rationale in `docs/decisions/`.
- Keep preregistered protocols in `experiments/`, one numbered directory per
  answerable question.
- Keep reviewed, public-safe summaries in `docs/results/`.
- Keep raw datasets and machine-local outputs in root-anchored ignored paths.
- Link every reviewed result to its experiment, exact source revision,
  evidence class, limitations, and decision impact.
- Supersede an accepted decision or reviewed result instead of silently
  rewriting its historical conclusion.

## Consequences

Reviewers can distinguish intent, rationale, method, and observation. Failed
and inconclusive experiments have the same first-class location as successful
ones. Small documentation overhead is required before and after a scored run,
and a future machine-readable result catalog may require schemas or generated
indexes.

This decision governs laboratory organization only. It does not select a
product architecture or require every future experiment to share one release
artifact.

## Replacement trigger

Revisit the topology if independent experiment dependencies can no longer be
isolated in one workspace, reviewed summaries become too numerous to navigate,
or an evidence store provides stronger immutable lineage without weakening
local reproducibility.
