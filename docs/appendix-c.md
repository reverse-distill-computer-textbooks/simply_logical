# Appendix C. Practice keyed to the chapter sequence

These are newly written exercises and explanations, not answers to the book’s exercises.

## C.1 Trace a recursive query

**Prompt:** With edges A→B and B→C, why does a nonempty-path rule derive A→C? **Answer:** Reachability from B to C gives the recursive subgoal needed after taking A→B.

## C.2 Test entailment with a model

**Prompt:** Does `A → B` imply `B → A`? **Answer:** No. `A=false, B=true` satisfies the premise and falsifies the converse.

## C.3 Read operational pruning

**Prompt:** A predicate enumerates red then blue; a cut commits immediately after the first color succeeds. What changes? **Answer:** Blue is no longer backtracked over through that choice point. A later test failure does not restore the pruned answer.

## C.4 Resolve inheritance conflicts

**Prompt:** Two immediate parents assign incompatible defaults to the same object. Is either answer forced? **Answer:** Not without an explicit priority or conflict semantics. A traversal order is not a logical justification.

## C.5 Pick a frontier discipline

**Prompt:** One route has two edges and another has three. When is breadth-first search guaranteed to return the shorter route first? **Answer:** When shorter means fewer edges and the usual finite branching and queue order assumptions hold. Unweighted depth is not weighted cost.

## C.6 Bound a remaining cost

**Prompt:** A graph of unit-cost cardinal moves has walls but no shortcuts. Why can Manhattan distance be an admissible heuristic? **Answer:** Even without the walls every legal path needs at least that many steps, and walls cannot lower this bound.

## C.7 Distinguish a parse from an assertion

**Prompt:** A parser returns `all(panels, tested)`. Does that show the panels were tested? **Answer:** No. It describes the assertion; truth requires interpretation against evidence.

## C.8 Retract under an exception

**Prompt:** A default marks an uninspected artifact displayable; a later inspection records damage. What retracts? **Answer:** The default permission, if damage is its declared exception, not the inspection fact.

## C.9 Find a missing counterexample

**Prompt:** All positive examples are smooth and blue. What new observation might distinguish these attributes as predictors? **Answer:** A labeled object with exactly one attribute, such as a smooth orange object.
