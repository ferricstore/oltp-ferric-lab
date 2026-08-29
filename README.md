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

- Canonical command model and deterministic state-root validation
- Same-SDK mature-substrate adapters
- Native physical-storage candidates
- Concurrent-write, crash, replay, and corruption testing
- Rust data-plane and Elixir gateway measurements
- Multi-process single-host cluster and network-fault experiments

## License

No software license has been selected yet.
