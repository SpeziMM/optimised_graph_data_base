
use rustc_hash::{FxHashMap};

use crate::graph::Graph;
use crate::helpers::search_helpers::{SearchConfig, SearchHelpers};
use crate::parsing::input_parsing::{Command, EdgePattern, Pattern, SimpleEdge};
use crate::parsing::output_parsing;
use crate::search::search_engine::SearchEngine;

pub struct QueryEngine {
    graph: Graph,
}

impl QueryEngine {
    pub fn new(graph: Graph) -> Self {
        QueryEngine { graph }
    }

    /// Execute query commands
    pub fn execute_command(
        &mut self,
        command: Command,
        node_labels: &[String],
        edge_labels: &[String],
    ) -> String {
        match command {
            Command::GetParams => {
                output_parsing::parse_get_params_result(self.graph.get_parameters())
            }
            Command::GetNode(id) => {
                let node = self.graph.get_node_by_id(id);
                output_parsing::parse_get_node_results(id, node, node_labels)
            }
            Command::GetEdge(id) => {
                let edge = self.graph.get_edge_by_id(id);
                output_parsing::parse_get_edge_results(id, edge, &edge_labels[edge.label])
            }
            Command::Startpoints(pattern_opt) => {
                match pattern_opt {
                    None => output_parsing::parse_startpoints_results(Vec::new()),
                    Some(pattern) => {
                        let result = self.find_startpoints(
                            pattern,
                        );
                        output_parsing::parse_startpoints_results(result)
                    }
                }
            }
            Command::Endpoints(pattern_opt,) => {
                match pattern_opt {
                    None => output_parsing::parse_endpoints_results(Vec::new()),
                    Some(pattern) => {
                        let result = self.find_endpoints(
                            pattern,
                        );
                        output_parsing::parse_endpoints_results(result)
                    }
                }
            }
            Command::Pairs(pattern_opt,) => {
                match pattern_opt {
                    None => output_parsing::parse_pairs_results(Vec::new()),
                    Some(pattern) => {
                        let result =
                            self.find_pairs(pattern,);
                        output_parsing::parse_pairs_results(result)
                    }
                }
            }
            Command::Exit => String::new(),
        }
    }

    /// Find all startpoints that match the given pattern
    pub fn find_startpoints(
        &mut self,
        pattern: Pattern,
    ) -> Vec<usize> {
        let mut node_label_information = Vec::new();
        if !SearchHelpers::pattern_contains_variable_length(&pattern)
            && pattern.pattern_fragments.len() > 1
        {
            node_label_information = self.find_node_labels_in_pattern(&pattern, false);
        }

        let start_nodes = self.get_candidate_nodes(pattern.start_node.0);
        let mut result = Vec::new();
        let mut search_engine = SearchEngine::new(&self.graph);

        for &start_id in start_nodes {
            let config = SearchConfig {
                pattern: &pattern,
                reverse: false,
                single_match: true,
                end_node_label: None,
                algorithm: crate::helpers::search_helpers::SearchAlgorithm::DFS,
            };

            if search_engine.find_match(start_id, &node_label_information, config) {
                result.push(start_id);
            }
        }

        debug_assert!(result.is_sorted());
        result
    }

    /// Find all endpoints that match the given pattern
    pub fn find_endpoints(
        &mut self,
        pattern: Pattern,
    ) -> Vec<usize> {
        // Check if we should use the optimization:
        // - Last node isn't specified (end of pattern has no label)
        // - First node label is specified and occurs in less than 1/5 of all nodes
        let last_node_unspecified = pattern.pattern_fragments.is_empty()
            || pattern.pattern_fragments.last().unwrap().1.0.is_none();

        let first_node_rare = if let Some(start_label) = pattern.start_node.0 {
            let start_label_frequency = self.graph.get_nodes_by_label(start_label).len();
            let total_nodes = self.graph.get_parameters().0;
            start_label_frequency < total_nodes / 5
        } else {
            false
        };

        let contains_var_length = SearchHelpers::pattern_contains_variable_length(&pattern);

        // Use optimization: search from start nodes to find all endpoints
        if last_node_unspecified && first_node_rare && contains_var_length {
            let start_nodes = self.get_candidate_nodes(pattern.start_node.0);
            let mut result = Vec::new();
            let mut search_engine = SearchEngine::new(&self.graph);

            for &start_id in start_nodes {
                let config = SearchConfig {
                    pattern: &pattern,
                    reverse: false,
                    single_match: false,  // Find all matches, not just one
                    end_node_label: None, // No specific end node label
                    algorithm: crate::helpers::search_helpers::SearchAlgorithm::BFS,
                };

                let mut endpoints = search_engine.find_nodes(start_id, &Vec::new(), config);
                result.append(&mut endpoints);
            }

            result.sort_unstable();
            result.dedup();
            return result;
        }

        // Original implementation for other cases
        if pattern.pattern_fragments.is_empty() {
            return self.get_candidate_nodes(pattern.start_node.0).to_vec();
        }

        let mut node_label_information = Vec::new();
        if !contains_var_length && pattern.pattern_fragments.len() > 1 {
            node_label_information = self.find_node_labels_in_pattern(&pattern, true);
        }

        let end_node_label = pattern.pattern_fragments.last().unwrap().1.0;
        let end_nodes = self.get_candidate_nodes(end_node_label);
        let mut result = Vec::new();
        let mut search_engine = SearchEngine::new(&self.graph);

        for &end_id in end_nodes {
            let config = SearchConfig {
                pattern: &pattern,
                reverse: true,
                single_match: true,
                end_node_label: pattern.start_node.0,
                algorithm: crate::helpers::search_helpers::SearchAlgorithm::DFS,
            };

            if search_engine.find_match(end_id, &node_label_information, config) {
                result.push(end_id);
            }
        }

        debug_assert!(result.is_sorted());
        result
    }

    /// Find pairs with optimization to start from rarest label
    pub fn find_pairs(
        &mut self,
        pattern: Pattern,
    ) -> Vec<(usize, usize, usize)> {
        // Check if we should start from the end node (if it's rarer than start node)
        let start_node_freq = if let Some(start_label) = pattern.start_node.0 {
            self.graph.get_nodes_by_label(start_label).len()
        } else {
            usize::MAX
        };

        let end_node_freq = if !pattern.pattern_fragments.is_empty() {
            if let Some(end_label) = pattern.pattern_fragments.last().unwrap().1.0 {
                self.graph.get_nodes_by_label(end_label).len()
            } else {
                usize::MAX
            }
        } else {
            usize::MAX
        };

        let last_edge = if !pattern.pattern_fragments.is_empty() {
            &pattern.pattern_fragments.last().unwrap().0
        } else {
            &EdgePattern::Simple(SimpleEdge(None))
        };
        let is_simple_with_label = matches!(last_edge, EdgePattern::Simple(SimpleEdge(Some(_))));

        // Determine if we should search from end to start (reverse)
        let use_reverse = end_node_freq < start_node_freq && is_simple_with_label;
        let contains_var_length = SearchHelpers::pattern_contains_variable_length(&pattern);

        if use_reverse && contains_var_length {
            // Search from end nodes backward to find start nodes
            let end_nodes = if !pattern.pattern_fragments.is_empty() {
                self.get_candidate_nodes(pattern.pattern_fragments.last().unwrap().1.0)
            } else {
                self.get_candidate_nodes(pattern.start_node.0)
            };

            let mut start_end_pairs: FxHashMap<(usize, usize), usize> = FxHashMap::default();
            let mut search_engine = SearchEngine::new(&self.graph);

            for &end_id in end_nodes {
                let config = SearchConfig {
                    pattern: &pattern,
                    reverse: true, // Search backwards
                    single_match: false,
                    end_node_label: pattern.start_node.0, // Look for start node label
                    algorithm: crate::helpers::search_helpers::SearchAlgorithm::BFS,
                };

                let results: Vec<(usize, usize)> =
                    search_engine.find_nodes_with_length(end_id, &Vec::new(), config);

                // Deduplicate and keep minimum distance for each (start_node, end_id) pair
                for (start_node, length) in results {
                    let key = (start_node, end_id);
                    match start_end_pairs.get(&key) {
                        Some(&existing_length) => {
                            if length < existing_length {
                                start_end_pairs.insert(key, length);
                            }
                        }
                        None => {
                            start_end_pairs.insert(key, length);
                        }
                    }
                }
            }

            // Convert HashMap to result vector
            let mut result: Vec<(usize, usize, usize)> = start_end_pairs
                .into_iter()
                .map(|((start_node, end_node), length)| (start_node, end_node, length))
                .collect();

            result.sort_unstable();
            return result;
        }

        // Default: search from start nodes
        let mut node_label_information = Vec::new();
        if !SearchHelpers::pattern_contains_variable_length(&pattern)
            && pattern.pattern_fragments.len() > 1
        {
            node_label_information = self.find_node_labels_in_pattern(&pattern, false);
        }

        let start_nodes = self.get_candidate_nodes(pattern.start_node.0);
        let mut search_engine = SearchEngine::new(&self.graph);

        let mut start_end_pairs: FxHashMap<(usize, usize), usize> = FxHashMap::default();

        for &start_id in start_nodes {
            let config = SearchConfig {
                pattern: &pattern,
                reverse: false,
                single_match: false,
                end_node_label: None,
                algorithm: crate::helpers::search_helpers::SearchAlgorithm::BFS,
            };

            let results: Vec<(usize, usize)> =
                search_engine.find_nodes_with_length(start_id, &node_label_information, config);

            // Deduplicate and keep minimum distance for each (start_id, end_node) pair
            for (end_node, length) in results {
                let key = (start_id, end_node);
                match start_end_pairs.get(&key) {
                    Some(&existing_length) => {
                        if length < existing_length {
                            start_end_pairs.insert(key, length);
                        }
                    }
                    None => {
                        start_end_pairs.insert(key, length);
                    }
                }
            }
        }

        // Convert HashMap to result vector
        let mut result: Vec<(usize, usize, usize)> = start_end_pairs
            .into_iter()
            .map(|((start_node, end_node), length)| (start_node, end_node, length))
            .collect();

        result.sort_unstable();
        result
    }

    /// Get candidate nodes based on label (or all nodes if no label)
    fn get_candidate_nodes(&self, node_label: Option<usize>) -> &[usize] {
        match node_label {
            Some(label) => self.graph.get_nodes_by_label(label),
            None => self.graph.get_all_node_ids(),
        }
    }

    /// Finds the rarest label in the pattern and the indices at which it occurs.
    /// Does not work with patterns that contain variable length complex Edgepatterns
    fn find_node_labels_in_pattern(
        &mut self,
        pattern: &Pattern,
        reverse: bool,
    ) -> Vec<Option<usize>> {
        let mut result = Vec::new();
        if pattern.start_node.0.is_some() {
            //Safety: Checked if it is Some
            let label = unsafe { pattern.start_node.0.unwrap_unchecked() };
            self.graph.calculate_node_to_label_distances(label, reverse);
        }
        result.push(pattern.start_node.0);
        for (_, node) in &pattern.pattern_fragments {
            if node.0.is_some() {
                //Safety: Checked if it is Some
                let label: usize = unsafe { node.0.unwrap_unchecked() };
                self.graph.calculate_node_to_label_distances(label, reverse);
            }
            result.push(node.0);
        }

        result
    }
}
