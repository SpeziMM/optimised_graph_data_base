use rustc_hash::{FxHashMap, FxHashSet};

use crate::search::search_engine::{self, SearchEngine};
use crate::graph::Graph;
use crate::helpers::search_helpers::SearchConfig;
use crate::parsing::input_parsing::{Command, EdgePattern, Node, Pattern};
use crate::parsing::output_parsing;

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
        let mut search_engine = SearchEngine::new(&self.graph);

        for &start_id in start_nodes {
            let config = SearchConfig {
                pattern: &pattern,
                reverse: false,
                single_match: true,
                end_node_label: None,
                algorithm: crate::helpers::search_helpers::SearchAlgorithm::DFS,
            };

            if search_engine.find_match(start_id, config) {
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
        let mut search_engine = SearchEngine::new(&self.graph);

        for &end_id in end_nodes {
            let config = SearchConfig {
                pattern: &pattern,
                reverse: true,
                single_match: true,
                end_node_label: pattern.start_node.0,
                algorithm: crate::helpers::search_helpers::SearchAlgorithm::DFS,
            };

            if search_engine.find_match(end_id, config) {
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
        let mut search_engine = SearchEngine::new(&self.graph);

        for &start_id in start_nodes {
            let mut end_nodes: FxHashSet<usize> = FxHashSet::default();
            let mut lengths: FxHashMap<usize, usize> = FxHashMap::default();
            let config = SearchConfig {
                pattern: &pattern,
                reverse: false,
                single_match: false,
                end_node_label: None,
                algorithm: crate::helpers::search_helpers::SearchAlgorithm::BFS,
            };

            let results: Vec<(usize, usize)> = search_engine.find_nodes_with_length(start_id, config);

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

    fn get_candidate_nodes_considering_rarest_label(&self, pattern: Pattern, node_labels: Vec<usize>) -> Vec<usize> {
        let rarest_label = self.find_rarest_node_label(node_labels);
        //Nodes having the rarest label
        let label_nodes = self.get_candidate_nodes(Some(rarest_label));
        let sub_pattern = self.find_subpattern_before_label(rarest_label, &pattern);

        let mut search_engine = SearchEngine::new(&self.graph);
        //All the start_points, that are reachable from the nodes with the rarest_label
        let mut start_points = Vec::new();
        for node in label_nodes {
            let start_config = SearchConfig {
                pattern: &sub_pattern,
                single_match: false,
                reverse: true,
                algorithm: crate::helpers::search_helpers::SearchAlgorithm::BFS,
                end_node_label: None,
            };
            let mut result = search_engine.find_nodes(*node, start_config);
            start_points.append(&mut result);
        }
        start_points.dedup();
        start_points
    }

    //Finds the subpattern before the first occurence of a label in the pattern
    //If the label is not inside the pattern, the whole pattern is returned
    fn find_subpattern_before_label(&self, label: usize, pattern: &Pattern) -> Pattern {
        if pattern.start_node.0.is_some_and(|start_label| start_label == label) {
            return Pattern {
                start_node: pattern.start_node,
                pattern_fragments: vec![],
            };
        }

        let mut pattern_fragments: Vec<(EdgePattern, Node)> = Vec::new();

        for (edge_pattern, node) in &pattern.pattern_fragments {
            if let EdgePattern::VariableLengthComplex(variable_pattern) = edge_pattern {
                //Check if the label appears somewhere within the complex pattern
                let (steps, _) = *variable_pattern.to_owned();
                //Array for storing the pattern steps inside the variable length complex pattern if the label is contained somewhere within the complex pattern
                let mut variable_pattern_steps: Vec<(EdgePattern, Node)> = Vec::new();
                for (edge, node) in steps {
                    if node.0.is_some_and(|node_label| node_label == label) {
                        pattern_fragments.append(&mut variable_pattern_steps);
                        pattern_fragments.push((EdgePattern::Simple(edge), node));
                        break;
                    } else {
                        variable_pattern_steps.push((EdgePattern::Simple(edge), node));
                    }
                }
            }
            
            if node.0.is_some_and(|node_label| node_label == label) {
                pattern_fragments.push((edge_pattern.clone(), *node));
                break;
            }

            pattern_fragments.push((edge_pattern.clone(), *node));
        }

        Pattern {
            start_node: pattern.start_node,
            pattern_fragments: pattern_fragments,
        }
    }

    // Find rarest node label
    fn find_rarest_node_label(&self, node_labels: Vec<usize>) -> usize {
        debug_assert!(!node_labels.is_empty());
        let mut rarest_label = node_labels[0];
        let mut rarest_label_frequency = self.graph.get_nodes_by_label(rarest_label).len();
        for label in node_labels {
            let label_frequency = self.graph.get_nodes_by_label(label).len();
            if label_frequency < rarest_label_frequency {
                rarest_label = label;
                rarest_label_frequency = label_frequency
            }
        }
        rarest_label
    }

    // Find rarest edge label
    fn find_rarest_edge_label(&self, edge_labels: Vec<usize>) -> usize {
        debug_assert!(!edge_labels.is_empty());
        let mut rarest_label = edge_labels[0];
        let mut rarest_label_frequency = self.graph.get_edges_by_label(rarest_label).len();
        for label in edge_labels {
            let label_frequency = self.graph.get_edges_by_label(label).len();
            if label_frequency < rarest_label_frequency {
                rarest_label = label;
                rarest_label_frequency = label_frequency
            }
        }
        rarest_label
    }
}
