# Living designs

Living designs explain the system as it is currently intended to work. They
are allowed to evolve, unlike decision records and reviewed results.

Every design includes:

- status, scope, and last-reviewed date;
- goals and explicit non-goals;
- component ownership and dependency direction;
- data, control, and failure flows where relevant;
- invariants and performance-sensitive boundaries;
- links to the ADRs that authorize consequential choices;
- open questions and the experiment that will answer each one; and
- conditions that would require the design to change.

Use `NNNN-short-title.md`. A proposed design may describe alternatives, but an
accepted consequential choice must also have an ADR in `../decisions/`.

## Current designs

- [0001: Laboratory repository and evidence flow](0001-laboratory-repository-and-evidence-flow.md)
- [0002: Performance evaluation and winner selection](0002-performance-evaluation-and-winner-selection.md)
- [0003: Canonical object and transaction model](0003-canonical-object-and-transaction-model.md)
