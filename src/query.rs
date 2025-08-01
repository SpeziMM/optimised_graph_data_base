use rustc_hash::{FxHashMap, FxHashSet};

use crate::all_matches_search_engine::AllMatchesSearchEngine;
use crate::graph::Graph;
use crate::helpers::search_helpers::SearchConfig;
use crate::input_parsing::{Command, Pattern};
use crate::output_parsing;
use crate::single_match_search_engine::SingleMatchSearchEngine;

pub struct QueryEngine {
    graph: Graph,
}

impl QueryEngine {
    pub fn new(graph: Graph) -> Self {
        QueryEngine { graph }
    }

    /// Execute query commands
    pub fn execute_command(
        &self,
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
            Command::Startpoints(pattern_opt, contained_node_labels, contained_edge_labels) => {
                match pattern_opt {
                    None => output_parsing::parse_startpoints_results(Vec::new()),
                    Some(pattern) => {
                        let result = self.find_startpoints(pattern);
                        output_parsing::parse_startpoints_results(result)
                    }
                }
            }
            Command::Endpoints(pattern_opt, contained_node_labels, contained_edge_labels) => {
                match pattern_opt {
                    None => output_parsing::parse_endpoints_results(Vec::new()),
                    Some(pattern) => {
                        let result = self.find_endpoints(pattern);
                        output_parsing::parse_endpoints_results(result)
                    }
                }
            }
            Command::Pairs(pattern_opt, contained_node_labels, contained_edge_labels) => {
                match pattern_opt {
                    None => output_parsing::parse_pairs_results(Vec::new()),
                    Some(pattern) => {
                        let result = self.find_pairs(pattern);
                        output_parsing::parse_pairs_results(result)
                    }
                }
            }
            Command::Exit => String::new(),
        }
    }

    /// Find all startpoints that match the given pattern
    pub fn find_startpoints(&self, pattern: Pattern) -> Vec<usize> {
        let start_nodes = self.get_candidate_nodes(pattern.start_node.0);
        let mut result = Vec::new();
        let mut search_engine = SingleMatchSearchEngine::new(&self.graph);

        for &start_id in start_nodes {
            let config = SearchConfig {
                pattern: &pattern,
                reverse: false,
                end_node_label: None,
                algorithm: crate::helpers::search_helpers::SearchAlgorithm::DFS,
            };

            if search_engine.find_path(start_id, config) {
                result.push(start_id);
            }
        }

        debug_assert!(result.is_sorted());
        result
    }

    /// Find all endpoints that match the given pattern
    pub fn find_endpoints(&self, pattern: Pattern) -> Vec<usize> {
        let start_nodes = self.get_candidate_nodes(pattern.start_node.0);

        // Handle empty pattern case
        if pattern.pattern_fragments.is_empty() {
            return start_nodes.to_vec();
        }

        let end_node_label = pattern.pattern_fragments.last().unwrap().1.0;
        let end_nodes = self.get_candidate_nodes(end_node_label);
        let mut result = Vec::new();
        let mut search_engine = SingleMatchSearchEngine::new(&self.graph);

        for &end_id in end_nodes {
            let config = SearchConfig {
                pattern: &pattern,
                reverse: true,
                end_node_label: pattern.start_node.0,
                algorithm: crate::helpers::search_helpers::SearchAlgorithm::DFS,
            };

            if search_engine.find_path(end_id, config) {
                result.push(end_id);
            }
        }

        debug_assert!(result.is_sorted());
        result
    }

    /// Placeholder for pairs finding logic
    pub fn find_pairs(&self, pattern: Pattern) -> Vec<(usize, usize, usize)> {
        let start_nodes = self.get_candidate_nodes(pattern.start_node.0);
        let mut result = Vec::new();
        let mut search_engine = AllMatchesSearchEngine::new(&self.graph);

        for &start_id in start_nodes {
            let mut end_nodes: FxHashSet<usize> = FxHashSet::default();
            let mut lengths: FxHashMap<usize, usize> = FxHashMap::default();
            let config = SearchConfig {
                pattern: &pattern,
                reverse: false,
                end_node_label: None,
                algorithm: crate::helpers::search_helpers::SearchAlgorithm::BFS,
            };

            let results: Vec<(usize, usize)> = search_engine.find_all_paths(start_id, config);

            //Deduplicate results
            for (end_node, length) in &results {
                if !end_nodes.contains(end_node) {
                    end_nodes.insert(*end_node);
                    lengths.insert(*end_node, *length);
                } else if *length < *lengths.get(end_node).unwrap() {
                    lengths.insert(*end_node, *length);
                }
            }

            result.append(
                &mut lengths
                    .iter()
                    .map(|(node, length)| (start_id, *node, *length))
                    .collect(),
            );
        }
        result.dedup();
        result
    }

    /// Get candidate nodes based on label (or all nodes if no label)
    fn get_candidate_nodes(&self, node_label: Option<usize>) -> &[usize] {
        match node_label {
            Some(label) => self.graph.get_nodes_by_label(label),
            None => self.graph.get_all_node_ids(),
        }
    }
}
