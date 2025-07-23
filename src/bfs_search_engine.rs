use std::collections::VecDeque;

use crate::graph::Graph;
use crate::input_parsing::{EdgePattern, SimpleEdge};
use crate::search_helpers::{SearchState, SearchConfig, SearchHelpers};
use crate::variable_length_bfs_search::VariableLengthBFSSearch;

/// Reusable depth-first search engine
pub struct BFSSearchEngine<'a> {
    graph: &'a Graph,
    search_queue: VecDeque<SearchState>,
}

impl<'a> BFSSearchEngine<'a> {
    pub fn new(graph: &'a Graph) -> Self {
        Self {
            graph,
            search_queue: VecDeque::new(),
        }
    }

    /// Find a single path matching the pattern
    pub fn find_all_paths(&mut self, start_id: usize, config: SearchConfig) -> Vec<Vec<usize>> {
        if config.pattern.pattern_fragments.is_empty() {
            return vec![vec![start_id]];
        }

        self.initialize_search(start_id, config.pattern, config.reverse);
        self.execute_search(config)
    }

    /// Execute depth-first search with the given configuration
    fn execute_search(&mut self, config: SearchConfig) -> Vec<Vec<usize>> {
        let mut result = Vec::new();

        while let Some(search_state) = self.search_queue.pop_front() {
            self.process_search_state(&search_state, &config, &mut result);
        }
        result
    }

    /// Initialize the search stack
    fn initialize_search(&mut self, start_id: usize, pattern: &crate::input_parsing::Pattern, reverse: bool) {
        self.search_queue.clear();
        let initial_state = SearchState::create_initial(
            start_id,
            pattern.pattern_fragments.len(),
            reverse,
        );
        self.search_queue.push_back(initial_state);
    }

    /// Process a single search state
    fn process_search_state(
        &mut self,
        search_state: &SearchState,
        config: &SearchConfig,
        result: &mut Vec<Vec<usize>>,
    ) {
        let pattern_step_idx = search_state.pattern_step_idx;
        let pattern_fragments = &config.pattern.pattern_fragments;
        
        // Get the pattern information directly
        let edge_pattern = &pattern_fragments[pattern_step_idx].0;
        let node_pattern = if config.reverse {
            if pattern_step_idx == 0 {
                config.end_node_label
            } else {
                &pattern_fragments[pattern_step_idx - 1].1.0
            }
        } else {
            &pattern_fragments[pattern_step_idx].1.0
        };

        // Process based on edge pattern type
        match edge_pattern {
            EdgePattern::Simple(simple_edge) => {
                self.process_simple_pattern(
                    simple_edge,
                    node_pattern,
                    search_state,
                    config,
                    result,
                )
            }
            EdgePattern::VariableLengthSimple(var_length_par) => {
                let (simple_edge, repetitions) = var_length_par.as_ref();
                let mut variable_search = VariableLengthBFSSearch::new(self.graph, &mut self.search_queue);
                variable_search.process_variable_pattern(
                    simple_edge,
                    repetitions,
                    node_pattern,
                    search_state,
                    config,
                    result,
                )
            }
            EdgePattern::VariableLengthComplex(var_complex_par) => {
                let (fragments, repetitions) = var_complex_par.as_ref();
                let mut variable_search = VariableLengthBFSSearch::new(self.graph, &mut self.search_queue);
                variable_search.process_complex_pattern(
                    fragments,
                    repetitions,
                    node_pattern,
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
        result: &mut Vec<Vec<usize>>,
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
        result: &mut Vec<Vec<usize>>,
    ) {
        if SearchHelpers::is_pattern_complete(pattern_step_idx, pattern_length, reverse) {
            let mut new_path = Vec::new();
            new_path.extend_from_slice(&search_state.path);
            new_path.push(neighbor);
            result.push(new_path);
        }

        let new_step_idx = SearchHelpers::update_pattern_step(pattern_step_idx, reverse);
        let new_state = search_state.extend(neighbor, new_step_idx);
        self.search_queue.push_back(new_state);
    }

}
