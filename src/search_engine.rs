use crate::graph::{Edge, Graph};
use crate::input_parsing::{EdgePattern, Pattern, SimpleEdge};
use std::collections::HashSet;

#[derive(Debug, Clone)]
pub struct SearchState {
    pub current: usize,
    pub path: Vec<usize>,
    pub seen: HashSet<usize>,
    pub pattern_step_idx: usize,
}

#[derive(Debug, Clone)]
pub struct VariablePathState {
    pub current: usize,
    pub path: Vec<usize>,
    pub seen: HashSet<usize>,
}

/// Configuration for search operations
#[derive(Clone)]
pub struct SearchConfig<'a> {
    pub pattern: &'a Pattern,
    pub reverse: bool,
    pub end_node_label: &'a Option<String>,
}

impl SearchState {
    pub fn new(current: usize, pattern_step_idx: usize) -> Self {
        let mut seen = HashSet::new();
        seen.insert(current);
        SearchState {
            current,
            path: vec![current],
            seen,
            pattern_step_idx,
        }
    }

    pub fn create_initial(start_id: usize, pattern_length: usize, reverse: bool) -> Self {
        let pattern_step_idx = if reverse { pattern_length - 1 } else { 0 };
        Self::new(start_id, pattern_step_idx)
    }

    pub fn extend(&self, neighbor: usize, new_pattern_step_idx: usize) -> Self {
        let mut new_path = self.path.clone();
        new_path.push(neighbor);
        
        let mut new_seen = self.seen.clone();
        new_seen.insert(neighbor);
        
        SearchState {
            current: neighbor,
            path: new_path,
            seen: new_seen,
            pattern_step_idx: new_pattern_step_idx,
        }
    }
}

impl VariablePathState {
    pub fn new(current: usize, path: Vec<usize>, seen: HashSet<usize>) -> Self {
        VariablePathState { current, path, seen }
    }

    pub fn from_search_state(search_state: &SearchState) -> Self {
        VariablePathState {
            current: search_state.current,
            path: search_state.path.clone(),
            seen: search_state.seen.clone(),
        }
    }

    pub fn extend(&self, neighbor: usize) -> Self {
        let mut new_path = self.path.clone();
        new_path.push(neighbor);
        
        let mut new_seen = self.seen.clone();
        new_seen.insert(neighbor);
        
        VariablePathState::new(neighbor, new_path, new_seen)
    }
}

/// Reusable depth-first search engine
pub struct SearchEngine<'a> {
    graph: &'a Graph,
    search_stack: Vec<SearchState>,
}

impl<'a> SearchEngine<'a> {
    pub fn new(graph: &'a Graph) -> Self {
        Self {
            graph,
            search_stack: Vec::new(),
        }
    }

    /// Find a single path matching the pattern
    pub fn find_path(&mut self, start_id: usize, config: SearchConfig) -> Vec<usize> {
        if config.pattern.pattern_fragments.is_empty() {
            return vec![start_id];
        }

        self.initialize_search(start_id, config.pattern, config.reverse);
        self.execute_search(config)
    }

    /// Execute depth-first search with the given configuration
    fn execute_search(&mut self, config: SearchConfig) -> Vec<usize> {
        let mut result = Vec::new();

        while let Some(search_state) = self.search_stack.pop() {
            if self.process_search_state(&search_state, &config, &mut result) {
                return result;
            }
        }
        result
    }

    /// Initialize the search stack
    fn initialize_search(&mut self, start_id: usize, pattern: &Pattern, reverse: bool) {
        self.search_stack.clear();
        let initial_state = SearchState::create_initial(
            start_id,
            pattern.pattern_fragments.len(),
            reverse,
        );
        self.search_stack.push(initial_state);
    }

    /// Process a single search state
    fn process_search_state(
        &mut self,
        search_state: &SearchState,
        config: &SearchConfig,
        result: &mut Vec<usize>,
    ) -> bool {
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
                self.process_variable_pattern(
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
                self.process_complex_pattern(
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

    /// Remove the unused get_pattern_context method and update process_pattern_step
    fn process_simple_pattern(
        &mut self,
        simple_edge: &SimpleEdge,
        node_pattern: &Option<String>,
        search_state: &SearchState,
        config: &SearchConfig,
        result: &mut Vec<usize>,
    ) -> bool {
        let neighbors = self.find_matching_neighbors(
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
                result,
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
        result: &mut Vec<usize>,
    ) -> bool {
        if self.is_pattern_complete(pattern_step_idx, pattern_length, reverse) {
            result.extend_from_slice(&search_state.path);
            result.push(neighbor);
            return true;
        }

        let new_step_idx = self.update_pattern_step(pattern_step_idx, reverse);
        let new_state = search_state.extend(neighbor, new_step_idx);
        self.search_stack.push(new_state);
        false
    }

    /// Find neighbors that match the pattern criteria
    fn find_matching_neighbors(
        &self,
        search_state: &SearchState,
        simple_edge: &SimpleEdge,
        node_pattern: &Option<String>,
        reverse: bool,
    ) -> Vec<usize> {
        let edges = self.get_edges(search_state.current, reverse);
        let mut neighbors = Vec::new();

        for &edge_id in edges {
            let edge = self.graph.get_edge_by_id(edge_id);
            let neighbor = self.get_neighbor(edge, reverse);

            if !search_state.seen.contains(&neighbor)
                && self.edge_matches_pattern(edge, simple_edge)
                && self.node_matches_pattern(neighbor, node_pattern)
            {
                neighbors.push(neighbor);
            }
        }
        neighbors
    }

    /// Process variable length simple edge pattern
    fn process_variable_pattern(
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
                search_state,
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
        search_state: &SearchState,
        config: &SearchConfig,
        result: &mut Vec<usize>,
        variable_stack: &mut Vec<VariablePathState>,
    ) -> bool {
        let edges = self.get_edges(path_state.current, config.reverse).clone();
        
        for edge_id in edges {
            let edge = self.graph.get_edge_by_id(edge_id);
            let neighbor = self.get_neighbor(edge, config.reverse);

            if self.is_valid_variable_neighbor(path_state, neighbor, edge, simple_edge) {
                if self.try_complete_variable_pattern(
                    path_state,
                    neighbor,
                    node_pattern,
                    repetitions,
                    search_state,
                    config,
                    result,
                ) {
                    return true; 
                }

                self.try_extend_variable_path(
                    path_state,
                    neighbor,
                    repetitions,
                    variable_stack,
                );
            }
        }
        false
    }

    /// Check if a neighbor is valid for variable pattern processing
    fn is_valid_variable_neighbor(
        &self,
        path_state: &VariablePathState,
        neighbor: usize,
        edge: &Edge,
        simple_edge: &SimpleEdge,
    ) -> bool {
        !path_state.seen.contains(&neighbor) && self.edge_matches_pattern(edge, simple_edge)
    }

    /// Try to complete the variable pattern with the current neighbor
    fn try_complete_variable_pattern(
        &mut self,
        path_state: &VariablePathState,
        neighbor: usize,
        node_pattern: &Option<String>,
        repetitions: &crate::input_parsing::Repetions,
        search_state: &SearchState,
        config: &SearchConfig,
        result: &mut Vec<usize>,
    ) -> bool {
        if !self.node_matches_pattern(neighbor, node_pattern) {
            return false;
        }

        let current_reps = path_state.path.len();
        if current_reps < repetitions.min_count as usize {
            return false;
        }

        if self.is_final_pattern_step(search_state, config) {
            result.extend_from_slice(&path_state.path);
            result.push(neighbor);
            return true
        } else {
            self.add_to_main_search_stack(path_state, neighbor, search_state, config);
            return false
        }
    }

    /// Check if this is the final pattern step
    fn is_final_pattern_step(&self, search_state: &SearchState, config: &SearchConfig) -> bool {
        let pattern_length = config.pattern.pattern_fragments.len();
        self.is_pattern_complete(search_state.pattern_step_idx, pattern_length, config.reverse)
    }

    /// Add a new state to the main search stack for the next pattern step
    fn add_to_main_search_stack(
        &mut self,
        path_state: &VariablePathState,
        neighbor: usize,
        search_state: &SearchState,
        config: &SearchConfig,
    ) {
        let new_step_idx = self.update_pattern_step(search_state.pattern_step_idx, config.reverse);
        
        // Convert VariablePathState to SearchState for reusability
        let base_search_state = SearchState {
            current: path_state.current,
            path: path_state.path.clone(),
            seen: path_state.seen.clone(),
            pattern_step_idx: search_state.pattern_step_idx,
        };
        
        let new_state = self.create_extended_search_state(
            &base_search_state,
            neighbor,
            new_step_idx,
        );
        
        self.search_stack.push(new_state);
    }

    /// Try to extend the variable path if within bounds
    fn try_extend_variable_path(
        &self,
        path_state: &VariablePathState,
        neighbor: usize,
        repetitions: &crate::input_parsing::Repetions,
        variable_stack: &mut Vec<VariablePathState>,
    ) {
        if self.can_extend_variable_path(path_state, repetitions) {
            let extended_state = path_state.extend(neighbor);
            variable_stack.push(extended_state);
        }
    }

    /// Check if the variable path can be extended further
    fn can_extend_variable_path(
        &self,
        path_state: &VariablePathState,
        repetitions: &crate::input_parsing::Repetions,
    ) -> bool {
        !repetitions.is_upper_bounded() || path_state.path.len() < repetitions.max_count as usize
    }

    /// Process variable length complex pattern
    fn process_complex_pattern(
        &mut self,
        fragments: &Vec<(SimpleEdge, crate::input_parsing::Node)>,
        repetitions: &crate::input_parsing::Repetions,
        node_pattern: &Option<String>,
        search_state: &SearchState,
        config: &SearchConfig,
        result: &mut Vec<usize>,
    ) -> bool {
        let mut variable_stack = Vec::new();
        let initial_state = self.create_initial_complex_state(search_state, fragments, config.reverse);
        variable_stack.push((initial_state, 0)); // (state, repetition_count)

        while let Some((variable_search_state, reps)) = variable_stack.pop() {
            if self.process_complex_state(
                &variable_search_state,
                reps,
                fragments,
                repetitions,
                node_pattern,
                search_state,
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
        let initial_pattern_step = if reverse {
            fragments.len() - 1
        } else {
            0
        };
        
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
        original_search_state: &SearchState,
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
                original_search_state,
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
        original_search_state: &SearchState,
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
                original_search_state,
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
            let reset_step_idx = if reverse {
                fragments_len - 1
            } else {
                0
            };
            (new_rep, reset_step_idx)
        } else {
            let new_step_idx = self.update_pattern_step(current_step_idx, reverse);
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
        original_search_state: &SearchState,
        config: &SearchConfig,
        result: &mut Vec<usize>,
    ) -> bool {
        if new_rep < repetitions.min_count as usize 
            || !self.node_matches_pattern(neighbor, node_pattern) 
        {
            return false;
        }

        if self.is_final_pattern_step(original_search_state, config) {
            result.extend_from_slice(&variable_search_state.path);
            result.push(neighbor);
            true
        } else {
            self.add_complex_to_main_search_stack(
                variable_search_state,
                neighbor,
                original_search_state,
                config,
            );
            false
        }
    }

    /// Add complex pattern result to main search stack
    fn add_complex_to_main_search_stack(
        &mut self,
        variable_search_state: &SearchState,
        neighbor: usize,
        original_search_state: &SearchState,
        config: &SearchConfig,
    ) {
        let next_overall_step = self.update_pattern_step(
            original_search_state.pattern_step_idx,
            config.reverse,
        );
        
        let new_state = self.create_extended_search_state(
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
        if self.can_extend_complex_path(new_rep, repetitions) {
            let new_search_state = self.create_extended_search_state(
                variable_search_state,
                neighbor,
                new_pattern_step_idx,
            );
            variable_stack.push((new_search_state, new_rep));
        }
    }

    /// Check if complex path can be extended
    fn can_extend_complex_path(
        &self,
        new_rep: usize,
        repetitions: &crate::input_parsing::Repetions,
    ) -> bool {
        !repetitions.is_upper_bounded() || new_rep < repetitions.max_count as usize
    }

    /// Create an extended search state (reusable helper)
    fn create_extended_search_state(
        &self,
        base_state: &SearchState,
        neighbor: usize,
        new_pattern_step_idx: usize,
    ) -> SearchState {
        let mut new_path = base_state.path.clone();
        new_path.push(neighbor);
        
        let mut new_seen = base_state.seen.clone();
        new_seen.insert(neighbor);
        
        SearchState {
            current: neighbor,
            path: new_path,
            seen: new_seen,
            pattern_step_idx: new_pattern_step_idx,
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
        let is_last_step = self.is_pattern_complete(step_idx, fragments.len(), reverse);
        
        let (edge_pattern, node_pattern) = self.get_current_step_patterns(
            fragments,
            step_idx,
            end_node_pattern,
            reverse,
        );

        let mut neighbors = self.find_matching_neighbors(
            variable_search_state,
            edge_pattern,
            node_pattern,
            reverse,
        );

        if is_last_step {
            self.add_end_step_neighbors(
                &mut neighbors,
                variable_search_state,
                edge_pattern,
                fragments,
                reverse,
            );
        }

        (neighbors, is_last_step)
    }

    /// Get current step edge and node patterns
    fn get_current_step_patterns<'b>(
        &self,
        fragments: &'b Vec<(SimpleEdge, crate::input_parsing::Node)>,
        step_idx: usize,
        end_node_pattern: &'b Option<String>,
        reverse: bool,
    ) -> (&'b SimpleEdge, &'b Option<String>) {
        let edge_pattern = &fragments[step_idx].0;
        let node_pattern = if reverse {
            if step_idx == 0 {
                end_node_pattern
            } else {
                &fragments[step_idx - 1].1.0
            }
        } else {
            &fragments[step_idx].1.0
        };
        
        (edge_pattern, node_pattern)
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
        let first_node_pattern = self.get_first_node_pattern(fragments, reverse);
        let extra_neighbors = self.find_matching_neighbors(
            variable_search_state,
            edge_pattern,
            first_node_pattern,
            reverse,
        );
        neighbors.extend(extra_neighbors);
    }

    /// Get the first node pattern in fragments (reusable helper)
    fn get_first_node_pattern<'b>(
        &self,
        fragments: &'b Vec<(SimpleEdge, crate::input_parsing::Node)>,
        reverse: bool,
    ) -> &'b Option<String> {
        let pattern_node_idx = if reverse {
            fragments.len() - 1
        } else {
            0
        };
        &fragments[pattern_node_idx].1.0
    }


    // helper section 
    fn is_pattern_complete(&self, step_idx: usize, pattern_length: usize, reverse: bool) -> bool {
        if reverse {
            step_idx == 0
        } else {
            step_idx >= pattern_length - 1
        }
    }

    fn update_pattern_step(&self, step_idx: usize, reverse: bool) -> usize {
        if reverse { step_idx - 1 } else { step_idx + 1 }
    }

    fn get_edges(&self, node_id: usize, reverse: bool) -> &Vec<usize> {
        if reverse {
            self.graph.get_incoming_edges(node_id)
        } else {
            self.graph.get_outgoing_edges(node_id)
        }
    }

    fn get_neighbor(&self, edge: &Edge, reverse: bool) -> usize {
        if reverse { edge.start } else { edge.end }
    }

    pub fn edge_matches_pattern(&self, edge: &Edge, simple_edge: &SimpleEdge) -> bool {
        simple_edge.0.as_ref().map_or(true, |l| l == &edge.label)
    }

    pub fn node_matches_pattern(&self, neighbor: usize, node_pattern: &Option<String>) -> bool {
        node_pattern.as_ref()
            .map_or(true, |label| self.graph.node_has_label(neighbor, label))
    }
}
