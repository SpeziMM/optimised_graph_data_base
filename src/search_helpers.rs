use crate::graph::{Edge, Graph};
use crate::input_parsing::{SimpleEdge};
use std::collections::HashSet;

#[derive(Debug, Clone)]
pub struct SearchState {
    pub current: usize,
    pub path: Vec<usize>,
    pub seen: HashSet<usize>,
    pub pattern_step_idx: usize,
}

#[derive(Debug, Clone)]
pub struct VariablePathState {
    pub current: usize,
    pub path: Vec<usize>,
    pub seen: HashSet<usize>,
}

/// Configuration for search operations
#[derive(Clone)]
pub struct SearchConfig<'a> {
    pub pattern: &'a crate::input_parsing::Pattern,
    pub reverse: bool,
    pub end_node_label: &'a Option<String>,
}

impl SearchState {
    pub fn new(current: usize, pattern_step_idx: usize) -> Self {
        let mut seen = HashSet::new();
        seen.insert(current);
        SearchState {
            current,
            path: vec![current],
            seen,
            pattern_step_idx,
        }
    }

    pub fn create_initial(start_id: usize, pattern_length: usize, reverse: bool) -> Self {
        let pattern_step_idx = if reverse { pattern_length - 1 } else { 0 };
        Self::new(start_id, pattern_step_idx)
    }

    pub fn extend(&self, neighbor: usize, new_pattern_step_idx: usize) -> Self {
        let mut new_path = self.path.clone();
        new_path.push(neighbor);
        
        let mut new_seen = self.seen.clone();
        new_seen.insert(neighbor);
        
        SearchState {
            current: neighbor,
            path: new_path,
            seen: new_seen,
            pattern_step_idx: new_pattern_step_idx,
        }
    }
}

impl VariablePathState {
    pub fn new(current: usize, path: Vec<usize>, seen: HashSet<usize>) -> Self {
        VariablePathState { current, path, seen }
    }

    pub fn from_search_state(search_state: &SearchState) -> Self {
        VariablePathState {
            current: search_state.current,
            path: search_state.path.clone(),
            seen: search_state.seen.clone(),
        }
    }

    pub fn extend(&self, neighbor: usize) -> Self {
        let mut new_path = self.path.clone();
        new_path.push(neighbor);
        
        let mut new_seen = self.seen.clone();
        new_seen.insert(neighbor);
        
        VariablePathState::new(neighbor, new_path, new_seen)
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

    pub fn get_edges<'a>(graph: &'a Graph, node_id: usize, reverse: bool) -> &'a Vec<usize> {
        if reverse {
            graph.get_incoming_edges(node_id)
        } else {
            graph.get_outgoing_edges(node_id)
        }
    }

    pub fn get_neighbor(edge: &Edge, reverse: bool) -> usize {
        if reverse { edge.start } else { edge.end }
    }

    pub fn edge_matches_pattern(edge: &Edge, simple_edge: &SimpleEdge) -> bool {
        simple_edge.0.as_ref().map_or(true, |l| l == &edge.label)
    }

    pub fn node_matches_pattern(graph: &Graph, neighbor: usize, node_pattern: &Option<String>) -> bool {
        node_pattern.as_ref()
            .map_or(true, |label| graph.node_has_label(neighbor, label))
    }

    /// Find neighbors that match the pattern criteria
    pub fn find_matching_neighbors(
        graph: &Graph,
        search_state: &SearchState,
        simple_edge: &SimpleEdge,
        node_pattern: &Option<String>,
        reverse: bool,
    ) -> Vec<usize> {
        let edges = Self::get_edges(graph, search_state.current, reverse);
        let mut neighbors = Vec::new();

        for &edge_id in edges {
            let edge = graph.get_edge_by_id(edge_id);
            let neighbor = Self::get_neighbor(edge, reverse);

            if !search_state.seen.contains(&neighbor)
                && Self::edge_matches_pattern(edge, simple_edge)
                && Self::node_matches_pattern(graph, neighbor, node_pattern)
            {
                neighbors.push(neighbor);
            }
        }
        neighbors
    }

    /// Create an extended search state (reusable helper)
    pub fn create_extended_search_state(
        base_state: &SearchState,
        neighbor: usize,
        new_pattern_step_idx: usize,
    ) -> SearchState {
        let mut new_path = base_state.path.clone();
        new_path.push(neighbor);
        
        let mut new_seen = base_state.seen.clone();
        new_seen.insert(neighbor);
        
        SearchState {
            current: neighbor,
            path: new_path,
            seen: new_seen,
            pattern_step_idx: new_pattern_step_idx,
        }
    }

    /// Get current step edge and node patterns
    pub fn get_current_step_patterns<'b>(
        fragments: &'b Vec<(SimpleEdge, crate::input_parsing::Node)>,
        step_idx: usize,
        end_node_pattern: &'b Option<String>,
        reverse: bool,
    ) -> (&'b SimpleEdge, &'b Option<String>) {
        let edge_pattern = &fragments[step_idx].0;
        let node_pattern = if reverse {
            if step_idx == 0 {
                end_node_pattern
            } else {
                &fragments[step_idx - 1].1.0
            }
        } else {
            &fragments[step_idx].1.0
        };
        
        (edge_pattern, node_pattern)
    }

    /// Get the first node pattern in fragments (reusable helper)
    pub fn get_first_node_pattern<'b>(
        fragments: &'b Vec<(SimpleEdge, crate::input_parsing::Node)>,
        reverse: bool,
    ) -> &'b Option<String> {
        let pattern_node_idx = if reverse {
            fragments.len() - 1
        } else {
            0
        };
        &fragments[pattern_node_idx].1.0
    }

     /// Check if variable path can be extended
    pub fn can_extend_variable_path(
        new_rep: usize,
        repetitions: &crate::input_parsing::Repetions,
    ) -> bool {
        !repetitions.is_upper_bounded() || new_rep < repetitions.max_count as usize
    }
}
