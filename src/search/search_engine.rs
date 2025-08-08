use std::collections::VecDeque;
use std::hint::unreachable_unchecked;

use crate::graph::Graph;
use crate::helpers::search_helpers::{
    ComplexPauseState, PauseState, SearchAlgorithm, SearchConfig, SearchHelpers, SearchResult,
    SearchState,
};
use crate::input_parsing::{EdgePattern, SimpleEdge};
use crate::search::optimized_seen::CompactVisited;
use crate::search::variable_length_search::VariableLengthSearch;
use rustc_hash::FxHashSet;

const MAX_PAUSE_STATES: usize = 1000; // Limit to prevent excessive memory usage

/// Reusable search engine that finds all matches
pub struct SearchEngine<'a> {
    graph: &'a Graph,
    search_states: VecDeque<SearchState>,
    pause_states: VecDeque<PauseState<'a>>,
    complex_pause_states: VecDeque<ComplexPauseState<'a>>,
    global_seen_simple: FxHashSet<(usize, usize, usize, CompactVisited)>,
    global_seen_complex: FxHashSet<(usize, usize, usize, usize, CompactVisited)>,
}

impl<'a> SearchEngine<'a> {
    pub fn new(graph: &'a Graph) -> Self {
        Self {
            graph,
            search_states: VecDeque::new(),
            pause_states: VecDeque::new(),
            complex_pause_states: VecDeque::new(),
            global_seen_simple: FxHashSet::default(),
            global_seen_complex: FxHashSet::default(),
        }
    }

    /// Checks if there is a path matching the pattern
    /// Is only reasonable if called with config.single_match == true
    pub fn find_match(&mut self, start_id: usize, config: SearchConfig<'a>) -> bool {
        if config.pattern.pattern_fragments.is_empty() {
            return true;
        }

        self.initialize_search(start_id, config.pattern, config.reverse);
        let mut search_result = SearchResult::Match(false);
        self.execute_search(config, &mut search_result);
        if let SearchResult::Match(result) = search_result {
            result
        } else {
            // SAFETY: If this branch would be reached, there would be something fundamentally wrong with this program
            unsafe { unreachable_unchecked() }
        }
    }

    /// Find nodes where the path from the start point is matching the pattern.
    /// Returns a vector with all the found endnodes and the length of the path between start_id and endnode.
    pub fn find_nodes_with_length(
        &mut self,
        start_id: usize,
        config: SearchConfig<'a>,
    ) -> Vec<(usize, usize)> {
        if config.pattern.pattern_fragments.is_empty() {
            return vec![(start_id, 0)];
        }

        self.initialize_search(start_id, config.pattern, config.reverse);
        let mut search_result = SearchResult::NodesWithLength(Vec::new());
        let _ = self.execute_search(config, &mut search_result);

        if let SearchResult::NodesWithLength(result) = search_result {
            result
        } else {
            // SAFETY: If this branch would be reached, there would be something fundamentally wrong with this program
            unsafe { unreachable_unchecked() }
        }
    }

    /// Find nodes  where the path from the start point is matching the pattern.
    /// Returns a vector with all the found endnodes.
    pub fn find_nodes(&mut self, start_id: usize, config: SearchConfig<'a>) -> Vec<usize> {
        if config.pattern.pattern_fragments.is_empty() {
            return vec![start_id];
        }

        self.initialize_search(start_id, config.pattern, config.reverse);
        let mut search_result = SearchResult::Nodes(Vec::new());
        let _ = self.execute_search(config, &mut search_result);

        if let SearchResult::Nodes(result) = search_result {
            result
        } else {
            // SAFETY: If this branch would be reached, there would be something fundamentally wrong with this program
            unsafe { unreachable_unchecked() }
        }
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
        self.global_seen_simple.clear();
        self.global_seen_complex.clear();
        let initial_state = SearchState::create_initial(
            start_id,
            pattern.pattern_fragments.len(),
            reverse,
            self.graph.get_parameters().0,
        );
        self.search_states.push_back(initial_state);
    }

    /// Execute search with the given configuration and return the result via the given parameter
    fn execute_search(&mut self, config: SearchConfig<'a>, result: &mut SearchResult) {
        loop {
            // while it can process search states, process them first - can return early if match found
            while let Some(search_state) = if config.algorithm == SearchAlgorithm::DFS {
                self.search_states.pop_back()
            } else {
                self.search_states.pop_front()
            } {
                let found_match = self.process_search_state(&search_state, &config, result);
                if config.single_match && found_match {
                    return;
                }
                if (self.pause_states.len() + self.complex_pause_states.len()) > MAX_PAUSE_STATES {
                    break;
                }
            }

            // Then process simple pause states - can return early if match found
            if let Some(mut pause_state) = self.pause_states.pop_back() {
                let mut variable_search = VariableLengthSearch::new(self.graph);

                // Handle simple pattern resume
                let (found_match, new_pause_state) = variable_search.process_variable_pattern(
                    &mut self.search_states,
                    pause_state.edge_pattern,
                    pause_state.repetitions,
                    pause_state.end_node_label,
                    &pause_state.search_state,
                    &config,
                    result,
                    Some(&mut pause_state.variable_states),
                    &mut self.global_seen_simple,
                );

                if config.single_match && found_match {
                    return; // Found a match
                }

                if let Some(new_pause) = new_pause_state {
                    self.pause_states.push_back(new_pause);
                }
                continue;
            }

            // Then process complex pause states
            if let Some(mut complex_pause_state) = self.complex_pause_states.pop_back() {
                let mut variable_search = VariableLengthSearch::new(self.graph);

                // Handle complex pattern resume
                let (found_match, new_complex_pause_state) = variable_search
                    .process_complex_pattern(
                        &mut self.search_states,
                        complex_pause_state.fragments,
                        complex_pause_state.repetitions,
                        complex_pause_state.end_node_label,
                        &complex_pause_state.search_state,
                        &config,
                        result,
                        Some(&mut complex_pause_state.variable_states),
                        &mut self.global_seen_complex,
                    );

                if config.single_match && found_match {
                    return; // Found a match
                }

                if let Some(new_complex_pause) = new_complex_pause_state {
                    self.complex_pause_states.push_back(new_complex_pause);
                }
                continue;
            }

            // No more pause states to process, break the loop
            break;
        }
    }

    /// Process a single search state
    fn process_search_state(
        &mut self,
        search_state: &SearchState,
        config: &SearchConfig<'a>,
        result: &mut SearchResult,
    ) -> bool {
        let pattern_step_idx = search_state.pattern_step_idx;
        let pattern_fragments = &config.pattern.pattern_fragments;

        // Get the pattern information directly
        let edge_pattern = &pattern_fragments[pattern_step_idx].0;
        // determine end node of current edge
        let end_node_label =
            SearchHelpers::get_end_node_label(pattern_fragments, pattern_step_idx, config);

        // Process based on edge pattern type
        match edge_pattern {
            EdgePattern::Simple(simple_edge) => self.process_simple_pattern(
                *simple_edge,
                end_node_label,
                search_state,
                config,
                result,
            ),
            EdgePattern::VariableLengthSimple(var_length_par) => {
                let (simple_edge, repetitions) = var_length_par.as_ref();
                let mut variable_search = VariableLengthSearch::new(self.graph);
                let (found_match, pause_state) = variable_search.process_variable_pattern(
                    &mut self.search_states,
                    *simple_edge,
                    repetitions,
                    end_node_label,
                    search_state,
                    config,
                    result,
                    None,
                    &mut self.global_seen_simple,
                );

                if config.single_match && found_match {
                    return true; // Early return for match
                }

                if let Some(pause) = pause_state {
                    self.pause_states.push_back(pause);
                }
                false
            }
            EdgePattern::VariableLengthComplex(var_complex_par) => {
                let (fragments, repetitions) = var_complex_par.as_ref();
                let mut variable_search = VariableLengthSearch::new(self.graph);
                let (found_match, complex_pause_state) = variable_search.process_complex_pattern(
                    &mut self.search_states,
                    fragments,
                    repetitions,
                    end_node_label,
                    search_state,
                    config,
                    result,
                    None,
                    &mut self.global_seen_complex,
                );

                if config.single_match && found_match {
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
        result: &mut SearchResult,
    ) -> bool {
        let neighbors = SearchHelpers::find_matching_neighbors(
            self.graph,
            search_state,
            simple_edge,
            node_pattern,
            config.reverse,
        );

        for neighbor in neighbors {
            let found_match = self.handle_neighbor_match(
                neighbor,
                search_state,
                config.pattern.pattern_fragments.len(),
                search_state.pattern_step_idx,
                config.reverse,
                result,
            );
            if config.single_match && found_match {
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
        result: &mut SearchResult,
    ) -> bool {
        if SearchHelpers::is_pattern_complete(pattern_step_idx, pattern_length, reverse) {
            match result {
                SearchResult::Match(found_match) => *found_match = true,
                SearchResult::NodesWithLength(items) => {
                    items.push((neighbor, search_state.length + 1))
                }
                SearchResult::Nodes(items) => items.push(neighbor),
            }
            return true;
        }

        let new_step_idx = SearchHelpers::update_pattern_step(pattern_step_idx, reverse);
        let new_state = search_state.extend(neighbor, new_step_idx);
        self.search_states.push_back(new_state);
        false
    }
}
