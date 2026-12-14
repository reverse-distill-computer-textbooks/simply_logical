# Cross-chapter review

## An answer that gets delayed

**Question.** One graph edge opens a long cycle, while another reaches the target in two steps. The relation admits a proof. Why might a top-down Prolog run fail to return it?

**Answer.** A depth-first traversal can keep choosing the cyclic branch before making progress on the second one. Add loop handling suitable for the query or use a fairer traversal; neither changes what the pure rules entail. A visited key must preserve every part of state that affects successors.

## A reusable rule is a different hypothesis

**Question.** A room’s fan is noisy. One explanation is a loose panel. Five different rooms show noise together with the same sensor pattern. What changes between explaining one room and inducing a rule?

**Answer.** A single explanation adds plausible ground premises under an existing theory. A learned rule should generalize to cases not yet observed; test it against counterexamples or held-out rooms. Neither establishes the underlying physical cause without more evidence.

## Revising an unsupported conclusion

**Question.** A program takes the absence of a reservation record as evidence that a room is free. A delayed sync inserts such a record. Did logic become unsound?

**Answer.** Classical consequences did not retract under premise addition. The application chose a defeasible interpretation of absence in a snapshot. If the snapshot is incomplete, return “status unknown” or make the freshness assumption explicit rather than relying on failed lookup.
