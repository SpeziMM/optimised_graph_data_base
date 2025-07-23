use crate::graph::Graph;
use crate::input_parsing::SimpleEdge;
use crate::search_helpers::{SearchConfig, SearchHelpers, SearchState, VariablePathState};

/// Variable length pattern processing functionality
pub struct VariableLengthDFSSearch<'a> {
    graph: &'a Graph,
    search_stack: &'a mut Vec<SearchState>,
}

impl<'a> VariableLengthDFSSearch<'a> {
    pub fn new(graph: &'a Graph, search_stack: &'a mut Vec<SearchState>) -> Self {
        Self {
            graph,
            search_stack,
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
        result: &mut Vec<usize>,
    ) -> bool {
        let mut variable_stack = Vec::new();
        variable_stack.push(VariablePathState::from_search_state(search_state));

        while let Some(path_state) = variable_stack.pop() {
            if self.process_variable_path_state(
                &path_state,
                simple_edge,
                repetitions,
                node_pattern,
                search_state.pattern_step_idx,
                config,
                result,
                &mut variable_stack,
            ) {
                return true;
            }
        }
        false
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
        result: &mut Vec<usize>,
        variable_stack: &mut Vec<VariablePathState>,
    ) -> bool {
        let edges =
            SearchHelpers::get_edges(self.graph, path_state.current, config.reverse).clone();

        for edge_id in edges {
            let edge = self.graph.get_edge_by_id(edge_id);
            let neighbor = SearchHelpers::get_neighbor(edge, config.reverse);

            if self.is_valid_variable_neighbor(path_state, neighbor, edge, simple_edge) {
                if self.try_complete_variable_pattern(
                    path_state,
                    neighbor,
                    node_pattern,
                    repetitions,
                    search_state_pattern_idx,
                    config,
                    result,
                ) {
                    return true;
                }

                self.try_extend_variable_path(path_state, neighbor, repetitions, variable_stack);
            }
        }
        false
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

    /// Try to complete the variable pattern with the current neighbor
    fn try_complete_variable_pattern(
        &mut self,
        path_state: &VariablePathState,
        neighbor: usize,
        node_pattern: &Option<String>,
        repetitions: &crate::input_parsing::Repetions,
        search_state_pattern_idx: usize,
        config: &SearchConfig,
        result: &mut Vec<usize>,
    ) -> bool {
        if !SearchHelpers::node_matches_pattern(self.graph, neighbor, node_pattern) {
            return false;
        }

        let current_reps = path_state.path.len();
        if current_reps < repetitions.min_count as usize {
            return false;
        }

        if self.is_final_pattern_step(search_state_pattern_idx, config) {
            result.extend_from_slice(&path_state.path);
            result.push(neighbor);
            return true;
        } else {
            let tmp_search_state = SearchState {
                current: path_state.current,
                path: path_state.path.clone(),
                seen: path_state.seen.clone(),
                pattern_step_idx: search_state_pattern_idx,
            };
            self.add_to_main_search_stack(
                &tmp_search_state,
                neighbor,
                search_state_pattern_idx,
                config,
            );
            return false;
        }
    }

    /// Check if this is the final pattern step
    fn is_final_pattern_step(
        &self,
        search_state_pattern_idx: usize,
        config: &SearchConfig,
    ) -> bool {
        let pattern_length = config.pattern.pattern_fragments.len();
        SearchHelpers::is_pattern_complete(search_state_pattern_idx, pattern_length, config.reverse)
    }

    /// Try to extend the variable path if within bounds
    fn try_extend_variable_path(
        &self,
        path_state: &VariablePathState,
        neighbor: usize,
        repetitions: &crate::input_parsing::Repetions,
        variable_stack: &mut Vec<VariablePathState>,
    ) {
        if SearchHelpers::can_extend_variable_path(path_state.path.len(), repetitions) {
            let extended_state = path_state.extend(neighbor);
            variable_stack.push(extended_state);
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
        result: &mut Vec<usize>,
    ) -> bool {
        let mut variable_stack = Vec::new();
        let initial_state =
            self.create_initial_complex_state(search_state, fragments, config.reverse);
        variable_stack.push((initial_state, 0)); // (state, repetition_count)

        while let Some((variable_search_state, reps)) = variable_stack.pop() {
            if self.process_complex_state(
                &variable_search_state,
                reps,
                fragments,
                repetitions,
                node_pattern,
                search_state.pattern_step_idx,
                config,
                result,
                &mut variable_stack,
            ) {
                return true;
            }
        }
        false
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
        result: &mut Vec<usize>,
        variable_stack: &mut Vec<(SearchState, usize)>,
    ) -> bool {
        let (neighbors, is_last_step) = self.get_complex_pattern_neighbors(
            variable_search_state,
            fragments,
            node_pattern,
            config.reverse,
        );

        for neighbor in neighbors {
            if self.process_complex_neighbor(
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
                variable_stack,
            ) {
                return true;
            }
        }
        false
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
        result: &mut Vec<usize>,
        variable_stack: &mut Vec<(SearchState, usize)>,
    ) -> bool {
        let (new_rep, new_pattern_step_idx) = self.calculate_complex_step_progression(
            reps,
            is_last_step,
            variable_search_state.pattern_step_idx,
            fragments.len(),
            config.reverse,
        );

        if is_last_step {
            if self.try_complete_complex_repetition(
                variable_search_state,
                neighbor,
                new_rep,
                repetitions,
                node_pattern,
                search_state_pattern_idx,
                config,
                result,
            ) {
                return true;
            }
        }

        self.try_extend_complex_path(
            variable_search_state,
            neighbor,
            new_rep,
            new_pattern_step_idx,
            repetitions,
            variable_stack,
        );

        false
    }

    /// Calculate step progression for complex patterns
    fn calculate_complex_step_progression(
        &self,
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
        result: &mut Vec<usize>,
    ) -> bool {
        if new_rep < repetitions.min_count as usize
            || !SearchHelpers::node_matches_pattern(self.graph, neighbor, node_pattern)
        {
            return false;
        }

        if self.is_final_pattern_step(search_state_pattern_idx, config) {
            result.extend_from_slice(&variable_search_state.path);
            result.push(neighbor);
            true
        } else {
            self.add_to_main_search_stack(
                variable_search_state,
                neighbor,
                search_state_pattern_idx,
                config,
            );
            false
        }
    }

    /// Add complex pattern result to main search stack
    fn add_to_main_search_stack(
        &mut self,
        variable_search_state: &SearchState,
        neighbor: usize,
        original_search_pattern_idx: usize,
        config: &SearchConfig,
    ) {
        let next_overall_step =
            SearchHelpers::update_pattern_step(original_search_pattern_idx, config.reverse);

        let new_state = SearchHelpers::create_extended_search_state(
            variable_search_state,
            neighbor,
            next_overall_step,
        );

        self.search_stack.push(new_state);
    }

    /// Try to extend complex pattern path
    fn try_extend_complex_path(
        &self,
        variable_search_state: &SearchState,
        neighbor: usize,
        new_rep: usize,
        new_pattern_step_idx: usize,
        repetitions: &crate::input_parsing::Repetions,
        variable_stack: &mut Vec<(SearchState, usize)>,
    ) {
        if SearchHelpers::can_extend_variable_path(new_rep, repetitions) {
            let new_search_state = SearchHelpers::create_extended_search_state(
                variable_search_state,
                neighbor,
                new_pattern_step_idx,
            );
            variable_stack.push((new_search_state, new_rep));
        }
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

        let (edge_pattern, node_pattern) = SearchHelpers::get_current_step_patterns(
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
        let first_node_pattern = SearchHelpers::get_first_node_pattern(fragments, reverse);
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
