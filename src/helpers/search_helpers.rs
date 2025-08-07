use std::collections::VecDeque;

use crate::graph::{Edge, Graph};
use crate::parsing::input_parsing::{EdgePattern, Pattern, SimpleEdge};
use crate::search::optimized_seen::CompactVisited;
use rustc_hash::FxHashSet;

///Enum storing the possible search algorithms
#[derive(Debug, Clone, PartialEq)]
pub enum SearchAlgorithm {
    DFS,
    BFS,
}

///Enum storing the possible results of a search
#[derive(Debug, Clone)]
pub enum SearchResult {
    Match(bool),
    NodesWithLength(Vec<(usize, usize)>), //(node, length),
    Nodes(Vec<usize>),
}

///Struct storing the data needed in a state during a simple search
#[derive(Debug, Clone)]
pub struct SimpleSearchState {
    pub current: usize,
    pub layer: usize,
    pub seen_on_path: FxHashSet<usize>,
}

impl SimpleSearchState {
    pub fn new(current: usize) -> Self {
        let mut seen = FxHashSet::default();
        seen.insert(current);
        SimpleSearchState {
            current: current,
            layer: 0,
            seen_on_path: seen,
        }
    }

    pub fn extend(&self, neighbor: usize) -> Self {
        let mut new_seen = self.seen_on_path.clone();
        new_seen.insert(neighbor);

        SimpleSearchState {
            current: neighbor,
            layer: self.layer + 1,
            seen_on_path: new_seen,
        }
    }
}

///Struct storing the data needed in a state during the search
#[derive(Debug, Clone)]
pub struct SearchState {
    pub current: usize,
    pub length: usize,
    pub seen: CompactVisited,
    pub pattern_step_idx: usize,
}

#[derive(Debug, Clone)]
pub struct VariablePathState {
    pub current: usize,
    pub length: usize,
    pub seen: CompactVisited,
}

impl VariablePathState {
    pub fn new(current: usize, length: usize, seen: CompactVisited) -> Self {
        VariablePathState {
            current,
            length,
            seen,
        }
    }

    pub fn from_search_state(search_state: &SearchState) -> Self {
        VariablePathState {
            current: search_state.current,
            length: search_state.length,
            seen: search_state.seen.clone(),
        }
    }

    pub fn extend(&self, neighbor: usize) -> Self {
        let new_seen = self.seen.with_node_set(neighbor);
        VariablePathState::new(neighbor, self.length + 1, new_seen)
    }
}

pub struct PauseState<'a> {
    pub variable_states: VecDeque<(VariablePathState, usize)>,
    pub edge_pattern: SimpleEdge,
    pub repetitions: &'a crate::input_parsing::Repetions,
    pub end_node_label: Option<usize>,
    pub search_state: SearchState,
}

pub struct ComplexPauseState<'a> {
    pub variable_states: VecDeque<(SearchState, usize)>,
    pub fragments: &'a [(crate::input_parsing::SimpleEdge, crate::input_parsing::Node)],
    pub repetitions: &'a crate::input_parsing::Repetions,
    pub end_node_label: Option<usize>,
    pub search_state: SearchState,
}

/// Configuration for search operations
#[derive(Clone)]
pub struct SearchConfig<'a> {
    pub pattern: &'a crate::input_parsing::Pattern,
    pub reverse: bool,
    pub single_match: bool,
    pub end_node_label: Option<usize>,
    pub algorithm: SearchAlgorithm,
}

impl SearchState {
    pub fn new(current: usize, pattern_step_idx: usize, num_nodes: usize) -> Self {
        let mut seen = CompactVisited::new(num_nodes);
        seen.set(current);
        SearchState {
            current,
            length: 0,
            seen,
            pattern_step_idx,
        }
    }

    pub fn create_initial(
        start_id: usize,
        pattern_length: usize,
        reverse: bool,
        num_nodes: usize,
    ) -> Self {
        let pattern_step_idx = if reverse { pattern_length - 1 } else { 0 };
        Self::new(start_id, pattern_step_idx, num_nodes)
    }

    pub fn extend(&self, neighbor: usize, new_pattern_step_idx: usize) -> Self {
        let new_seen = self.seen.with_node_set(neighbor);

        SearchState {
            current: neighbor,
            length: self.length + 1,
            seen: new_seen,
            pattern_step_idx: new_pattern_step_idx,
        }
    }
}

/// Helper functions for pattern matching and graph operations
pub struct SearchHelpers;

impl SearchHelpers {
    pub fn is_pattern_complete(step_idx: usize, pattern_length: usize, reverse: bool) -> bool {
        if reverse {
            step_idx == 0
        } else {
            step_idx >= pattern_length - 1
        }
    }

    pub fn update_pattern_step(step_idx: usize, reverse: bool) -> usize {
        if reverse { step_idx - 1 } else { step_idx + 1 }
    }

    pub fn get_neighbor(edge: &Edge, reverse: bool) -> usize {
        if reverse { edge.start } else { edge.end }
    }

    pub fn get_edges(graph: &Graph, node_id: usize, reverse: bool) -> &[usize] {
        if reverse {
            graph.get_incoming_edges(node_id)
        } else {
            graph.get_outgoing_edges(node_id)
        }
    }

    pub fn edge_matches_pattern(edge: &Edge, simple_edge: SimpleEdge) -> bool {
        simple_edge.0.is_none_or(|l| l == edge.label)
    }

    pub fn node_matches_pattern(
        graph: &Graph,
        neighbor: usize,
        node_pattern: Option<usize>,
    ) -> bool {
        node_pattern.is_none_or(|label| graph.node_has_label(neighbor, label))
    }

    pub fn get_end_node_label(
        pattern_fragments: &[(EdgePattern, crate::input_parsing::Node)],
        pattern_step_idx: usize,
        config: &SearchConfig,
    ) -> Option<usize> {
        if config.reverse {
            if pattern_step_idx == 0 {
                config.end_node_label
            } else {
                pattern_fragments[pattern_step_idx - 1].1.0
            }
        } else {
            pattern_fragments[pattern_step_idx].1.0
        }
    }

    pub fn is_valid_neighbor(
        neighbor: usize,
        edge: &Edge,
        seen: &CompactVisited,
        simple_edge: SimpleEdge,
        node_pattern: Option<usize>,
        graph: &Graph,
    ) -> bool {
        !seen.contains(neighbor)
            && Self::edge_matches_pattern(edge, simple_edge)
            && Self::node_matches_pattern(graph, neighbor, node_pattern)
    }

    /// Find neighbors that match the pattern criteria
    pub fn find_matching_neighbors(
        graph: &Graph,
        search_state: &SearchState,
        simple_edge: SimpleEdge,
        node_pattern: Option<usize>,
        reverse: bool,
    ) -> Vec<usize> {
        let edges = Self::get_edges(graph, search_state.current, reverse);
        let mut neighbors = Vec::new();

        for &edge_id in edges {
            let edge = graph.get_edge_by_id(edge_id);
            let neighbor = Self::get_neighbor(edge, reverse);

            if Self::is_valid_neighbor(
                neighbor,
                edge,
                &search_state.seen,
                simple_edge,
                node_pattern,
                graph,
            ) {
                neighbors.push(neighbor);
            }
        }
        neighbors
    }

    /// Checks if a pattern contains an edge_pattern, that has a variable length
    pub fn pattern_contains_variable_length(pattern: &Pattern) -> bool {
        for (edge_pattern, _) in &pattern.pattern_fragments {
            if let EdgePattern::Simple(_) = edge_pattern {
            } else {
                return true;
            }
        }
        return false;
    }
}
