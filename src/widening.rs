//! Progressive widening tree policy.
//!
//! `DefaultLazyTreePolicy` must expand every child of a node before descending (plain UCT), which
//! is hopeless when the branching factor is large. Here a node with `v` visits may have at most
//! `max(1, floor(K * v^ALPHA))` children; the selection descends with the evaluator (e.g. UCT)
//! otherwise. Moves are expanded **in the order returned by `legals_moves`**, so a game can rank
//! its moves best-first with a heuristic and the search will widen along that ranking.
use std::marker::PhantomData;
use std::ops::{Add, Div};

use ego_tree::{NodeId, NodeMut};
use num_traits::{ToPrimitive, Zero};

use crate::aliases::{LazyMctsNode, LazyMctsTree};
use crate::mcts_node::MctsNode;
use crate::traits::{Evaluator, GameTrait, LazyTreePolicy};

/// Widening schedule: number of children allowed = max(1, floor(K * visits^ALPHA)).
pub trait WideningSchedule {
    const K: f64;
    const ALPHA: f64;
    #[inline]
    fn max_children(visits: u32) -> usize {
        ((Self::K * (visits.max(1) as f64).powf(Self::ALPHA)).floor() as usize).max(1)
    }
}

/// K = 1, ALPHA = 0.5 (a common default in the literature).
pub struct DefaultWidening;
impl WideningSchedule for DefaultWidening {
    const K: f64 = 1.0;
    const ALPHA: f64 = 0.5;
}

pub struct ProgressiveWideningTreePolicy<State, EV, A, Reward, W = DefaultWidening> {
    _p: PhantomData<(State, EV, A, Reward, W)>,
}

impl<State, EV, A, Reward, W> ProgressiveWideningTreePolicy<State, EV, A, Reward, W>
where
    State: GameTrait,
    EV: Evaluator<State, Reward, A>,
    A: Clone + Default,
    Reward: Clone + Div + ToPrimitive + Add + Zero,
    W: WideningSchedule,
{
    fn can_widen(node: &LazyMctsNode<State, Reward, A>, n_children: usize) -> bool {
        node.can_add_child() && n_children < W::max_children(node.n_visits)
    }

    pub fn select(tree: &LazyMctsTree<State, Reward, A>, turn: &State::Player, args: &EV::Args) -> NodeId {
        let mut id = tree.root().id();
        loop {
            let node = tree.get(id).unwrap();
            let n_children = node.children().count();
            if n_children == 0 || Self::can_widen(node.value(), n_children) {
                return id;
            }
            id = Self::best_child(tree, turn, id, args);
        }
    }

    /// Expands the first (best ranked) unvisited move.
    pub fn expand(mut node: NodeMut<LazyMctsNode<State, Reward, A>>, root_state: State) -> (NodeId, State) {
        let mut state = Self::update_state(root_state, &node.value().state);
        if !node.value().can_add_child() {
            return (node.id(), state);
        }
        let mv = node.value().unvisited_moves.remove(0);
        let mut historic = node.value().state.clone();
        state.do_move(&mv);
        historic.push(mv);
        let child = MctsNode {
            sum_rewards: Zero::zero(),
            n_visits: 0,
            unvisited_moves: state.legals_moves(),
            hash: state.hash(),
            state: historic,
            additional_info: Default::default(),
        };
        (node.append(child).id(), state)
    }
}

impl<State, EV, A, Reward, W> LazyTreePolicy<State, EV, A, Reward>
    for ProgressiveWideningTreePolicy<State, EV, A, Reward, W>
where
    State: GameTrait,
    EV: Evaluator<State, Reward, A>,
    A: Clone + Default,
    Reward: Clone + Div + ToPrimitive + Add + Zero,
    W: WideningSchedule,
{
    fn tree_policy(tree: &mut LazyMctsTree<State, Reward, A>, root_state: State, args: &EV::Args) -> (NodeId, State) {
        let turn = root_state.player_turn();
        let id = Self::select(tree, &turn, args);
        Self::expand(tree.get_mut(id).unwrap(), root_state)
    }

    fn best_child(tree: &LazyMctsTree<State, Reward, A>, turn: &State::Player, parent_id: NodeId, args: &EV::Args) -> NodeId {
        let parent = tree.get(parent_id).unwrap();
        let visits = parent.value().n_visits;
        parent.children().max_by_key(|c| EV::eval_child(c.value(), turn, visits, args)).unwrap().id()
    }
}

#[test]
fn widening_schedule() {
    assert_eq!(DefaultWidening::max_children(0), 1);
    assert_eq!(DefaultWidening::max_children(4), 2);
    assert_eq!(DefaultWidening::max_children(100), 10);
}
