# Start here

The same representation can support very different reasoning tasks. A parser asks what sentence a grammar can derive. A diagnosis asks which additional premises would explain what was observed. An inductive learner asks which reusable rule accounts for several examples.

## Edition and reading order

Use the [author-distributed PDF of the 1994 original](https://github.com/simply-logical/simply-logical/releases/download/v1.0/SL.pdf) and the [chapter index](../CHAPTERS.md). Match the numbered section IDs: the PDF is not a facsimile of the print pagination in Part III, and the interactive web edition is maintained separately.

![Distinguishing deduction, abduction, and induction](../diagrams/reasoning.svg)

## A-star lab

Compare heuristic shortest-path search to a reference solver: [Python](../labs/astar.py) · [Rust](../labs/astar.rs). Before choosing a heuristic, decide how close the lower bound can get to the true remaining cost and what it costs to compute.

## Abduction lab

Enumerate finite explanations with an explicit consistency check: [Python](../labs/abduction.py) · [Rust](../labs/abduction.rs). A minimal hypothesis set need not be the smallest one, much less the most probable one. Write down which comparison you intend.

## How to use the notes

- For Prolog control, read [Chapter 3](03.md) alongside [Chapter 2](02.md) and keep a declarative prediction separate from the runtime trace.
- For search, read [Chapter 5](05.md) before [Chapter 6](06.md). Compare when a node first enters the agenda with when its cost becomes final.
- For uncertainty, contrast [Chapter 8](08.md) with [Chapter 9](09.md). Ask whether the unknown is a missing fact for this case or a rule for later cases.

See the [lab runner instructions](../labs/README.md) and try the [cross-chapter review](review.md).
