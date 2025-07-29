use std::collections::VecDeque;

use crate::graph::Graph;
use crate::helpers::search_helpers::{SearchAlgorithm, SearchConfig, SearchHelpers, SearchState};
use crate::input_parsing::{EdgePattern, SimpleEdge};
use crate::variable_length_all_matches_search::VariableLengthAllMatchesSearch;

/// Reusable search engine that finds all matches
pub struct AllMatchesSearchEngine<'a> {
    graph: &'a Graph,
    search_states: VecDeque<SearchState>,
}

impl<'a> AllMatchesSearchEngine<'a> {
    pub fn new(graph: &'a Graph) -> Self {
        Self {
            graph,
            search_states: VecDeque::new(),
        }
    }

    /// Find a single path matching the pattern
    pub fn find_all_paths(&mut self, start_id: usize, config: SearchConfig) -> Vec<(usize, usize)> {
        if config.pattern.pattern_fragments.is_empty() {
            return vec![(start_id, 0)];
        }

        self.initialize_search(start_id, config.pattern, config.reverse);
        self.execute_search(config)
    }

    /// Execute depth-first search with the given configuration
    fn execute_search(&mut self, config: SearchConfig) -> Vec<(usize, usize)> {
        let mut result = Vec::new();

        while let Some(search_state) = if config.algorithm == SearchAlgorithm::DFS {
            self.search_states.pop_back()
        } else {
            self.search_states.pop_front()
        } {
            self.process_search_state(&search_state, &config, &mut result);
        }
        result
    }

    /// Initialize the search stack
    fn initialize_search(
        &mut self,
        start_id: usize,
        pattern: &crate::input_parsing::Pattern,
        reverse: bool,
    ) {
        self.search_states.clear();
        let initial_state =
            SearchState::create_initial(start_id, pattern.pattern_fragments.len(), reverse);
        self.search_states.push_back(initial_state);
    }

    /// Process a single search state
    fn process_search_state(
        &mut self,
        search_state: &SearchState,
        config: &SearchConfig,
        result: &mut Vec<(usize, usize)>,
    ) {
        let pattern_step_idx = search_state.pattern_step_idx;
        let pattern_fragments = &config.pattern.pattern_fragments;

        // Get the pattern information directly
        let edge_pattern = &pattern_fragments[pattern_step_idx].0;
        // determine end node of current edge
        let end_node_label =
            SearchHelpers::get_end_node_label(&pattern_fragments, pattern_step_idx, config);

        // Process based on edge pattern type
        match edge_pattern {
            EdgePattern::Simple(simple_edge) => self.process_simple_pattern(
                simple_edge,
                end_node_label,
                search_state,
                config,
                result,
            ),
            EdgePattern::VariableLengthSimple(var_length_par) => {
                let (simple_edge, repetitions) = var_length_par.as_ref();
                let mut variable_search =
                    VariableLengthAllMatchesSearch::new(self.graph, &mut self.search_states);
                variable_search.process_variable_pattern(
                    simple_edge,
                    repetitions,
                    end_node_label,
                    search_state,
                    config,
                    result,
                )
            }
            EdgePattern::VariableLengthComplex(var_complex_par) => {
                let (fragments, repetitions) = var_complex_par.as_ref();
                let mut variable_search =
                    VariableLengthAllMatchesSearch::new(self.graph, &mut self.search_states);
                variable_search.process_complex_pattern(
                    fragments,
                    repetitions,
                    end_node_label,
                    search_state,
                    config,
                    result,
                )
            }
        }
    }

    /// Process simple edge pattern
    fn process_simple_pattern(
        &mut self,
        simple_edge: &SimpleEdge,
        node_pattern: &Option<String>,
        search_state: &SearchState,
        config: &SearchConfig,
        result: &mut Vec<(usize, usize)>,
    ) {
        let neighbors = SearchHelpers::find_matching_neighbors(
            self.graph,
            search_state,
            simple_edge,
            node_pattern,
            config.reverse,
        );

        for neighbor in neighbors {
            self.handle_neighbor_match(
                neighbor,
                search_state,
                config.pattern.pattern_fragments.len(),
                search_state.pattern_step_idx,
                config.reverse,
                result,
            );
        }
    }

    /// Handle a matching neighbor
    fn handle_neighbor_match(
        &mut self,
        neighbor: usize,
        search_state: &SearchState,
        pattern_length: usize,
        pattern_step_idx: usize,
        reverse: bool,
        result: &mut Vec<(usize, usize)>,
    ) {
        if SearchHelpers::is_pattern_complete(pattern_step_idx, pattern_length, reverse) {
            result.push((neighbor, search_state.length + 1));
            return;
        }

        let new_step_idx = SearchHelpers::update_pattern_step(pattern_step_idx, reverse);
        let new_state = search_state.extend(neighbor, new_step_idx);
        self.search_states.push_back(new_state);
    }
}
