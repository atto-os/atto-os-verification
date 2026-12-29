//! Integration: verification's BFS reachability against
//! attos-explorer's DFS exploration.
//!
//! Both walk the same directed graph under a budget of
//! `max_visited` / `max_depth` and report `truncated` when a limit
//! stops them. Traversal order differs (BFS vs DFS), so the visited
//! *sets* must agree, not the sequences.

use attos_explorer::{explore, Budget as ExplorerBudget, StateSpace};
use attos_verification::{reachable, Budget as VerificationBudget, Model};

fn build_both(edges: &[(u32, u32)], n: u32) -> (Model, StateSpace) {
    let mut model = Model::new((0..n).collect(), 0).unwrap();
    let mut space = StateSpace::new(n);
    for &(from, to) in edges {
        model.add_transition(from, to).unwrap();
        space.add_edge(from, to).unwrap();
    }
    (model, space)
}

fn sorted(mut v: Vec<u32>) -> Vec<u32> {
    v.sort_unstable();
    v
}

#[test]
fn unbounded_reachability_sets_agree() {
    let edges = [(0, 1), (0, 2), (1, 3), (2, 3), (3, 4), (1, 4)];
    let (model, space) = build_both(&edges, 5);
    let reach = reachable(&model, VerificationBudget { max_visited: 100, max_depth: 10 });
    let report = explore(&space, 0, ExplorerBudget { max_visited: 100, max_depth: 10 });
    assert_eq!(sorted(reach.reachable.clone()), sorted(report.visited));
    assert_eq!(sorted(reach.reachable), vec![0, 1, 2, 3, 4]);
    assert!(!reach.truncated);
    assert!(!report.truncated);
    assert!(report.unvisited_reachable.is_empty());
}

#[test]
fn depth_budget_truncates_both_at_the_same_frontier() {
    // Chain 0 -> 1 -> 2 -> 3: depth 1 reaches only 0 and 1 in both.
    let (model, space) = build_both(&[(0, 1), (1, 2), (2, 3)], 4);
    let reach = reachable(&model, VerificationBudget { max_visited: 100, max_depth: 1 });
    let report = explore(&space, 0, ExplorerBudget { max_visited: 100, max_depth: 1 });
    assert_eq!(sorted(reach.reachable), vec![0, 1]);
    assert_eq!(sorted(report.visited), vec![0, 1]);
    assert!(reach.truncated);
    assert!(report.truncated);
    assert_eq!(report.unvisited_reachable, vec![2, 3]);
}

#[test]
fn visit_budget_truncates_both_on_a_chain() {
    let (model, space) = build_both(&[(0, 1), (1, 2), (2, 3)], 4);
    let reach = reachable(&model, VerificationBudget { max_visited: 2, max_depth: 10 });
    let report = explore(&space, 0, ExplorerBudget { max_visited: 2, max_depth: 10 });
    assert_eq!(sorted(reach.reachable), vec![0, 1]);
    assert_eq!(sorted(report.visited), vec![0, 1]);
    assert!(reach.truncated);
    assert!(report.truncated);
}
