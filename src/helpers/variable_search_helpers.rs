use crate::{
    graph::{Graph},
    helpers::search_helpers::{SearchConfig, SearchHelpers, SearchState},
    input_parsing::SimpleEdge,
};

pub struct VariableSearchHelpers;

impl VariableSearchHelpers {
    /// Get current step edge and node patterns
    pub fn get_current_step_patterns<'b>(
        fragments: &'b Vec<(SimpleEdge, crate::input_parsing::Node)>,
        step_idx: usize,
        reverse: bool,
    ) -> (&'b SimpleEdge, &'b Option<String>) {
        let is_last_step = SearchHelpers::is_pattern_complete(step_idx, fragments.len(), reverse);
        if is_last_step {
            let node_pattern = &fragments[fragments.len() - 1].1.0;
            let edge_pattern = if reverse {
                &fragments[0].0
            } else {
                &fragments[fragments.len() - 1].0
            };
            return (edge_pattern, node_pattern);
        } else {
            let edge_pattern = &fragments[step_idx].0;
            let node_pattern = if reverse {
                &fragments[step_idx - 1].1.0
            } else {
                &fragments[step_idx].1.0
            };
            return (edge_pattern, node_pattern);
        };
    }

    /// Check if this is the final pattern step
    pub fn is_final_pattern_step(search_state_pattern_idx: usize, config: &SearchConfig) -> bool {
        let pattern_length = config.pattern.pattern_fragments.len();
        SearchHelpers::is_pattern_complete(search_state_pattern_idx, pattern_length, config.reverse)
    }

      /// Create initial state for complex pattern processing
    pub fn create_initial_complex_state(
        search_state: &SearchState,
        fragments: &Vec<(SimpleEdge, crate::input_parsing::Node)>,
        reverse: bool,
    ) -> SearchState {
        let initial_pattern_step = if reverse { fragments.len() - 1 } else { 0 };
        SearchState {

            current: search_state.current,
            path: search_state.path.clone(),
            seen: search_state.seen.clone(),
            pattern_step_idx: initial_pattern_step,
        }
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

    /// Find neighbors that match the pattern criteria
    pub fn find_variable_neighbors<'a>(
        graph: &'a Graph,
        current: usize,
        seen: &'a std::collections::HashSet<usize>,
        simple_edge: &'a SimpleEdge,
        reverse: bool,
    ) -> impl Iterator<Item = usize> + 'a {
        let edges = SearchHelpers::get_edges(graph, current, reverse);

        let iter = edges.iter().filter_map(move |&edge_id| {
            let edge = graph.get_edge_by_id(edge_id);
            let neighbor = SearchHelpers::get_neighbor(edge, reverse);

            if !seen.contains(&neighbor) && SearchHelpers::edge_matches_pattern(edge, simple_edge) {
                Some(neighbor)
            } else {
                None
            }
        });
        iter
    }

    pub fn get_completed_path(base_path: &[usize], neighbor: usize) -> Vec<usize> {
        let mut new_path = Vec::new();
        new_path.extend_from_slice(base_path);
        new_path.push(neighbor);
        new_path
    }

    /// Analyze complex pattern state and calculate progression
    pub fn get_complex_pattern_params<'a>(
        current_state: &SearchState,
        fragments: &'a Vec<(SimpleEdge, crate::input_parsing::Node)>,
        repetitions: &crate::input_parsing::Repetions,
        reps: usize,
        config: &SearchConfig,
    ) -> ComplexPatternParams<'a> {
        let is_last_step: bool = SearchHelpers::is_pattern_complete(
            current_state.pattern_step_idx,
            fragments.len(),
            config.reverse,
        );

        
        let (edge_pattern, node_pattern) = Self::get_current_step_patterns(
            fragments,
            current_state.pattern_step_idx,
            config.reverse,
        );
        let (new_rep, new_pattern_step_idx) = Self::calculate_complex_step_progression(
            reps,
            is_last_step,
            current_state.pattern_step_idx,
            fragments.len(),
            config.reverse,
        );
        
        let could_complete_pattern = is_last_step && (new_rep >= repetitions.min_count as usize);


       
        ComplexPatternParams {
            is_last_step,
            edge_pattern,
            node_pattern,
            could_complete_pattern,
            new_rep,
            new_pattern_step_idx,
        }
    }
       
}

/// Analysis result for complex pattern processing
pub struct ComplexPatternParams<'a> {
    pub is_last_step: bool,
    pub edge_pattern: &'a SimpleEdge,
    pub node_pattern: &'a Option<String>,
    pub could_complete_pattern: bool,
    pub new_rep: usize,
    pub new_pattern_step_idx: usize,
}
