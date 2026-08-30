# FerricStore OLTP Lab

Reproducible experiments for FerricStore object-graph OLTP semantics,
substrates, storage, recovery, and clustering.

## Status

This repository is experimental. Results produced here are evidence for design
review; they are not product commitments, availability claims, or accepted
architecture decisions.

## Evidence rules

- Use synthetic, generated, or explicitly public workloads only. Never commit
  customer data, private design material, credentials, tokens, or production
  payloads.
- Pin source revisions, dependency locks, build profiles, configurations,
  workload seeds, and dataset hashes for every scored run.
- Validate semantic equivalence and safety invariants before comparing
  performance.
- Keep large datasets and raw run output outside Git. Commit only public-safe
  protocols, fixtures, manifests, and reviewed summaries.
- Label single-host and simulated-fault results honestly; they do not establish
  multi-machine durability or availability.

## Planned experiment areas

- Canonical object/point-transaction model and deterministic state-root validation
- Same-SDK mature-substrate adapters
- Native physical-storage candidates
- Concurrent-write, crash, replay, and corruption testing
- Rust data-plane and Elixir gateway measurements
- Multi-process single-host cluster and network-fault experiments

The canonical model is being defined test-first in
[`crates/canonical-model`](crates/canonical-model) under
[EXP-0002](experiments/0002-canonical-model-semantics/README.md). It is a pure
conformance oracle, not the optimized physical engine.

## Development

The repository uses [mise](https://mise.jdx.dev/) to pin the Rust toolchain,
test runner, and coverage tool.

```bash
mise install
mise run check
mise run bench:smoke
```

`mise run check` runs formatting, Clippy, pure/property tests, and deterministic
three-host network simulation. Benchmark smoke numbers are never publishable;
they only verify the benchmark toolchain.

See the repository [architecture](docs/architecture.md), [testing
strategy](docs/testing.md), and [benchmark strategy](docs/benchmarks.md) before
adding an adapter or experiment.

Use the [documentation map](docs/README.md) to find living designs, accepted
decisions, experiment protocols, and reviewed results. The first completed
protocol is [EXP-0001: bootstrap
validation](experiments/0001-bootstrap-validation/README.md); its reviewed
outcome is [R-0001](docs/results/2026-08-29-bootstrap-validation.md).

## License

No software license has been selected yet.
