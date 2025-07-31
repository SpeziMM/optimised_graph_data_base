use std::collections::VecDeque;

use crate::graph::Graph;
use crate::helpers::search_helpers::{SearchAlgorithm, SearchConfig, SearchHelpers, SearchState, PauseState, ComplexPauseState};
use crate::input_parsing::{EdgePattern, SimpleEdge};
use crate::variable_length_single_match_search::VariableLengthSingleMatchSearch;

/// Reusable search engine that finds only one path greedy
pub struct SingleMatchSearchEngine<'a> {
    graph: &'a Graph,
    search_states: VecDeque<SearchState>,
    pause_states: VecDeque<PauseState<'a>>,
    complex_pause_states: VecDeque<ComplexPauseState<'a>>,
}

impl<'a> SingleMatchSearchEngine<'a> {
    pub fn new(graph: &'a Graph) -> Self {
        Self {
            graph,
            search_states: VecDeque::new(),
            pause_states: VecDeque::new(),
            complex_pause_states: VecDeque::new(),
        }
    }

    /// Checks if there is a path matching the pattern
    pub fn find_path(&mut self, start_id: usize, config: SearchConfig<'a>) -> bool {
        if config.pattern.pattern_fragments.is_empty() {
            return true;
        }

        self.initialize_search(start_id, config.pattern, config.reverse);
        self.execute_search(config)
    }

    /// Execute depth-first search with the given configuration
    fn execute_search(&mut self, config: SearchConfig<'a>) -> bool {
        loop {
            // Process search_states first - can return early if match found
            while let Some(search_state) = if config.algorithm == SearchAlgorithm::DFS {
                self.search_states.pop_back()
            } else {
                self.search_states.pop_front()
            } {
                if self.process_search_state(&search_state, &config) {
                    return true; // Early return for single match
                }
            }

            // Process simple pause states - can return early if match found  
            if let Some(pause_state) = self.pause_states.pop_back() {
                let mut variable_search = VariableLengthSingleMatchSearch::new(self.graph);
                
                let (found_match, new_pause_state) = variable_search.process_variable_pattern(
                    pause_state.edge_pattern,
                    pause_state.repetitions,
                    pause_state.end_node_label,
                    &pause_state.search_state,
                    &config,
                    Some(pause_state.variable_states),
                    &mut self.search_states,
                );

                if found_match {
                    return true; // Found a match
                }
                
                if let Some(new_pause) = new_pause_state {
                    self.pause_states.push_back(new_pause);
                }
                continue;
            }

            // Process complex pause states - can return early if match found
            if let Some(complex_pause_state) = self.complex_pause_states.pop_back() {
                let mut variable_search = VariableLengthSingleMatchSearch::new(self.graph);
                
                let (found_match, new_complex_pause_state) = variable_search.process_complex_pattern(
                    complex_pause_state.fragments,
                    complex_pause_state.repetitions,
                    complex_pause_state.end_node_label,
                    &complex_pause_state.search_state,
                    &config,
                    Some(complex_pause_state.variable_states),
                    &mut self.search_states,
                );

                if found_match {
                    return true; // Found a match
                }
                
                if let Some(new_complex_pause) = new_complex_pause_state {
                    self.complex_pause_states.push_back(new_complex_pause);
                }
                continue;
            }

            // No more states to process, no match found
            break;
        }
        false
    }

    /// Initialize the search stack
    fn initialize_search(
        &mut self,
        start_id: usize,
        pattern: &crate::input_parsing::Pattern,
        reverse: bool,
    ) {
        self.search_states.clear();
        self.pause_states.clear();
        self.complex_pause_states.clear();
        let initial_state =
            SearchState::create_initial(start_id, pattern.pattern_fragments.len(), reverse);
        self.search_states.push_back(initial_state);
    }

    /// Process a single search state
    fn process_search_state(&mut self, search_state: &SearchState, config: &SearchConfig<'a>) -> bool {
        let pattern_step_idx = search_state.pattern_step_idx;
        let pattern_fragments: &Vec<(EdgePattern, crate::input_parsing::Node)> =
            &config.pattern.pattern_fragments;

        // Get the pattern information directly
        let edge_pattern = &pattern_fragments[pattern_step_idx].0;
        let end_node_label =
            SearchHelpers::get_end_node_label(pattern_fragments, pattern_step_idx, config);

        // Process based on edge pattern type
        match edge_pattern {
            EdgePattern::Simple(simple_edge) => {
                self.process_simple_pattern(*simple_edge, end_node_label, search_state, config)
            }
            EdgePattern::VariableLengthSimple(var_length_par) => {
                let (simple_edge, repetitions) = var_length_par.as_ref();
                let mut variable_search =
                    VariableLengthSingleMatchSearch::new(self.graph);
                let (found_match, pause_state,) = variable_search.process_variable_pattern(
                    *simple_edge,
                    repetitions,
                    end_node_label,
                    search_state,
                    config,
                    None,
                    &mut self.search_states,
                );
                
                if found_match {
                    return true; // Early return for match
                }
                
                if let Some(pause) = pause_state {
                    self.pause_states.push_back(pause);
                }
                
                false
            }
            EdgePattern::VariableLengthComplex(var_complex_par) => {
                let (fragments, repetitions) = var_complex_par.as_ref();
                let mut variable_search =
                    VariableLengthSingleMatchSearch::new(self.graph);
                let (found_match, complex_pause_state) = variable_search.process_complex_pattern(
                    fragments,
                    repetitions,
                    end_node_label,
                    search_state,
                    config,
                    None,
                    &mut self.search_states,
                );
                
                if found_match {
                    return true; // Early return for match
                }
                
                if let Some(complex_pause) = complex_pause_state {
                    self.complex_pause_states.push_back(complex_pause);
                }
                
                false
            }
        }
    }

    /// Process simple edge pattern
    fn process_simple_pattern(
        &mut self,
        simple_edge: SimpleEdge,
        node_pattern: Option<usize>,
        search_state: &SearchState,
        config: &SearchConfig<'a>,
    ) -> bool {
        let neighbors = SearchHelpers::find_matching_neighbors(
            self.graph,
            search_state,
            simple_edge,
            node_pattern,
            config.reverse,
        );

        for neighbor in neighbors {
            if self.handle_neighbor_match(
                neighbor,
                search_state,
                config.pattern.pattern_fragments.len(),
                search_state.pattern_step_idx,
                config.reverse,
            ) {
                return true;
            }
        }
        false
    }

    /// Handle a matching neighbor
    fn handle_neighbor_match(
        &mut self,
        neighbor: usize,
        search_state: &SearchState,
        pattern_length: usize,
        pattern_step_idx: usize,
        reverse: bool,
    ) -> bool {
        if SearchHelpers::is_pattern_complete(pattern_step_idx, pattern_length, reverse) {
            return true;
        }

        let new_step_idx = SearchHelpers::update_pattern_step(pattern_step_idx, reverse);
        let new_state = search_state.extend(neighbor, new_step_idx);
        self.search_states.push_back(new_state);
        false
    }
}
