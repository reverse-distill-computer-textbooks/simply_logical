# Paired executable labs

Both languages use only their standard library. Run from the repository root in Bash:

```sh
set -e
for lab in astar abduction; do
  python3 labs/$lab.py --test
  rustc --edition=2021 -D warnings --test labs/$lab.rs -o /tmp/$lab-test
  /tmp/$lab-test
  rustc --edition=2021 -D warnings labs/$lab.rs -o /tmp/$lab
  diff -u <(python3 labs/$lab.py) <(/tmp/$lab)
done
```

## A* with reopening

[Python](astar.py) · [Rust](astar.rs)

A building maintenance route has nonnegative directed edge costs. The demo heuristic is admissible but inconsistent: room 2 estimates 5 while its edge to room 1 costs 1 and room 1 estimates 0. Room 1 is popped at cost 4 and later reopened at cost 2; the optimal goal cost is 6. Suppressed stale heap entries are not the same as permanently closing a node. Tests compare 128 subgraphs times 8 admissible heuristic masks with dense Dijkstra. The Rust implementation uses small fixed graph and cost bounds for teaching, not arbitrary-width arithmetic.

## Minimal explanations

[Python](abduction.py) · [Rust](abduction.rs)

The toy model says an alert follows from low coolant alone (mask 1), or from a stalled fan and a scheduled test together (mask 6). Low coolant and a scheduled test are prohibited together by a model assumption. Results are inclusion-minimal, not necessarily minimum-cardinality or most probable. An empty rule body makes the observation unconditional; the empty explanation then suffices if consistent. The test oracle checks all candidate pairs for strict set inclusion across 2,048 finite models. This is not a general first-order abductive system and the rules are not operational maintenance advice.
