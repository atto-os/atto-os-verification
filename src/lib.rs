//! attos-verification: bounded model helpers.
//!
//! A `Model` is a finite state transition system: named states,
//! labelled transitions, one initial state. Helpers validate the
//! model itself (fail-closed), compute the reachable set under a
//! budget, and check invariants by BFS — returning the shortest
//! counterexample path when the invariant fails.
#![forbid(unsafe_code)]

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelError {
    /// No states declared.
    NoStates,
    /// A state id was declared twice.
    DuplicateState(u32),
    /// A transition or the initial state references an unknown id.
    UnknownState(u32),
    /// The same transition was added twice.
    DuplicateTransition,
    /// A transition from a state to itself (no self-loops allowed).
    SelfLoop,
}

/// A finite transition system.
#[derive(Debug, Clone)]
pub struct Model {
    initial: u32,
    states: Vec<u32>,
    transitions: Vec<(u32, u32)>,
}

impl Model {
    /// Create a model over `states` with the given initial state.
    /// Fails closed on empty state sets or unknown initial state.
    pub fn new(states: Vec<u32>, initial: u32) -> Result<Self, ModelError> {
        if states.is_empty() {
            return Err(ModelError::NoStates);
        }
        for (i, s) in states.iter().enumerate() {
            for t in &states[i + 1..] {
                if s == t {
                    return Err(ModelError::DuplicateState(*s));
                }
            }
        }
        if !states.contains(&initial) {
            return Err(ModelError::UnknownState(initial));
        }
        Ok(Model { initial, states, transitions: Vec::new() })
    }

    pub fn initial(&self) -> u32 {
        self.initial
    }

    pub fn states(&self) -> &[u32] {
        &self.states
    }

    pub fn transitions(&self) -> &[(u32, u32)] {
        &self.transitions
    }

    /// Add a transition `from -> to`. Fails closed on unknown
    /// endpoints, self-loops, and duplicates.
    pub fn add_transition(&mut self, from: u32, to: u32) -> Result<(), ModelError> {
        if !self.states.contains(&from) || !self.states.contains(&to) {
            return Err(ModelError::UnknownState(from.max(to)));
        }
        if from == to {
            return Err(ModelError::SelfLoop);
        }
        if self.transitions.contains(&(from, to)) {
            return Err(ModelError::DuplicateTransition);
        }
        self.transitions.push((from, to));
        Ok(())
    }

    pub fn successors(&self, s: u32) -> Vec<u32> {
        self.transitions.iter().filter(|(f, _)| *f == s).map(|(_, t)| *t).collect()
    }
}

/// Reachability budget: cap on visited states and depth.
#[derive(Debug, Clone, Copy)]
pub struct Budget {
    pub max_visited: usize,
    pub max_depth: u32,
}

/// Result of a BFS reachability check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReachResult {
    pub reachable: Vec<u32>,
    /// True when a budget limit actually stopped exploration.
    pub truncated: bool,
}

/// BFS over the model from the initial state under a budget.
pub fn reachable(model: &Model, budget: Budget) -> ReachResult {
    let mut seen: Vec<u32> = vec![model.initial];
    let mut frontier: Vec<(u32, u32)> = vec![(model.initial, 0)];
    let mut truncated = false;
    let mut head = 0usize;
    while head < frontier.len() {
        let (s, d) = frontier[head];
        head += 1;
        if d >= budget.max_depth {
            if !model.successors(s).is_empty() {
                truncated = true;
            }
            continue;
        }
        for t in model.successors(s) {
            if seen.len() >= budget.max_visited {
                truncated = true;
                continue;
            }
            if !seen.contains(&t) {
                seen.push(t);
                frontier.push((t, d + 1));
            }
        }
    }
    seen.sort_unstable();
    ReachResult { reachable: seen, truncated }
}

/// Outcome of an invariant check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CheckResult {
    /// Invariant holds on every reachable state.
    Holds,
    /// Shortest path (as state ids, initial first) that violates it.
    Counterexample(Vec<u32>),
}

/// BFS invariant check: does `p` hold in every reachable state?
/// Returns the shortest counterexample path when it fails.
pub fn check_invariant(model: &Model, p: impl Fn(u32) -> bool) -> CheckResult {
    let mut parent: Vec<(u32, Option<u32>)> = vec![(model.initial, None)];
    let mut head = 0usize;
    while head < parent.len() {
        let (s, _) = parent[head];
        head += 1;
        for t in model.successors(s) {
            if parent.iter().any(|(x, _)| *x == t) {
                continue;
            }
            parent.push((t, Some(s)));
            if !p(t) {
                // Reconstruct path t <- s <- ... <- initial.
                let mut path = vec![t];
                let mut cur = Some(s);
                while let Some(c) = cur {
                    path.push(c);
                    cur = parent.iter().find(|(x, _)| *x == c).map(|(_, pp)| *pp).unwrap();
                }
                path.reverse();
                return CheckResult::Counterexample(path);
            }
        }
    }
    CheckResult::Holds
}

#[cfg(test)]
mod tests {
    use super::*;

    fn chain_model() -> Model {
        let mut m = Model::new(vec![0, 1, 2, 3], 0).unwrap();
        m.add_transition(0, 1).unwrap();
        m.add_transition(1, 2).unwrap();
        m.add_transition(2, 3).unwrap();
        m
    }

    #[test]
    fn model_validation_fails_closed() {
        assert_eq!(Model::new(vec![], 0).err(), Some(ModelError::NoStates));
        assert_eq!(Model::new(vec![0, 0], 0).err(), Some(ModelError::DuplicateState(0)));
        assert_eq!(Model::new(vec![0, 1], 5).err(), Some(ModelError::UnknownState(5)));
        let mut m = chain_model();
        assert_eq!(m.add_transition(9, 0), Err(ModelError::UnknownState(9)));
        assert_eq!(m.add_transition(0, 0), Err(ModelError::SelfLoop));
        assert_eq!(m.add_transition(0, 1), Err(ModelError::DuplicateTransition));
    }

    #[test]
    fn reachable_is_complete_without_budget_pressure() {
        let r = reachable(&chain_model(), Budget { max_visited: 64, max_depth: 16 });
        assert_eq!(r.reachable, vec![0, 1, 2, 3]);
        assert!(!r.truncated);
    }

    #[test]
    fn budget_truncates_and_reports() {
        let r = reachable(&chain_model(), Budget { max_visited: 2, max_depth: 16 });
        assert!(r.truncated);
        assert_eq!(r.reachable, vec![0, 1]);
        let r = reachable(&chain_model(), Budget { max_visited: 64, max_depth: 1 });
        assert!(r.truncated);
        assert_eq!(r.reachable, vec![0, 1]);
    }
}

#[cfg(test)]
mod tests2 {
    use super::*;

    fn chain_model() -> Model {
        let mut m = Model::new(vec![0, 1, 2, 3], 0).unwrap();
        m.add_transition(0, 1).unwrap();
        m.add_transition(1, 2).unwrap();
        m.add_transition(2, 3).unwrap();
        m
    }

    #[test]
    fn invariant_holds_on_all_reachable_states() {
        assert_eq!(check_invariant(&chain_model(), |_| true), CheckResult::Holds);
    }

    #[test]
    fn counterexample_is_the_shortest_violating_path() {
        let r = check_invariant(&chain_model(), |s| s != 2);
        assert_eq!(r, CheckResult::Counterexample(vec![0, 1, 2]));
    }

    #[test]
    fn unreachable_states_do_not_trigger_the_invariant() {
        // State 3 is reachable here; build a model where a bad state is not.
        let mut m = Model::new(vec![0, 1, 2, 9], 0).unwrap();
        m.add_transition(0, 1).unwrap();
        m.add_transition(1, 2).unwrap();
        let r = check_invariant(&m, |s| s != 9);
        assert_eq!(r, CheckResult::Holds);
    }
}
