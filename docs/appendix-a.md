# Appendix A. A catalogue of useful predicates

Treat this appendix as an interface checklist rather than a source-code listing.

## A.1 Built-ins and their modes

Unification, term identity, and arithmetic equality answer distinct questions: `X = 2+3` binds a term, `X is 2+3` evaluates the right side first, and `5 =:= 2+3` compares numeric results. Groundness tests inspect instantiation, not truth of a proposition. Document which inputs must already be instantiated and what errors callers should expect. **Check:** Which call can produce `X = 5` by evaluating the addition? The one using `is`.

## A.2 Design small reusable relations

For a utility such as `adjacent(A,B,List)`, specify whether it enumerates *occurrences* or distinct value pairs. A pair appearing twice in the input can yield two correct proofs, even if a downstream set hides that multiplicity. Test empty, singleton, repeated-value, and partially bound calls separately. **Check:** Why doesn't correctness on fully ground inputs establish behavior when the list argument is unknown? Generating candidate lists can require an unbounded search.
