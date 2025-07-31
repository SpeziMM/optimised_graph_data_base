use std::collections::VecDeque;
use std::iter;
use std::os::unix::process;

use crate::graph::Graph;
use crate::helpers::search_helpers::{
    SearchAlgorithm, SearchConfig, SearchHelpers, SearchState, VariablePathState, PauseState, ComplexPauseState,
};
use crate::helpers::variable_search_helpers::{VariableSearchHelpers, MAX_ITERATION_CNT, MAX_MATCHES_BEFORE_PAUSE};
use crate::input_parsing::SimpleEdge;


/// Variable length pattern processing functionality
pub struct VariableLengthSingleMatchSearch<'a> {
    graph: &'a Graph,
}

impl<'a> VariableLengthSingleMatchSearch<'a> {
    pub fn new(graph: &'a Graph) -> Self {
        Self { graph }
    }

    /// Process variable length simple edge pattern
    /// Returns (found_match, pause_state)
    pub fn process_variable_pattern(
        &mut self,
        edge_pattern: SimpleEdge,
        repetitions: &'a crate::input_parsing::Repetions,
        end_node_label: Option<usize>,
        search_state: &SearchState,
        config: &SearchConfig,
        resume_states: Option<VecDeque<(VariablePathState, usize)>>,
        new_search_states: &mut VecDeque<SearchState>,
    ) -> (bool, Option<PauseState<'a>>) {
        let mut variable_states: VecDeque<(VariablePathState, usize)> = 
            resume_states.unwrap_or_else(|| {
                let mut states = VecDeque::new();
                let initial_state = VariablePathState::from_search_state(search_state);
                states.push_back((initial_state, 0)); // Start with 0 steps taken
                states
            });

    
        
        let mut match_cnt = 0;
        let mut _iteration_cnt = 0;

        while let Some((path_state, reps)) = if config.algorithm == SearchAlgorithm::DFS {
            variable_states.pop_back()
        } else {
            variable_states.pop_front()
        } {
            _iteration_cnt += 1;
            
            
            let next_reps = reps + 1; // Number of steps after taking this step
            let could_complete_pattern = next_reps >= repetitions.min_count as usize;
          
            let neighbors = {
                VariableSearchHelpers::find_variable_neighbors(
                    self.graph,
                    path_state.current,
                    &path_state.seen,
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
                    match_cnt += 1;
                    if self.complete_pattern(
                        &search_state,
                        neighbor,
                        search_state.pattern_step_idx,
                        config,
                        new_search_states,
                    ) {
                        return (true, None); // Found match, return early
                    }
                }

                // prune to long paths
                if !VariableSearchHelpers::can_extend_variable_path(next_reps, repetitions) {
                    continue;
                }

                let new_path_state = path_state.extend(neighbor);
                new_states_to_add.push((new_path_state, next_reps, neighbor));
            }

            for (new_path_state, new_rep, _neighbor) in new_states_to_add {
                variable_states.push_back((new_path_state, new_rep));
            }
            // Check if we should pause due to match count
            if match_cnt >= MAX_MATCHES_BEFORE_PAUSE && !variable_states.is_empty() {
                return (false, Some(PauseState {
                    search_state: search_state.clone(),
                    variable_states,
                    edge_pattern,
                    repetitions,
                    end_node_label,
                }));
            }

            if _iteration_cnt > MAX_ITERATION_CNT {
                if end_node_label.is_none() {
                    continue;
                }

                if !self.graph.is_reachable(search_state.current, end_node_label.unwrap(), config.reverse) {
                    return (false, None); 
                }     

                if config.end_node_label.is_some() && !self.graph.is_reachable(search_state.current, end_node_label.unwrap(), config.reverse) {
                    return (false, None); 
                }
                return (false, None)
            }
        }
        (false, None) // No match found and no pause needed
    }

    /// Try to complete the variable pattern with the current  neighbor
    /// Returns true if a complete path was found
    fn complete_pattern(
        &mut self,
        current_state: &SearchState,
        neighbor: usize,
        search_state_pattern_idx: usize,
        config: &SearchConfig,
        new_search_states: &mut VecDeque<SearchState>,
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
                new_search_states,
            );
            return false;
        }
    }

    /// Process variable length complex pattern
    pub fn process_complex_pattern(
        &mut self,
        fragments: &'a [(SimpleEdge, crate::input_parsing::Node)],
        repetitions: &'a crate::input_parsing::Repetions,
        end_node_pattern: Option<usize>,
        search_state: &SearchState,
        config: &SearchConfig,
        resume_states: Option<VecDeque<(SearchState, usize)>>,
        new_search_states: &mut VecDeque<SearchState>,
    ) -> (bool, Option<ComplexPauseState<'a>>) {
        let mut variable_states: VecDeque<(SearchState, usize)> = 
            resume_states.unwrap_or_else(|| {
                let mut states = VecDeque::new();
                let initial_state = VariableSearchHelpers::create_initial_complex_state(
                    search_state,
                    fragments,
                    config.reverse,
                );
                states.push_back((initial_state, 0)); // (state, repetition_count)
                states
            });

        let mut match_cnt = 0;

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
                    match_cnt += 1;

                    if self.complete_pattern(
                        &current_state,
                        neighbor,
                        search_state.pattern_step_idx,
                        config,
                        new_search_states,
                    ) {
                        return (true, None); // Found match, return early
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

             
            // Check if we should pause due to match count
            if match_cnt >= MAX_MATCHES_BEFORE_PAUSE && !variable_states.is_empty() {
                return (false, Some(ComplexPauseState {
                    search_state: search_state.clone(),
                    variable_states,
                    fragments,
                    repetitions,
                    end_node_label: end_node_pattern,
                }));
            }
        }
        (false, None) // No match found and no pause needed
    }

    /// Add complex pattern result to main search stack
    fn add_to_main_search_stack(
        &mut self,
        variable_search_state: &SearchState,
        neighbor: usize,
        original_search_pattern_idx: usize,
        config: &SearchConfig,
        new_search_states: &mut VecDeque<SearchState>,
    ) {
        let next_overall_step =
            SearchHelpers::update_pattern_step(original_search_pattern_idx, config.reverse);

        let new_state = VariableSearchHelpers::create_extended_search_state(
            variable_search_state,
            neighbor,
            next_overall_step,
        );

        new_search_states.push_back(new_state);
    }
}
