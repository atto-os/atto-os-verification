# Initial formal-methods scope

Use finite transition systems before implementation refinement. Initial model: queue events with integer ticks and distinct admission sequence; schedule only at/after current time; dispatch minimum (tick, sequence). Invariants: time monotonic, pending IDs unique, no duplicate dispatch, accepted = pending union dispatched, and equal-tick FIFO. Bound event count and tick range explicitly. Enumerate all enabled transitions within those bounds; report explored states and transitions. A counterexample must contain the action sequence.

Later, model cancellation, deadlines, admission, actor lifecycle and Volucro resource accounting independently. A finite model is not a proof of a compiler, kernel, hypervisor or physical timing. Require a refinement relation and separate native execution evidence before promoting any guarantee.
