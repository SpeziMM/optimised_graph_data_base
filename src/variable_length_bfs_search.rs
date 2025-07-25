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
    pub fn process_variable_pattern(
        &mut self,
        edge_pattern: &SimpleEdge,
        repetitions: &crate::input_parsing::Repetions,
        end_node_label: &Option<String>,
        search_state: &SearchState,
        config: &SearchConfig,
        result: &mut Vec<Vec<usize>>,
    ) {
        let mut variable_queue: VecDeque<(VariablePathState, usize)> = VecDeque::new();
        let mut global_seen: std::collections::HashSet<usize> = std::collections::HashSet::new();
        
        // Initialize with the starting state
        let initial_state = VariablePathState::from_search_state(search_state);
        global_seen.insert(initial_state.current);
        variable_queue.push_back((initial_state, 1));

        while let Some((path_state, reps)) = variable_queue.pop_front() {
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
                        path: path_state.path.clone(),
                        seen: path_state.seen.clone(),
                    };
                    self.complete_pattern(
                        &search_state,
                        neighbor,
                        search_state.pattern_step_idx,
                        config,
                        result,
                    );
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
                variable_queue.push_back((new_path_state, new_rep));
            }
        }
    }

    fn complete_pattern(
        &mut self,
        current_state: &SearchState,
        neighbor: usize,
        search_state_pattern_idx: usize,
        config: &SearchConfig,
        result: &mut Vec<Vec<usize>>,
    ) {
        // If this is the final pattern step, add to results
        if VariableSearchHelpers::is_final_pattern_step(search_state_pattern_idx, config) {
            let completed_path =
                VariableSearchHelpers::get_completed_path(&current_state.path, neighbor);
            result.push(completed_path);
            return;
        }
        // Add to main search queue for next pattern step
        self.add_to_main_search_queue(current_state, neighbor, search_state_pattern_idx, config);
    }
    /// Process variable length complex pattern
    pub fn process_complex_pattern(
        &mut self,
        fragments: &Vec<(SimpleEdge, crate::input_parsing::Node)>,
        repetitions: &crate::input_parsing::Repetions,
        end_node_label: &Option<String>,
        search_state: &SearchState,
        config: &SearchConfig,
        result: &mut Vec<Vec<usize>>,
    ) {
        let mut variable_queue = VecDeque::new();
        // Track (node_id, pattern_step_idx) pairs to prevent infinite loops
        // across repetitions while allowing revisits in different pattern steps
        let mut pattern_step_seen: std::collections::HashSet<(usize, usize)> = std::collections::HashSet::new();
        
        let initial_state =
            VariableSearchHelpers::create_initial_complex_state(search_state, fragments, config.reverse);
        pattern_step_seen.insert((initial_state.current, initial_state.pattern_step_idx));
        variable_queue.push_back((initial_state, 0)); // (state, repetition_count)

        while let Some((current_state, reps)) = variable_queue.pop_front() {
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
                    &current_state.seen, // Keep path-local seen for immediate cycle detection
                    pattern_params.edge_pattern,
                    config.reverse,
                )
            };

            let mut new_states_to_add = Vec::new();

            for neighbor in neighbors {
                // Check if this (node, pattern_step) combination has been seen before, only if path already has repetitions
                let neighbor_pattern_key = (neighbor, pattern_params.new_pattern_step_idx);
                if reps > repetitions.min_count as usize && pattern_step_seen.contains(&neighbor_pattern_key) {
                    continue; // Skip nodes we've already explored at this pattern step
                }

                if pattern_params.could_complete_pattern
                    && SearchHelpers::node_matches_pattern(self.graph, neighbor, end_node_label)
                {
                    self.complete_pattern(
                        &current_state,
                        neighbor,
                        search_state.pattern_step_idx,
                        config,
                        result,
                    );
                }
                // prune too long paths
                if pattern_params.is_last_step
                    && !VariableSearchHelpers::can_extend_variable_path(pattern_params.new_rep, repetitions)
                {
                    continue;
                }
                // normal neighbor processing add new new neigbor with new rep
                if SearchHelpers::node_matches_pattern(self.graph, neighbor, pattern_params.node_pattern) {
                    let new_state = current_state.extend(neighbor, pattern_params.new_pattern_step_idx);
                    new_states_to_add.push((new_state, pattern_params.new_rep, neighbor_pattern_key));
                }
            }

            // Add new states and mark pattern step combinations as seen
            for (new_state, new_rep, pattern_key) in new_states_to_add {
                pattern_step_seen.insert(pattern_key);
                variable_queue.push_back((new_state, new_rep));
            }
        }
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
}
