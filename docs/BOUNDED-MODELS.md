# Bounded Models (attos-verification)

## What this crate checks

A `Model` is a finite state transition system: named states,
labelled transitions, one initial state. Helpers validate the model
itself (fail-closed: no states, duplicate states, unknown
endpoints, self-loops, duplicate transitions are all rejected),
compute the reachable set under a budget, and check invariants by
BFS — returning the **shortest** counterexample path when the
invariant fails.

## Budgets

`Budget { max_visited, max_depth }` caps exploration. `truncated` is
true only when a limit actually stopped the search — a complete
exploration under a generous budget reports `truncated: false`.
Bounded search answers "was this proven or cut off?", never silently
mixing the two.

## Conventions

- Model checks are not implementation proofs: a passing invariant
  check covers the model, not the runtime.
- Counterexample paths start at the initial state and end at the
  first violating state; intermediate states satisfy the invariant.
- Reachability is reported sorted, so comparisons are stable.
