use std::cmp::max;
use std::collections::{VecDeque};

use rustc_hash::FxHashSet;

use crate::graph::Graph;
use crate::helpers::search_helpers::{
    ComplexPauseState, PauseState, SearchAlgorithm, SearchConfig, SearchHelpers, SearchResult,
    SearchState, VariablePathState,
};
use crate::helpers::variable_search_helpers::{
    MAX_MATCHES_BEFORE_PAUSE, VariableSearchHelpers,
};

use crate::input_parsing::SimpleEdge;

/// Variable length pattern processing functionality
pub struct VariableLengthSearch<'a> {
    graph: &'a Graph,
    max_seen_size: usize,
}

impl<'a> VariableLengthSearch<'a> {
    pub fn new(graph: &'a Graph) -> Self {
        Self { graph, max_seen_size: max(100_000, graph.get_parameters().1 * 5) }
    }
    pub fn process_variable_pattern(
        &mut self,
        search_states: &mut VecDeque<SearchState>,
        edge_pattern: SimpleEdge,
        repetitions: &'a crate::input_parsing::Repetions,
        end_node_label: Option<usize>,
        search_state: &SearchState,
        config: &SearchConfig,
        result: &mut SearchResult,
        resume_states: Option<&mut VecDeque<(VariablePathState, usize)>>,
        global_seen: &mut FxHashSet<(usize, usize, usize, bit_vec::BitVec)>,
    ) -> (bool, Option<PauseState<'a>>) {
        let mut variable_states: VecDeque<(VariablePathState, usize)> =
            if let Some(resume) = resume_states {
                std::mem::take(resume)
            } else {
                let initial_state: VariablePathState =
                    VariablePathState::from_search_state(search_state);
                VecDeque::from(vec![(initial_state, 0)]) // Start with 0 steps taken
            };

        // Try BFS optimization for final step when conditions are met
        if let Some(optimization_result) = self.try_bfs_optimization(
            &mut variable_states,
            edge_pattern,
            repetitions,
            end_node_label,
            search_state,
            config,
            result,
        ) {
            return optimization_result;
        }

        // Global deduplication check - complex pattern
        let mut match_cnt = 0;

        while let Some((path_state, reps)) = if config.algorithm == SearchAlgorithm::DFS {
            variable_states.pop_back()
        } else {
            variable_states.pop_front()
        } {

            let key = (
                path_state.current,
                search_state.pattern_step_idx,
                reps,
                path_state.seen.clone(),
            );
            if !global_seen.insert(key) {
                continue; // Already explored this state
            }
            if global_seen.len() > self.max_seen_size {
                global_seen.retain(|_| false);
            }

            let next_reps = reps + 1; // Number of steps after taking this step
            let could_complete_pattern = next_reps >= repetitions.min_count as usize;

            let can_extend = VariableSearchHelpers::can_extend_variable_path(
                next_reps,
                repetitions,
            );

            let neighbors = {
                VariableSearchHelpers::find_variable_neighbors(
                    self.graph,
                    path_state.current,
                    &path_state.seen,
                    edge_pattern,
                    config.reverse,
                )
            };

            let mut new_states_to_add: Vec<(VariablePathState, usize)> = Vec::new();

            for neighbor in neighbors {
                if could_complete_pattern
                    && SearchHelpers::node_matches_pattern(self.graph, neighbor, end_node_label)
                {
                    let temp_search_state = SearchState {
                        current: path_state.current,
                        pattern_step_idx: search_state.pattern_step_idx,
                        length: path_state.length,
                        seen: {
                            let mut s = rustc_hash::FxHashSet::default();
                            for i in 0..path_state.seen.len() {
                                if path_state.seen.get(i).unwrap_or(false) {
                                    s.insert(i);
                                }
                            }
                            s
                        },
                    };
                    let found_match = Self::complete_pattern(
                        search_states,
                        &temp_search_state,
                        neighbor,
                        search_state.pattern_step_idx,
                        config,
                        result,
                    );
                    if config.single_match && found_match {
                        return (true, None); // Found match, return early
                    }
                    match_cnt += 1;
                }

                // prune too long paths
                if !can_extend {
                    continue;
                }

                let new_path_state = path_state.extend(neighbor);
                new_states_to_add.push((new_path_state, next_reps));
            }

            for (new_path_state, new_rep) in new_states_to_add {
                variable_states.push_back((new_path_state, new_rep));
            }

            // Check if we should pause due to match count
            if match_cnt >= MAX_MATCHES_BEFORE_PAUSE {
                // Create pause state with remaining variable states
                return (
                    false,
                    Some(PauseState {
                        variable_states,
                        edge_pattern,
                        repetitions,
                        end_node_label,
                        search_state: search_state.clone(),
                    }),
                );
            }
        }
        (false, None) // No match found and no pause needed
    }

    /// BFS optimization for variable length patterns when specific conditions are met (min_count == 1, edge_pattern is None, algorithm is BFS)
    fn try_bfs_optimization(
        &mut self,
        variable_states: &mut VecDeque<(VariablePathState, usize)>,
        edge_pattern: SimpleEdge,
        repetitions: &crate::input_parsing::Repetions,
        end_node_label: Option<usize>,
        search_state: &SearchState,
        config: &SearchConfig,
        result: &mut SearchResult,
    ) -> Option<(bool, Option<PauseState<'a>>)> {
        if edge_pattern.0.is_none()
            && config.algorithm == SearchAlgorithm::BFS
            && repetitions.min_count == 1
            
        {
            if VariableSearchHelpers::is_final_pattern_step(search_state.pattern_step_idx, config) {
                let max_length = if repetitions.is_upper_bounded() {
                    repetitions.max_count
                } else {
                    u32::MAX
                };
                
                // Process all variable states with BFS optimization
                while let Some((start_state, _)) = variable_states.pop_front() {
                    match result {
                        SearchResult::Nodes(items) => {
                            let bfs_results = self.graph.find_all_points_bfs(
                                &start_state,
                                config.reverse,
                                max_length,
                                end_node_label,
                            );
                            items.extend(bfs_results.into_iter().map(|(node, _)| node));
                        }
                        SearchResult::Match(found_match) => {
                            if VariableSearchHelpers::find_variable_neighbors(self.graph, start_state.current, &start_state.seen.clone(), edge_pattern, config.reverse).next().is_some() {
                                *found_match = true;
                                //return (true, None);
                                if config.single_match {
                                    return Some((true, None)); 
                                }
                            }
                            continue;
                        }
                        SearchResult::NodesWithLength(items) => {
                            let bfs_results = self.graph.find_all_points_bfs(
                                &start_state,
                                config.reverse,
                                max_length,
                                end_node_label,
                            );
                            // Adjust distances to account for the path already taken to reach start_state
                            let adjusted_results: Vec<(usize, usize)> = bfs_results
                                .into_iter()
                                .map(|(node, distance)| (node, distance + start_state.length))
                                .collect();
                            items.extend(adjusted_results);
                        }
                        
                    }
                }
                return Some((true, None)); // All states processed with optimization
            }
        }
        
        None // Optimization not applicable
    }

    /// Process variable length complex pattern
    pub fn process_complex_pattern(
        &mut self,
        search_states: &mut VecDeque<SearchState>,
        fragments: &'a [(SimpleEdge, crate::input_parsing::Node)],
        repetitions: &'a crate::input_parsing::Repetions,
        end_node_label: Option<usize>,
        search_state: &SearchState,
        config: &SearchConfig,
        result: &mut SearchResult,
        resume_states: Option<&mut VecDeque<(SearchState, usize)>>,
        global_seen: &mut FxHashSet<(usize, usize, usize, usize, bit_vec::BitVec)>,
    ) -> (bool, Option<ComplexPauseState<'a>>) {
        let mut variable_states: VecDeque<(SearchState, usize)> =
            if let Some(resume) = resume_states {
                std::mem::take(resume)
            } else {
                let initial_state = VariableSearchHelpers::create_initial_complex_state(
                    search_state,
                    fragments,
                    config.reverse,
                );
                VecDeque::from(vec![(initial_state, 0)]) // (state, repetition_count)
            };

        let mut match_cnt = 0;

        while let Some((current_state, reps)) = if config.algorithm == SearchAlgorithm::DFS {
            variable_states.pop_back()
        } else {
            variable_states.pop_front()
        } {

            // Deduplication key for complex pattern: (current, pattern_step_idx, reps, search_state_pattern_step_idx, seen)
            let seen_bv = {
                let mut seen_bv = bit_vec::BitVec::from_elem(
                    current_state.seen.len().max(current_state.current + 1),
                    false,
                );
                for &idx in current_state.seen.iter() {
                    if idx >= seen_bv.len() {
                        seen_bv.grow(idx + 1 - seen_bv.len(), false);
                    }
                    seen_bv.set(idx, true);
                }
                seen_bv
            };

            let key = (
                current_state.current,
                current_state.pattern_step_idx,
                reps,
                search_state.pattern_step_idx,
                seen_bv.clone(),
            );
            if !global_seen.insert(key) {
                continue; // Already explored this state
            }
            if global_seen.len() > self.max_seen_size {
                global_seen.retain(|_| false);
            }

            let pattern_params = VariableSearchHelpers::get_complex_pattern_params(
                &current_state,
                fragments,
                repetitions,
                reps,
                config,
            );

            let can_extend = VariableSearchHelpers::can_extend_variable_path(
                pattern_params.new_rep,
            repetitions,
            );


            // Find neighbors but filter out those already seen at this pattern step
            let neighbors: Vec<usize> = {
                VariableSearchHelpers::find_variable_neighbors(
                    self.graph,
                    current_state.current,
                    &seen_bv,
                    pattern_params.edge_pattern,
                    config.reverse,
                )
                .collect()
            };

            let mut new_states_to_add: Vec<(SearchState, usize)> = Vec::new();

            for neighbor in neighbors {
                if pattern_params.could_complete_pattern
                    && SearchHelpers::node_matches_pattern(self.graph, neighbor, end_node_label)
                {
                    match_cnt += 1;
                    let found_match = Self::complete_pattern(
                        search_states,
                        &current_state,
                        neighbor,
                        search_state.pattern_step_idx,
                        config,
                        result,
                    );
                    if config.single_match && found_match {
                        return (true, None);
                    }
                }
                // prune too long paths
                if !can_extend
                {
                    continue;
                }
                // normal neighbor processing add new neigbor with new rep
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

            if match_cnt >= MAX_MATCHES_BEFORE_PAUSE {
                // Create pause state with remaining variable states for complex pattern
                return (
                    false,
                    Some(ComplexPauseState {
                        variable_states,
                        fragments,
                        repetitions,
                        end_node_label,
                        search_state: search_state.clone(),
                    }),
                );
            }
        }

        (false, None) // No match found and no pause needed
    }

    /// Add complex pattern result to main search states deque
    fn add_to_main_search_states(
        search_states: &mut VecDeque<SearchState>,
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

        search_states.push_back(new_state);
    }

    /// Try to complete the variable pattern with the current neighbor
    /// Returns true if a complete path was found
    fn complete_pattern(
        search_states: &mut VecDeque<SearchState>,
        current_state: &SearchState,
        neighbor: usize,
        search_state_pattern_idx: usize,
        config: &SearchConfig,
        result: &mut SearchResult,
    ) -> bool {
        // If this is the final pattern step, add to results
        if VariableSearchHelpers::is_final_pattern_step(search_state_pattern_idx, config) {
            match result {
                SearchResult::Match(found_match) => *found_match = true,
                SearchResult::NodesWithLength(items) => {
                    items.push((neighbor, current_state.length + 1))
                }
                SearchResult::Nodes(items) => items.push(neighbor),
            }
            return true;
        }
        // Add to main search queue for next pattern step
        Self::add_to_main_search_states(
            search_states,
            current_state,
            neighbor,
            search_state_pattern_idx,
            config,
        );
        false
    }
}
