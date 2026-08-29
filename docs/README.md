# Documentation map

Start with [architecture](architecture.md), then use the record type that
matches the work. Keeping these records separate prevents a benchmark result
from quietly becoming architecture and prevents a changing design document
from erasing why a decision was made.

| Record | Location | Purpose | Change policy |
| --- | --- | --- | --- |
| Architecture | [`architecture.md`](architecture.md) | Boundaries, ownership, and dependency direction | Update with every material structural change |
| Living design | [`designs/`](designs/README.md) | Current intended behavior and data/control flow | Revise explicitly; retain status and open questions |
| Decision record | [`decisions/`](decisions/README.md) | Context, options, choice, consequences, replacement trigger | Do not rewrite history; supersede it |
| Experiment protocol | [`../experiments/`](../experiments/README.md) | Question, hypothesis, procedure, and acceptance rule fixed before measurement | Amend before a run and record the amendment |
| Reviewed result | [`results/`](results/README.md) | Public-safe observation linked to one protocol and revision | Immutable after review; correct with a superseding result |

Testing and measurement rules live in [testing](testing.md) and
[benchmarks](benchmarks.md). Direct dependency and license review is tracked in
[dependencies](dependencies.md).
