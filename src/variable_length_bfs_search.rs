use std::collections::VecDeque;

use crate::graph::Graph;
use crate::helpers::search_helpers::{SearchConfig, SearchHelpers, SearchState, VariablePathState};
use crate::helpers::variable_search_helpers::VariableSearchHelpers;
use crate::input_parsing::SimpleEdge;

/// Variable length pattern processing functionality
pub struct VariableLengthBFSSearch<'a> {
    graph: &'a Graph,
    search_queue: &'a mut VecDeque<SearchState>,
}

impl<'a> VariableLengthBFSSearch<'a> {
    pub fn new(graph: &'a Graph, search_queue: &'a mut VecDeque<SearchState>) -> Self {
        Self {
            graph,
            search_queue: search_queue,
        }
    }

    /// Process variable length simple edge pattern
    pub fn process_variable_pattern(
        &mut self,
        simple_edge: &SimpleEdge,
        repetitions: &crate::input_parsing::Repetions,
        node_pattern: &Option<String>,
        search_state: &SearchState,
        config: &SearchConfig,
        result: &mut Vec<Vec<usize>>,
    ) {
        let mut variable_queue = VecDeque::new();
        variable_queue.push_back(VariablePathState::from_search_state(search_state));

        while let Some(path_state) = variable_queue.pop_front() {
            self.process_variable_path_state(
                &path_state,
                simple_edge,
                repetitions,
                node_pattern,
                search_state.pattern_step_idx,
                config,
                result,
                &mut variable_queue,
            )
        }
    }

    /// Process a single variable path state
    fn process_variable_path_state(
        &mut self,
        path_state: &VariablePathState,
        simple_edge: &SimpleEdge,
        repetitions: &crate::input_parsing::Repetions,
        node_pattern: &Option<String>,
        search_state_pattern_idx: usize,
        config: &SearchConfig,
        result: &mut Vec<Vec<usize>>,
        variable_queue: &mut VecDeque<VariablePathState>,
    ) {
        let edges =
            SearchHelpers::get_edges(self.graph, path_state.current, config.reverse).clone();

        for edge_id in edges {
            let edge = self.graph.get_edge_by_id(edge_id);
            let neighbor = SearchHelpers::get_neighbor(edge, config.reverse);

            if self.is_valid_variable_neighbor(path_state, neighbor, edge, simple_edge) {
                self.try_complete_variable_pattern(
                    path_state,
                    neighbor,
                    node_pattern,
                    repetitions,
                    search_state_pattern_idx,
                    config,
                    result,
                );

                self.try_extend_path(
                    path_state.path.len(),
                    repetitions,
                    || path_state.extend(neighbor),
                    variable_queue,
                );
            }
        }
    }

    /// Check if a neighbor is valid for variable pattern processing
    fn is_valid_variable_neighbor(
        &self,
        path_state: &VariablePathState,
        neighbor: usize,
        edge: &crate::graph::Edge,
        simple_edge: &SimpleEdge,
    ) -> bool {
        !path_state.seen.contains(&neighbor)
            && SearchHelpers::edge_matches_pattern(edge, simple_edge)
    }

    /// Try to complete pattern with unified logic (BFS version)
    fn try_complete_pattern(
        &mut self,
        current_state: &SearchState,
        neighbor: usize,
        current_reps: usize,
        node_pattern: &Option<String>,
        repetitions: &crate::input_parsing::Repetions,
        search_state_pattern_idx: usize,
        config: &SearchConfig,
        result: &mut Vec<Vec<usize>>,
    ) {
        // Use common validation
        if !VariableSearchHelpers::validate_pattern_completion(
            self.graph,
            neighbor,
            current_reps,
            node_pattern,
            repetitions,
        ) {
            return;
        }

        // If this is the final pattern step, complete the search
        if VariableSearchHelpers::is_final_pattern_step(search_state_pattern_idx, config) {
            let completed_path =
                VariableSearchHelpers::create_completed_path(&current_state.path, neighbor);
            result.push(completed_path);
        } else {
            // Add to main search queue for next pattern step
            self.add_to_main_search_queue(
                current_state,
                neighbor,
                search_state_pattern_idx,
                config,
            );
        }
    }

    /// Try to complete the variable pattern with the current neighbor
    fn try_complete_variable_pattern(
        &mut self,
        path_state: &VariablePathState,
        neighbor: usize,
        node_pattern: &Option<String>,
        repetitions: &crate::input_parsing::Repetions,
        search_state_pattern_idx: usize,
        config: &SearchConfig,
        result: &mut Vec<Vec<usize>>,
    ) {
        let tmp_search_state = SearchState {
            current: path_state.current,
            path: path_state.path.clone(),
            seen: path_state.seen.clone(),
            pattern_step_idx: search_state_pattern_idx,
        };

        self.try_complete_pattern(
            &tmp_search_state,
            neighbor,
            path_state.path.len(),
            node_pattern,
            repetitions,
            search_state_pattern_idx,
            config,
            result,
        )
    }

    /// Try to extend path if within bounds (unified extension method for BFS)
    fn try_extend_path<T>(
        &self,
        current_len: usize,
        repetitions: &crate::input_parsing::Repetions,
        state_creator: impl FnOnce() -> T,
        queue: &mut VecDeque<T>,
    ) {
        if VariableSearchHelpers::should_extend_path(current_len, repetitions) {
            let extended_state = state_creator();
            queue.push_back(extended_state);
        }
    }

    /// Process variable length complex pattern
    pub fn process_complex_pattern(
        &mut self,
        fragments: &Vec<(SimpleEdge, crate::input_parsing::Node)>,
        repetitions: &crate::input_parsing::Repetions,
        node_pattern: &Option<String>,
        search_state: &SearchState,
        config: &SearchConfig,
        result: &mut Vec<Vec<usize>>,
    ) {
        let mut variable_queue = VecDeque::new();
        let initial_state =
            self.create_initial_complex_state(search_state, fragments, config.reverse);
        variable_queue.push_back((initial_state, 0)); // (state, repetition_count)

        while let Some((variable_search_state, reps)) = variable_queue.pop_front() {
            self.process_complex_state(
                &variable_search_state,
                reps,
                fragments,
                repetitions,
                node_pattern,
                search_state.pattern_step_idx,
                config,
                result,
                &mut variable_queue,
            )
        }
    }

    /// Create initial state for complex pattern processing
    fn create_initial_complex_state(
        &self,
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

    /// Process a single complex pattern state
    fn process_complex_state(
        &mut self,
        variable_search_state: &SearchState,
        reps: usize,
        fragments: &Vec<(SimpleEdge, crate::input_parsing::Node)>,
        repetitions: &crate::input_parsing::Repetions,
        node_pattern: &Option<String>,
        search_state_pattern_idx: usize,
        config: &SearchConfig,
        result: &mut Vec<Vec<usize>>,
        variable_queue: &mut VecDeque<(SearchState, usize)>,
    ) {
        let (neighbors, is_last_step) = self.get_complex_pattern_neighbors(
            variable_search_state,
            fragments,
            node_pattern,
            config.reverse,
        );

        for neighbor in neighbors {
            self.process_complex_neighbor(
                neighbor,
                variable_search_state,
                reps,
                is_last_step,
                fragments,
                repetitions,
                node_pattern,
                search_state_pattern_idx,
                config,
                result,
                variable_queue,
            );
        }
    }

    /// Process a single neighbor in complex pattern
    fn process_complex_neighbor(
        &mut self,
        neighbor: usize,
        variable_search_state: &SearchState,
        reps: usize,
        is_last_step: bool,
        fragments: &Vec<(SimpleEdge, crate::input_parsing::Node)>,
        repetitions: &crate::input_parsing::Repetions,
        node_pattern: &Option<String>,
        search_state_pattern_idx: usize,
        config: &SearchConfig,
        result: &mut Vec<Vec<usize>>,
        variable_queue: &mut VecDeque<(SearchState, usize)>,
    ) -> bool {
        let (new_rep, new_pattern_step_idx) =
            VariableSearchHelpers::calculate_complex_step_progression(
                reps,
                is_last_step,
                variable_search_state.pattern_step_idx,
                fragments.len(),
                config.reverse,
            );

        if is_last_step {
            self.try_complete_complex_repetition(
                variable_search_state,
                neighbor,
                new_rep,
                repetitions,
                node_pattern,
                search_state_pattern_idx,
                config,
                result,
            )
        }

        self.try_extend_path(
            new_rep,
            repetitions,
            || {
                let new_search_state = VariableSearchHelpers::create_extended_search_state(
                    variable_search_state,
                    neighbor,
                    new_pattern_step_idx,
                );
                (new_search_state, new_rep)
            },
            variable_queue,
        );

        false
    }

    /// Calculate step progression for complex patterns

    /// Try to complete complex repetition
    fn try_complete_complex_repetition(
        &mut self,
        variable_search_state: &SearchState,
        neighbor: usize,
        new_rep: usize,
        repetitions: &crate::input_parsing::Repetions,
        node_pattern: &Option<String>,
        search_state_pattern_idx: usize,
        config: &SearchConfig,
        result: &mut Vec<Vec<usize>>,
    ) {
        self.try_complete_pattern(
            variable_search_state,
            neighbor,
            new_rep,
            node_pattern,
            repetitions,
            search_state_pattern_idx,
            config,
            result,
        )
    }

    /// Add complex pattern result to main search queue
    fn add_to_main_search_queue(
        &mut self,
        variable_search_state: &SearchState,
        neighbor: usize,
        original_search_pattern_idx: usize,
        config: &SearchConfig,
    ) {
        let next_overall_step =
            SearchHelpers::update_pattern_step(original_search_pattern_idx, config.reverse);

        let new_state = VariableSearchHelpers::create_extended_search_state(
            variable_search_state,
            neighbor,
            next_overall_step,
        );

        self.search_queue.push_back(new_state);
    }

    /// Get neighbors for complex pattern processing
    fn get_complex_pattern_neighbors(
        &self,
        variable_search_state: &SearchState,
        fragments: &Vec<(SimpleEdge, crate::input_parsing::Node)>,
        end_node_pattern: &Option<String>,
        reverse: bool,
    ) -> (Vec<usize>, bool) {
        let step_idx = variable_search_state.pattern_step_idx;
        let is_last_step = SearchHelpers::is_pattern_complete(step_idx, fragments.len(), reverse);

        let (edge_pattern, node_pattern) = VariableSearchHelpers::get_current_step_patterns(
            fragments,
            step_idx,
            end_node_pattern,
            reverse,
        );

        let mut neighbors: Vec<usize> = Vec::new();

        if is_last_step {
            self.add_end_step_neighbors(
                &mut neighbors,
                variable_search_state,
                edge_pattern,
                fragments,
                reverse,
            );
        } else {
            neighbors = SearchHelpers::find_matching_neighbors(
                self.graph,
                variable_search_state,
                edge_pattern,
                node_pattern,
                reverse,
            );
        }

        (neighbors, is_last_step)
    }

    /// Add neighbors for end step processing
    fn add_end_step_neighbors(
        &self,
        neighbors: &mut Vec<usize>,
        variable_search_state: &SearchState,
        edge_pattern: &SimpleEdge,
        fragments: &Vec<(SimpleEdge, crate::input_parsing::Node)>,
        reverse: bool,
    ) {
        let first_node_pattern = VariableSearchHelpers::get_first_node_pattern(fragments, reverse);
        let extra_neighbors = SearchHelpers::find_matching_neighbors(
            self.graph,
            variable_search_state,
            edge_pattern,
            first_node_pattern,
            reverse,
        );
        neighbors.extend(extra_neighbors);
    }
}
