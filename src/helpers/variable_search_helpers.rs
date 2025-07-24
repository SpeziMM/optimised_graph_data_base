use crate::{
    helpers::search_helpers::{SearchConfig, SearchHelpers, SearchState},
    input_parsing::SimpleEdge,
};

pub struct VariableSearchHelpers;

impl VariableSearchHelpers {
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

    /// Check if this is the final pattern step
    pub fn is_final_pattern_step(search_state_pattern_idx: usize, config: &SearchConfig) -> bool {
        let pattern_length = config.pattern.pattern_fragments.len();
        SearchHelpers::is_pattern_complete(search_state_pattern_idx, pattern_length, config.reverse)
    }

    /// Get the first node pattern in fragments
    pub fn get_first_node_pattern<'b>(
        fragments: &'b Vec<(SimpleEdge, crate::input_parsing::Node)>,
        reverse: bool,
    ) -> &'b Option<String> {
        let pattern_node_idx = if reverse { fragments.len() - 1 } else { 0 };
        &fragments[pattern_node_idx].1.0
    }

    /// Create an extended search state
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

    /// Check if variable path can be extended
    pub fn can_extend_variable_path(
        new_rep: usize,
        repetitions: &crate::input_parsing::Repetions,
    ) -> bool {
        !repetitions.is_upper_bounded() || new_rep < repetitions.max_count as usize
    }

    pub fn calculate_complex_step_progression(
        current_reps: usize,
        is_last_step: bool,
        current_step_idx: usize,
        fragments_len: usize,
        reverse: bool,
    ) -> (usize, usize) {
        if is_last_step {
            let new_rep = current_reps + 1;
            let reset_step_idx = if reverse { fragments_len - 1 } else { 0 };
            (new_rep, reset_step_idx)
        } else {
            let new_step_idx = SearchHelpers::update_pattern_step(current_step_idx, reverse);
            (current_reps, new_step_idx)
        }
    }

    /// Common pattern validation (used by both DFS and BFS)
    pub fn validate_pattern_completion(
        graph: &crate::graph::Graph,
        neighbor: usize,
        current_reps: usize,
        node_pattern: &Option<String>,
        repetitions: &crate::input_parsing::Repetions,
    ) -> bool {
        // Check node pattern first
        if !SearchHelpers::node_matches_pattern(graph, neighbor, node_pattern) {
            return false;
        }

        // Check minimum repetitions
        current_reps >= repetitions.min_count as usize
    }

    /// Common path creation logic (used by both DFS and BFS)
    pub fn create_completed_path(base_path: &[usize], neighbor: usize) -> Vec<usize> {
        let mut new_path = Vec::new();
        new_path.extend_from_slice(base_path);
        new_path.push(neighbor);
        new_path
    }

    /// Generic extension validation
    pub fn should_extend_path(
        current_len: usize,
        repetitions: &crate::input_parsing::Repetions,
    ) -> bool {
        Self::can_extend_variable_path(current_len, repetitions)
    }

}
