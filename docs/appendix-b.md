# Appendix B. Two programs for logical conversion

Use symbolic transformations as testable passes. Verify the guarantee at the boundary of each pass, especially where equivalence becomes mere equisatisfiability.

## B.1 Compile formulas into clauses

Eliminate implication, push negation to atoms, standardize bound variables apart, and introduce Skolem symbols whose arguments are the surrounding universal variables; obtain clauses by distributing disjunction over conjunction as needed. From `forall x exists y connected(x,y)`, use `connected(x,f(x))`; using a constant instead improperly requires a common witness for all `x`. Skolemization preserves satisfiability in the enlarged signature, not equivalence in the old signature. **Check:** Which direction of expansion can cost exponentially many clauses? Direct distribution over many independent conjunctions.

## B.2 Make the only-if direction explicit

For the two rules `active(X) :- manual(X)` and `active(X) :- scheduled(X), allowed(X)`, completion defines `active(X)` as equivalent to their body disjunction. The original rules say only that each body suffices. If a body contains a variable absent from the head, existentially quantify it on that disjunct after aligning the head arguments. **Check:** What changes if the installed rules are only a partial list? Completion may rule out models that the original rules still permit.
