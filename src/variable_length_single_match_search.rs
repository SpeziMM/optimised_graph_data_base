use rustc_hash::FxHashSet;
use std::collections::VecDeque;

use crate::graph::Graph;
use crate::helpers::search_helpers::{
    SearchAlgorithm, SearchConfig, SearchHelpers, SearchState, VariablePathState,
};
use crate::helpers::variable_search_helpers::VariableSearchHelpers;
use crate::input_parsing::SimpleEdge;

/// Variable length pattern processing functionality
pub struct VariableLengthSingleMatchSearch<'a> {
    graph: &'a Graph,
    search_states: &'a mut VecDeque<SearchState>,
}

impl<'a> VariableLengthSingleMatchSearch<'a> {
    pub fn new(graph: &'a Graph, search_states: &'a mut VecDeque<SearchState>) -> Self {
        Self {
            graph,
            search_states: search_states,
        }
    }

    /// Process variable length simple edge pattern
    pub fn process_variable_pattern(
        &mut self,
        edge_pattern: SimpleEdge,
        repetitions: &crate::input_parsing::Repetions,
        end_node_label: Option<usize>,
        search_state: &SearchState,
        config: &SearchConfig,
    ) -> bool {
        let mut variable_states: VecDeque<(VariablePathState, usize)> = VecDeque::new();

        // Initialize with the starting state
        let initial_state = VariablePathState::from_search_state(search_state);
        let mut global_seen: FxHashSet<usize> = initial_state.seen.clone();
        variable_states.push_back((initial_state, 1));

        while let Some((path_state, reps)) = if config.algorithm == SearchAlgorithm::DFS {
            variable_states.pop_back()
        } else {
            variable_states.pop_front()
        } {
            let could_complete_pattern = reps >= repetitions.min_count as usize;
            let seen = if reps > repetitions.min_count as usize {
                &global_seen
            } else {
                &path_state.seen
            };
            let neighbors = {
                VariableSearchHelpers::find_variable_neighbors(
                    self.graph,
                    path_state.current,
                    seen,
                    edge_pattern,
                    config.reverse,
                )
            };

            let mut new_states_to_add = Vec::new();

            for neighbor in neighbors {
                if could_complete_pattern
                    && SearchHelpers::node_matches_pattern(self.graph, neighbor, end_node_label)
                {
                    let search_state = SearchState {
                        current: path_state.current,
                        pattern_step_idx: search_state.pattern_step_idx,
                        length: path_state.length,
                        seen: path_state.seen.clone(),
                    };
                    if self.complete_pattern(
                        &search_state,
                        neighbor,
                        search_state.pattern_step_idx,
                        config,
                    ) {
                        return true;
                    }
                }

                // prune to long paths
                if !VariableSearchHelpers::can_extend_variable_path(reps, repetitions) {
                    continue;
                }
                let new_rep = reps + 1; // Increment reps

                let new_path_state = path_state.extend(neighbor);
                new_states_to_add.push((new_path_state, new_rep, neighbor));
            }

            for (new_path_state, new_rep, neighbor) in new_states_to_add {
                global_seen.insert(neighbor);
                variable_states.push_back((new_path_state, new_rep));
            }
        }
        false
    }

    /// Try to complete the variable pattern with the current  neighbor
    /// Returns true if a complete path was found
    fn complete_pattern(
        &mut self,
        current_state: &SearchState,
        neighbor: usize,
        search_state_pattern_idx: usize,
        config: &SearchConfig,
    ) -> bool {
        // If this is the final pattern step, complete the search
        if VariableSearchHelpers::is_final_pattern_step(search_state_pattern_idx, config) {
            return true;
        } else {
            // Add to main search stack for next pattern step
            self.add_to_main_search_stack(
                current_state,
                neighbor,
                search_state_pattern_idx,
                config,
            );
            return false;
        }
    }

    /// Process variable length complex pattern
    pub fn process_complex_pattern(
        &mut self,
        fragments: &[(SimpleEdge, crate::input_parsing::Node)],
        repetitions: &crate::input_parsing::Repetions,
        end_node_pattern: Option<usize>,
        search_state: &SearchState,
        config: &SearchConfig,
    ) -> bool {
        let mut variable_states: VecDeque<(SearchState, usize)> = VecDeque::new();

        let initial_state = VariableSearchHelpers::create_initial_complex_state(
            search_state,
            fragments,
            config.reverse,
        );
        variable_states.push_back((initial_state, 0)); // (state, repetition_count)

        while let Some((current_state, reps)) = if config.algorithm == SearchAlgorithm::DFS {
            variable_states.pop_back()
        } else {
            variable_states.pop_front()
        } {
            let pattern_params = VariableSearchHelpers::get_complex_pattern_params(
                &current_state,
                fragments,
                repetitions,
                reps,
                config,
            );

            // Find neighbors but filter out those already seen at this pattern step
            let neighbors = {
                VariableSearchHelpers::find_variable_neighbors(
                    self.graph,
                    current_state.current,
                    &current_state.seen,
                    pattern_params.edge_pattern,
                    config.reverse,
                )
            };

            let mut new_states_to_add = Vec::new();

            for neighbor in neighbors {
                if pattern_params.could_complete_pattern
                    && SearchHelpers::node_matches_pattern(self.graph, neighbor, end_node_pattern)
                {
                    if self.complete_pattern(
                        &current_state,
                        neighbor,
                        search_state.pattern_step_idx,
                        config,
                    ) {
                        return true;
                    }
                }
                // prune to long paths
                if pattern_params.is_last_step
                    && !VariableSearchHelpers::can_extend_variable_path(
                        pattern_params.new_rep,
                        repetitions,
                    )
                {
                    continue;
                }
                // normal neighbor processing add new new neigbor with new rep
                if SearchHelpers::node_matches_pattern(
                    self.graph,
                    neighbor,
                    pattern_params.node_pattern,
                ) {
                    let new_state =
                        current_state.extend(neighbor, pattern_params.new_pattern_step_idx);
                    new_states_to_add.push((new_state, pattern_params.new_rep));
                }
            }

            // Add new states and mark pattern step combinations as seen
            for (new_state, new_rep) in new_states_to_add {
                variable_states.push_back((new_state, new_rep));
            }
        }
        false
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

        let new_state = VariableSearchHelpers::create_extended_search_state(
            variable_search_state,
            neighbor,
            next_overall_step,
        );

        self.search_states.push_back(new_state);
    }
}
