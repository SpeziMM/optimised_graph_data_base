use crate::graph::Edge;
use crate::graph::Graph;
use crate::input_parsing::{self, Command, EdgePattern, Pattern, SimpleEdge};
use crate::output_parsing;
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
}

impl VariablePathState {
    pub fn new(current: usize, path: Vec<usize>, seen: HashSet<usize>) -> Self {
        VariablePathState {
            current,
            path,
            seen,
        }
    }

    pub fn from_search_state(search_state: &SearchState) -> Self {
        VariablePathState {
            current: search_state.current,
            path: search_state.path.clone(),
            seen: search_state.seen.clone(),
        }
    }
}

pub struct QueryEngine {
    graph: Graph,
    search_stack: Vec<SearchState>,
}

impl QueryEngine {
    pub fn new(graph: Graph) -> Self {
        QueryEngine {
            graph,
            search_stack: Vec::new(),
        }
    }

    /// execute query commands
    pub fn execute_command(&mut self, command: Command) -> String {
        match command {
            Command::GetParams => {
                output_parsing::parse_get_params_result(self.graph.get_parameters())
            }
            Command::GetNode(id) => {
                let node = self.graph.get_node_by_id(id);
                output_parsing::parse_get_node_results(id, node)
            }
            Command::GetEdge(id) => {
                let edge = self.graph.get_edge_by_id(id);
                output_parsing::parse_get_edge_results(id, edge)
            }
            Command::Startpoints(pattern) => {
                let result = self.find_startpoints(pattern);
                output_parsing::parse_startpoints_results(result)
            }
            Command::Endpoints(pattern) => {
                let result = self.find_endpoints(pattern);
                output_parsing::parse_endpoints_results(result)
            }
            Command::Pairs(pattern) => {
                let result = self.find_pairs(pattern);
                output_parsing::parse_pairs_results(result)
            }
            Command::Exit => String::new(),
        }
    }

    /// Find all paths in the graph that match the given pattern, for debugging purposes.
    pub fn find_paths(&mut self, pattern: &Pattern) -> Vec<Vec<usize>> {
        let start_node_label = pattern.start_node.0.clone();
        let mut result: Vec<Vec<usize>> = vec![];
      
        let possible_start_nodes: Vec<usize> =
            self.graph.get_nodes_by_label(&start_node_label.unwrap());

        for &start_id in &possible_start_nodes {
            let paths = self.find_path_matching_pattern(start_id, &pattern, None);
            if paths.is_empty() {
                continue; // No paths found for this start node
            }
            result.push(paths); // result bool
        }

        return result;
    }

    pub fn simple_edge_matches_pattern(&self, edge: &Edge, simple_edge: &SimpleEdge) -> bool {
        return simple_edge.0.as_ref().map_or(true, |l| l == &edge.label);
    }

    pub fn node_matches_pattern(
        &self,
        neighbor: usize,
        node_pattern_label: &Option<String>,
    ) -> bool {
        let label = node_pattern_label.as_ref();
        if label.is_none() {
            return true; // No label or value specified, matches any node
        }
        return self.graph.node_has_label(neighbor, label.unwrap());
    }

    fn update_pattern_step_index(pattern_step_idx: usize, reverse: bool) -> usize {
        if reverse {
            pattern_step_idx - 1
        } else {
            pattern_step_idx + 1
        }
    }

    fn is_last_pattern_step(pattern_step_idx: usize, pattern_length: usize, reverse: bool) -> bool {
        if reverse {
            pattern_step_idx == 0
        } else {
            pattern_step_idx >= pattern_length - 1
        }
    }

    /// Handle the found path, if length of the path matches the pattern length, add it to the result
    /// return true if a complete path was found
    fn handle_match_found(
        &mut self,
        neighbor: usize,
        search_state: &SearchState,
        pattern_step_idx: usize,
        pattern_length: usize,
        result: &mut Vec<usize>,
        reverse: bool,
    ) -> bool {
        // Found a complete path matching the pattern ?
        if Self::is_last_pattern_step(pattern_step_idx, pattern_length, reverse) {
            let mut complete_path = search_state.path.clone();
            complete_path.push(neighbor);
            result.extend(complete_path);
            return true;
        }
        let new_pattern_step_idx =
            Self::update_pattern_step_index(pattern_step_idx, reverse);

        // add node to current path
        let mut new_path = search_state.path.clone();
        new_path.push(neighbor);

        let mut new_seen = search_state.seen.clone();
        new_seen.insert(neighbor);

        self.search_stack.push(SearchState {
            current: neighbor,
            path: new_path,
            seen: new_seen,
            pattern_step_idx: new_pattern_step_idx,
        });
        return false; // Not a complete path yet
    }

    /// Get the edge pattern and the node label for the current pattern step
    /// If reverse is true, it will get the previous node label for the current step
    /// If pattern_step_idx is 0, it will use the last node label if reverse
    fn get_pattern_step<'a, T>(
        &self,
        pattern_fragments: &'a Vec<(T, input_parsing::Node)>,
        pattern_step_idx: usize,
        last_node_label: &'a Option<String>,
        reverse: bool,
    ) -> (&'a T, &'a Option<String>) {
        debug_assert!(
            pattern_step_idx < pattern_fragments.len(),
            "Pattern step index out of bounds"
        );
        let node_pattern = if reverse {
            if pattern_step_idx == 0 {
                last_node_label
            } else {
                &pattern_fragments[pattern_step_idx - 1].1.0
            }
        } else {
            &pattern_fragments[pattern_step_idx].1.0
        };
        let fragment_pattern = &pattern_fragments[pattern_step_idx].0;
        (fragment_pattern, node_pattern)
    }

    /// Process the current edge pattern and return true if a complete path was found
    fn process_edge_pattern(
        &mut self,
        edge_pattern: &EdgePattern,
        node_pattern: &Option<String>,
        search_state: &SearchState,
        pattern_length: usize,
        result: &mut Vec<usize>,
        reverse: bool,
    ) -> bool {
        match edge_pattern {
            EdgePattern::Simple(simple_edge) => {
                self.process_matching_neighbors(
                    pattern_length,
                    result,
                    node_pattern,
                    simple_edge,
                    search_state,
                    reverse,
                )
            }
            EdgePattern::VariableLengthSimple(var_length_simple_par) => {
                let (simple_edge, repetitions) = var_length_simple_par.as_ref();
                debug_assert!(
                    !repetitions.is_upper_bounded() || repetitions.max_count > 0,
                    "Variable length simple edge pattern must have a positive max count"
                );
                self.search_paths_with_repetition_range(
                    search_state,
                    simple_edge,
                    node_pattern,
                    repetitions,
                    result,
                    pattern_length,
                    reverse,
                )
            }
            EdgePattern::VariableLengthComplex(_var_length_complex_par) => {
                let (patternfragments, repetitions) = _var_length_complex_par.as_ref();
                debug_assert!(
                    !repetitions.is_upper_bounded() || repetitions.max_count > 0,
                    "Variable length simple edge pattern must have a positive max count"
                );

                self.search_paths_with_complex_repetition_range(
                    search_state,
                    patternfragments,
                    node_pattern,
                    repetitions,
                    result,
                    pattern_length,
                    reverse,
                )
            }
        }
    }

    fn get_pattern_step_idx_initial(
        pattern_frag_length: usize,
        reverse: bool,
    ) -> usize {
        if reverse {
            pattern_frag_length - 1
        } else {
            0
        }
    }     

    /// find a path starting from a given node id mathching the given pattern
    /// If the pattern has no fragments, return the start node as a valid path
    /// if reverse_with_end_node (&Option<String>) is specified, search will be reversed, starting from start node (which should be a possible end node),
    /// ending at node with the label specified in the Option<String>
    fn find_path_matching_pattern(
        &mut self,
        start_id: usize,
        pattern: &Pattern,
        reverse_with_end_node: Option<&Option<String>>,
    ) -> Vec<usize> {
        let reverse = reverse_with_end_node.is_some();

        if pattern.pattern_fragments.is_empty() {
            // If the pattern has no fragments, return the start node as a valid path
            return vec![start_id];
        }
        let mut result: Vec<usize> = vec![];

        let last_node_label = if reverse {
            reverse_with_end_node.unwrap()
        } else {
            &None
        };

        // Clear the stack and initialize with start state
        self.search_stack.clear();
        self.search_stack.push(SearchState {
            current: start_id,
            path: vec![start_id],
            seen: {
                let mut hs = HashSet::new();
                hs.insert(start_id);
                hs
            },
            pattern_step_idx: Self::get_pattern_step_idx_initial(
                pattern.pattern_fragments.len(),
                reverse,
            ),
        });
        // search in dfs stack
        while let Some(search_state) = self.search_stack.pop() {
            debug_assert!(
                search_state.pattern_step_idx < pattern.pattern_fragments.len(),
                "Pattern step index out of bounds, pattern idx shouldnt be in stack"
            );
            let (edge_pattern, node_pattern) = self.get_pattern_step(
                &pattern.pattern_fragments,
                search_state.pattern_step_idx,
                last_node_label,
                reverse,
            );

            let result_found = self.process_edge_pattern(
                edge_pattern,
                node_pattern,
                &search_state,
                pattern.pattern_fragments.len(),
                &mut result,
                reverse,
            );
            if result_found {
                // If a complete path was found, we can stop exploring this graph
                return result;
            }
        }
        result
    }

    fn get_edges_by_id(&self, node_id: usize, reverse: bool) -> &Vec<usize> {
        if reverse {
            self.graph.get_incoming_edges(node_id)
        } else {
            self.graph.get_outgoing_edges(node_id)
        }
    }

    fn get_neighbor_of_edge(edge: &Edge, reverse: bool) -> usize {
        if reverse { edge.start } else { edge.end }
    }

    /// Find all matching neighbors for the current search state
    fn find_matching_neighbors(
        &self,
        node_pattern_label: &Option<String>,
        simple_edge: &SimpleEdge,
        search_state: &SearchState,
        reverse: bool,
    ) -> Vec<usize> {
        let edges = self.get_edges_by_id(search_state.current, reverse).clone();
        let mut matching_neighbors = Vec::new();
        
        for edge_id in edges {
            let edge = self.graph.get_edge_by_id(edge_id);
            let neighbor = Self::get_neighbor_of_edge(edge, reverse);
            
            if !search_state.seen.contains(&neighbor) {
                if self.simple_edge_matches_pattern(edge, simple_edge)
                    && self.node_matches_pattern(neighbor, node_pattern_label)
                {
                    matching_neighbors.push(neighbor);
                }
            }
        }
        
        matching_neighbors
    }

    /// Process matching neighbors and handle the search continuation
    fn process_matching_neighbors(
        &mut self,
        pattern_length: usize,
        result: &mut Vec<usize>,
        node_pattern_label: &Option<String>,
        simple_edge: &SimpleEdge,
        search_state: &SearchState,
        reverse: bool,
    ) -> bool {
        let matching_neighbors = self.find_matching_neighbors(
            node_pattern_label,
            simple_edge,
            search_state,
            reverse,
        );

        for neighbor in matching_neighbors {
            let result_found = self.handle_match_found(
                neighbor,
                search_state,
                search_state.pattern_step_idx,
                pattern_length,
                result,
                reverse,
            );
            if result_found {
                // If a complete path was found, we can stop exploring this graph
                return true;
            }
        }
        
        false
    }

    /// Check if the path length is within the allowed bounds for continuation
    fn is_path_length_valid_for_continuation(
        path_length: usize,
        repetitions: &input_parsing::Repetions,
    ) -> bool {
        !repetitions.is_upper_bounded() 
            || (path_length - 1 < (repetitions.max_count as usize - 1))
    }

    
    /// Handle a potential end match for variable length search
    /// If the current repetitions are within the allowed range, it adds the path to the stack
    /// If the path is complete it returns true to stop further exploration, otherwise returns false
    fn handle_potential_end_match_variable_length(
        &mut self,
        neighbor: usize,
        temp_search_state: SearchState,
        current_reps: usize,
        repetitions: &input_parsing::Repetions,
        pattern_length: usize, // pattern length of the general pattern not of variable pattern
        pattern_step_idx: usize, // pattern step index of general pattern not of variable pattern
        result: &mut Vec<usize>,
        reverse: bool,
    ) -> bool {
        debug_assert!(
            !repetitions.is_upper_bounded()
                || current_reps  <= repetitions.max_count as usize,
            "too long path should not be in stack path: {:?}",
            temp_search_state.path
        );
        
        // Check if the path length is within the specified range
        if current_reps >= repetitions.min_count as usize {
            // Found a valid path - create a SearchState for this
            let result_found = self.handle_match_found(
                neighbor,
                &temp_search_state,
                pattern_step_idx,
                pattern_length,
                result,
                reverse,
            );
            return result_found;
        }
        false // Continue searching
    }

    /// Process a single edge in variable length search
    fn process_variable_length_edge(
        &mut self,
        edge_id: usize,
        path_state: &VariablePathState,
        pattern_step_idx: usize,
        simple_edge: &SimpleEdge,
        end_node: &Option<String>,
        repetitions: &input_parsing::Repetions,
        pattern_length: usize,
        result: &mut Vec<usize>,
        reverse: bool,
        variable_path_stack: &mut Vec<VariablePathState>,
    ) -> bool {
        let edge = self.graph.get_edge_by_id(edge_id);
        let neighbor = Self::get_neighbor_of_edge(edge, reverse);

        if path_state.seen.contains(&neighbor) || !self.simple_edge_matches_pattern(edge, simple_edge) {
            return false; // Skip this edge
        }

        // Check if this neighbor matches the end node pattern
        if self.node_matches_pattern(neighbor, end_node) {
            let temp_search_state = SearchState {
                current: path_state.current,
                path: path_state.path.clone(),
                seen: path_state.seen.clone(),
                pattern_step_idx: pattern_step_idx,
            };
            if  self.handle_potential_end_match_variable_length(
                neighbor, temp_search_state, path_state.path.len(), repetitions, 
                pattern_length, pattern_step_idx, result, reverse
            ) {
                return true; // Complete path found
            }
        }

        // Check if we can continue extending the path
        if Self::is_path_length_valid_for_continuation(path_state.path.len(), repetitions) {
            let mut new_path = path_state.path.clone();
            new_path.push(neighbor);

            let mut new_seen = path_state.seen.clone();
            new_seen.insert(neighbor);
            variable_path_stack.push(VariablePathState::new(neighbor, new_path, new_seen));
        }

        false // Continue processing
    }

    /// Finds paths of variable length based on the given simple edge and repetitions
    /// If the path length is within the specified range, it adds the path to the stack
    /// it searches for all possible paths that match the pattern
    /// If a complete path is found, it returns true to stop further exploration, otherwise returns false
    fn search_paths_with_repetition_range(
        &mut self,
        search_state: &SearchState,
        simple_edge: &SimpleEdge,
        end_node: &Option<String>,
        repetitions: &input_parsing::Repetions,
        result: &mut Vec<usize>,
        pattern_length: usize,
        reverse: bool,
    ) -> bool {
        let mut variable_path_stack: Vec<VariablePathState> = Vec::new();
        variable_path_stack.push(VariablePathState::from_search_state(search_state));

        while let Some(path_state) = variable_path_stack.pop() {
            let edges = self.get_edges_by_id(path_state.current, reverse).clone();
            for edge_id in edges {
                if self.process_variable_length_edge(
                    edge_id, &path_state, search_state.pattern_step_idx,
                    simple_edge, end_node, repetitions, pattern_length,
                    result, reverse, &mut variable_path_stack
                ) {
                    return true; // Complete path found  
                }
            }
        }
        false // No complete path found
    }

    /// Get all neighbors that match the current pattern step, including extra neighbors for last step
    fn get_neighbors_for_complex_pattern_step(
        &self,
        variable_search_state: &SearchState,
        patternfragments: &Vec<(SimpleEdge, input_parsing::Node)>,
        node_pattern: &Option<String>,
        reverse: bool,
    ) -> (Vec<usize>, bool) {
        let (edge_pattern, variable_node_pattern) = self.get_pattern_step(
            patternfragments,
            variable_search_state.pattern_step_idx,
            node_pattern,
            reverse,
        );

        let mut neighbors = self.find_matching_neighbors(
            variable_node_pattern,
            edge_pattern,
            variable_search_state,
            reverse,
        );

        let is_last_pattern_step = Self::is_last_pattern_step(
            variable_search_state.pattern_step_idx,
            patternfragments.len(),
            reverse,
        );

        if is_last_pattern_step {
            let pattern_node_idx = Self::get_pattern_step_idx_initial(patternfragments.len(), reverse);
            let node_pattern = &patternfragments[pattern_node_idx].1.0;
            let extra_neighbors = self.find_matching_neighbors(
                node_pattern,
                edge_pattern,
                variable_search_state,
                reverse,
            );
            neighbors.extend(extra_neighbors);
        }

        (neighbors, is_last_pattern_step)
    }

    /// Process a single neighbor in complex variable length pattern
    fn process_complex_pattern_neighbor(
        &mut self,
        neighbor: usize,
        variable_search_state: &SearchState,
        reps: usize,
        is_last_pattern_step: bool,
        repetitions: &input_parsing::Repetions,
        patternfragments_len: usize,
        original_pattern_step_idx: usize,
        result: &mut Vec<usize>,
        reverse: bool,
        variable_path_stack: &mut Vec<(SearchState, usize)>,
    ) -> bool {
        let mut variable_search_state_clone = variable_search_state.clone();
        let mut new_rep = reps;
        let new_pattern_step_idx;

        if is_last_pattern_step {
            new_rep += 1;
            if self.handle_potential_end_match_variable_length(
                neighbor,
                variable_search_state.clone(),
                new_rep,
                repetitions,
                patternfragments_len,
                original_pattern_step_idx,
                result,
                reverse,
            ) {
                return true; // Complete path found
            }
            new_pattern_step_idx = 0; // Reset for next repetition
        } else {
            new_pattern_step_idx = Self::update_pattern_step_index(
                variable_search_state_clone.pattern_step_idx,
                reverse,
            );
        }

        if Self::is_path_length_valid_for_continuation(new_rep, repetitions) {
            variable_search_state_clone.current = neighbor;
            variable_search_state_clone.path.push(neighbor);
            variable_search_state_clone.seen.insert(neighbor);
            variable_search_state_clone.pattern_step_idx = new_pattern_step_idx;
            variable_path_stack.push((variable_search_state_clone, new_rep));
        }

        false
    }

    /// Searches for paths with complex variable length patterns
    fn search_paths_with_complex_repetition_range(
        &mut self,
        search_state: &SearchState,
        patternfragments: &Vec<(SimpleEdge, input_parsing::Node)>,
        node_pattern: &Option<String>,
        repetitions: &input_parsing::Repetions,
        result: &mut Vec<usize>,
        _pattern_length: usize,
        reverse: bool,
    ) -> bool {
        let mut variable_path_stack: Vec<(SearchState, usize)> = Vec::new();
        let mut search_state = search_state.clone();
        let original_pattern_step_idx = search_state.pattern_step_idx;
        
        search_state.pattern_step_idx = Self::get_pattern_step_idx_initial(
            patternfragments.len(),
            reverse,
        );
        variable_path_stack.push((search_state, 0));

        while let Some((variable_search_state, reps)) = variable_path_stack.pop() {
            let (neighbors, is_last_pattern_step) = self.get_neighbors_for_complex_pattern_step(
                &variable_search_state,
                patternfragments,
                node_pattern,
                reverse,
            );

            for neighbor in neighbors {
                if self.process_complex_pattern_neighbor(
                    neighbor,
                    &variable_search_state,
                    reps,
                    is_last_pattern_step,
                    repetitions,
                    patternfragments.len(),
                    original_pattern_step_idx,
                    result,
                    reverse,
                    &mut variable_path_stack,
                ) {
                    return true; // Complete path found
                }
            }
        }
        
        false
    }

    pub fn find_startpoints(&mut self, pattern: Pattern) -> Vec<usize> {
        let start_node_label = pattern.start_node.0.clone();
        let mut result: Vec<usize> = vec![];

        // optimization idea try to search backwards in none label case
        let possible_start_nodes: Vec<usize> = self.get_nodes_by_label(start_node_label);


        for &start_id in &possible_start_nodes {
            let paths = self.find_path_matching_pattern(start_id, &pattern, None);
            if paths.is_empty() {
                continue; // No paths found for this start node
            }
            result.push(start_id);
        }

        return result;
    }

    pub fn find_endpoints(&mut self, pattern: Pattern) -> Vec<usize> {
        let start_node_label = pattern.start_node.0.clone();
       
        let mut result: Vec<usize> = vec![];

        let possible_start_nodes: Vec<usize> = self.get_nodes_by_label(start_node_label);

        // empty pattern case
        if pattern.pattern_fragments.len() == 0 {
            for &start_id in &possible_start_nodes {
                result.push(start_id);
            }
            return result;
        }
        
        let end_node_label = pattern.pattern_fragments.last().unwrap().1.0.clone();
        
        // optimization idea try to search forwards in none label case
        let possible_end_nodes: Vec<usize> = self.get_nodes_by_label(end_node_label);

        for &end_id in &possible_end_nodes {
            let paths =
                self.find_path_matching_pattern(end_id, &pattern, Some(&pattern.start_node.0));
            if paths.is_empty() {
                continue; // No paths found for this end node
            }
            result.push(end_id);
        }
        return result;
    }

    fn get_nodes_by_label(&mut self, given_node_label: Option<String>) -> Vec<usize> {
        let possible_start_nodes: Vec<usize> =
            if given_node_label.is_none() {
                self.graph.get_all_node_ids()
            } else {
                self.graph.get_nodes_by_label(&given_node_label.unwrap())
            };
        possible_start_nodes
    }
    
    fn find_pairs(&self, _pattern: Pattern) -> Vec<(usize, usize, u32)> {
        // Implement the logic to find pairs based on the pattern
        // This is a placeholder implementation
        todo!("Implement pairs finding logic")
    }
}
