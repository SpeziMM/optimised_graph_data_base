use std::result;

use crate::graph::Graph;
use crate::graph::{Edge, Node};
use crate::input_parsing::{self, Command, EdgePattern, Pattern, SimpleEdge};
use crate::output_parsing;
use std::collections::HashSet;

pub struct QueryEngine {
    graph: Graph,
}

impl QueryEngine {
    pub fn new(graph: Graph) -> Self {
        QueryEngine { graph }
    }

    // execute query commands
    pub fn execute_command(&self, command: Command) -> String {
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

    fn find_paths(&self, pattern: &Pattern) -> Vec<Vec<usize>> {
        let start_node_label = pattern.start_node.0.clone();
        let mut result: Vec<Vec<usize>> = vec![];
        if start_node_label.is_none() {
            // TODO how to handle this case?
            return result;
        }
        let possible_start_nodes: Vec<usize> =
            self.graph.get_nodes_by_label(&start_node_label.unwrap());

        for &start_id in &possible_start_nodes {
            let paths = self.find_paths_from_start(start_id, &pattern);
            result.extend(paths);
        }

        return result;
    }

    fn simple_edge_matches_pattern(&self, edge: &Edge, simple_edge: &SimpleEdge) -> bool {
        return simple_edge.0.as_ref().map_or(true, |l| l == &edge.label);
    }

    fn node_matches_pattern(&self, neighbor: usize, node_pattern: &input_parsing::Node) -> bool {
        let label = node_pattern.0.as_ref();
        if label.is_none() {
            return true; // No label or value specified, matches any node
        }
        return self.graph.node_has_label(neighbor, label.unwrap());
    }

    // Handle the found path, if length of the path matches the pattern length, add it to the result
    fn handle_match_found(
        &self,
        neighbor: usize,
        path: &Vec<usize>,
        seen: &HashSet<usize>,
        pattern_step_idx: usize,
        pattern_length: usize,
        result: &mut Vec<Vec<usize>>,
        stack: &mut Vec<(usize, Vec<usize>, HashSet<usize>, usize)>,
    ) {
        let new_pattern_step_idx = pattern_step_idx + 1;
        if new_pattern_step_idx >= pattern_length {
            // Found a complete path matching the pattern
            let mut complete_path = path.clone();
            complete_path.push(neighbor);
            result.push(complete_path);
            return;
        }
        // add node to current path
        let mut new_path: Vec<usize> = path.clone();
        new_path.push(neighbor);

        let mut new_seen = seen.clone();
        new_seen.insert(neighbor);
        stack.push((neighbor, new_path, new_seen, new_pattern_step_idx));
    }

    fn find_paths_from_start(&self, start_id: usize, pattern: &Pattern) -> Vec<Vec<usize>> {
        let mut result: Vec<Vec<usize>> = vec![];

        let mut stack: Vec<(usize, Vec<usize>, HashSet<usize>, usize)> = Vec::new();
        stack.push((
            start_id,
            vec![start_id],
            {
                let mut hs: HashSet<usize> = HashSet::new();
                hs.insert(start_id);
                hs
            },
            0,
        ));

        while let Some((current, path, seen, pattern_step_idx)) = stack.pop() {
            debug_assert!(
                pattern_step_idx < pattern.pattern_fragments.len(),
                "Pattern step index out of bounds, pattern idx shouldnt be in stack"
            );
            let (edge_pattern, node_pattern) = &pattern.pattern_fragments[pattern_step_idx];
            match edge_pattern {
                EdgePattern::Simple(simple_edge) => {
                    self.find_matching_neighbors(
                        pattern,
                        &mut result,
                        &mut stack,
                        node_pattern,
                        simple_edge,
                        (current, &path, &seen, pattern_step_idx),
                    );
                }
                EdgePattern::VariableLengthSimple(var_length_simple_par) => {
                    let (simple_edge, repetitions) = var_length_simple_par.as_ref();
                    debug_assert!(
                        !repetitions.is_upper_bounded() || repetitions.max_count > 0,
                        "Variable length simple edge pattern must have a positive max count"
                    );
                    self.search_paths_with_repetition_range(
                        (&current, &path, &seen, pattern_step_idx),
                        simple_edge,
                        node_pattern,
                        repetitions,
                        &mut stack,
                        &mut result,
                        pattern.pattern_fragments.len(),
                    );
                    continue;
                }
                EdgePattern::VariableLengthComplex(var_length_complex_par) => {
                    // Handle complex edge patterns
                    todo!("Handle complex edge patterns");
                }
            }
        }
        result
    }

    fn find_matching_neighbors(
        &self,
        pattern: &Pattern,
        result: &mut Vec<Vec<usize>>,
        stack: &mut Vec<(usize, Vec<usize>, HashSet<usize>, usize)>,
        node_pattern: &input_parsing::Node,
        simple_edge: &SimpleEdge,
        stack_top: (usize, &Vec<usize>, &HashSet<usize>, usize),
    ) {
        let (current, path, seen, pattern_step_idx) = stack_top;
        for outgoing_edge_id in self.graph.get_outgoing_edges(current) {
            let edge = self.graph.get_edge_by_id(*outgoing_edge_id);
            let neighbor = edge.end;
            if !seen.contains(&neighbor) {
                if self.simple_edge_matches_pattern(edge, simple_edge)
                    && self.node_matches_pattern(neighbor, node_pattern)
                {
                    self.handle_match_found(
                        neighbor,
                        path,
                        seen,
                        pattern_step_idx,
                        pattern.pattern_fragments.len(),
                        result,
                        stack,
                    );
                    continue;
                } else {
                    continue; // Edge does not match the pattern
                }
            }
        }
    }

    // Finds paths of variable length based on the given simple edge and repetitions
    // If the path length is within the specified range, it adds the path to the stack
    // it searches for all possible paths that match the pattern
    fn search_paths_with_repetition_range(
        &self,
        (old_current, old_path, old_seen, pattern_step_idx): (
            &usize,
            &Vec<usize>,
            &HashSet<usize>,
            usize,
        ),
        simple_edge: &SimpleEdge,
        end_node: &input_parsing::Node,
        repetitions: &input_parsing::Repetions,
        stack: &mut Vec<(usize, Vec<usize>, HashSet<usize>, usize)>,
        result: &mut Vec<Vec<usize>>,
        pattern_length: usize,
    ) {
        let mut variable_path_stack: Vec<(usize, Vec<usize>, HashSet<usize>)> = Vec::new();
        variable_path_stack.push((*old_current, old_path.clone(), old_seen.clone()));

        while let Some((current, path, seen)) = variable_path_stack.pop() {
            for outgoing_edge_id in self.graph.get_outgoing_edges(current) {
                let edge = self.graph.get_edge_by_id(*outgoing_edge_id);
                let neighbor = edge.end;

                if !seen.contains(&neighbor) {
                    if !self.simple_edge_matches_pattern(edge, simple_edge) {
                        continue;
                    }
                    if self.node_matches_pattern(neighbor, end_node) {
                        debug_assert!(
                            !repetitions.is_upper_bounded()
                                || path.len() - 1 < repetitions.max_count as usize,
                            "too long path should not be in stack path: {:?}",
                            path
                        );
                        // Check if the path length is within the specified range
                        if path.len() >= repetitions.min_count as usize {
                            // Found a valid path
                            self.handle_match_found(
                                neighbor,
                                &path,
                                &seen,
                                pattern_step_idx,
                                pattern_length,
                                result,
                                stack,
                            );
                        } else {
                            // Invalid Path: length is not within the specified range -> cant become valid path anymore
                            continue;
                        }
                    }
                    // path length node cnt -1, and path needs to be smaller than max count bc node is not final node
                    if repetitions.is_upper_bounded()
                        && (path.len() - 1 >= (repetitions.max_count as usize - 1))
                    {
                        continue; // Path length exceeds the maximum allowed -> stop exploring this path
                    }
                    // extend variable path with non final node
                    let mut new_path = path.clone();
                    new_path.push(neighbor);

                    let mut new_seen = seen.clone();
                    new_seen.insert(neighbor);
                    variable_path_stack.push((neighbor, new_path, new_seen));
                }
            }
        }
    }

    fn find_startpoints(&self, pattern: Pattern) -> Vec<usize> {
        // let mut current_length = 0;
        // let mut current_path = vec![current];
        // let mut current_seen = HashSet::new();
        // current_seen.insert(current);
        todo!("Implement startpoints finding logic");
    }

    fn find_endpoints(&self, pattern: Pattern) -> Vec<usize> {
        // Implement the logic to find endpoints based on the pattern
        // This is a placeholder implementation
        todo!("Implement endpoints finding logic")
    }

    fn find_pairs(&self, pattern: Pattern) -> Vec<(usize, usize, u32)> {
        // Implement the logic to find pairs based on the pattern
        // This is a placeholder implementation
        todo!("Implement pairs finding logic")
    }
}

mod query_tests {
    use super::*;
    use crate::graph::Graph;

    #[test]
    fn test_find_paths() {
        let graph = Graph::new(0, 0);
        let query_engine = QueryEngine::new(graph);
        let pattern = Pattern {
            start_node: input_parsing::Node(Some("A".to_string())),
            pattern_fragments: vec![],
        };
        let paths = query_engine.find_paths(&pattern);
        assert!(paths.is_empty()); // Placeholder assertion
    }

    #[test]
    fn test_simple_edge_matches_pattern() {
        let graph = Graph::new(0, 0);
        let query_engine = QueryEngine::new(graph);
        let edge = Edge {
            start: 0,
            end: 1,
            label: "A".to_string(),
        };
        let simple_edge = SimpleEdge(Some("A".to_string()));
        assert!(query_engine.simple_edge_matches_pattern(&edge, &simple_edge));
        let invalid_simple_edge = SimpleEdge(Some("B".to_string()));
        assert!(!query_engine.simple_edge_matches_pattern(&edge, &invalid_simple_edge));
    }

    #[test]
    fn test_node_matches_pattern() {
        let mut graph = Graph::new(1, 0);
        graph.add_node(0, "A".to_string(), vec!["label1".to_string()]);

        let query_engine = QueryEngine::new(graph);
        let neighbor = 0;
        let node_pattern = input_parsing::Node(Some("label1".to_string()));
        assert!(query_engine.node_matches_pattern(neighbor, &node_pattern));

        let invalid_node_pattern = input_parsing::Node(Some("label2".to_string()));
        assert!(!query_engine.node_matches_pattern(neighbor, &invalid_node_pattern));
    }

    #[test]
    fn test_find_path_from_start_simple() {
        let mut graph = Graph::new(3, 2);
        graph.add_node(0, "A".to_string(), vec!["label1".to_string()]);
        graph.add_node(1, "B".to_string(), vec!["label2".to_string()]);
        graph.add_node(2, "C".to_string(), vec!["label3".to_string()]);
        graph.add_edge(0, "edge1".to_string(), 0, 1);
        graph.add_edge(1, "edge2".to_string(), 1, 2);

        let query_engine = QueryEngine::new(graph);
        let valid_pattern_1 = Pattern {
            start_node: input_parsing::Node(Some("label1".to_string())),
            pattern_fragments: vec![
                (
                    EdgePattern::Simple(SimpleEdge(Some("edge1".to_string()))),
                    input_parsing::Node(Some("label2".to_string())),
                ),
                (
                    EdgePattern::Simple(SimpleEdge(Some("edge2".to_string()))),
                    input_parsing::Node(Some("label3".to_string())),
                ),
            ],
        };

        let paths = query_engine.find_paths(&valid_pattern_1);
        assert_eq!(paths.len(), 1);

        let valid_pattern_2 = Pattern {
            start_node: input_parsing::Node(Some("label1".to_string())),
            pattern_fragments: vec![
                (
                    EdgePattern::Simple(SimpleEdge(Some("edge1".to_string()))),
                    input_parsing::Node(None),
                ),
                (
                    EdgePattern::Simple(SimpleEdge(None)),
                    input_parsing::Node(Some("label3".to_string())),
                ),
            ],
        };
        let paths = query_engine.find_paths(&valid_pattern_2);
        assert_eq!(paths.len(), 1);

        let invalid_pattern_1 = Pattern {
            start_node: input_parsing::Node(Some("label1".to_string())),
            pattern_fragments: vec![
                (
                    EdgePattern::Simple(SimpleEdge(Some("edge1".to_string()))),
                    input_parsing::Node(Some("label2".to_string())),
                ),
                (
                    EdgePattern::Simple(SimpleEdge(Some("invalid_edge".to_string()))),
                    input_parsing::Node(Some("label3".to_string())),
                ),
            ],
        };
        let invalid_paths = query_engine.find_paths(&invalid_pattern_1);
        assert!(invalid_paths.is_empty()); // Expect no valid paths

        let invalid_pattern_2 = Pattern {
            start_node: input_parsing::Node(Some("label1".to_string())),
            pattern_fragments: vec![
                (
                    EdgePattern::Simple(SimpleEdge(Some("edge1".to_string()))),
                    input_parsing::Node(Some("label2".to_string())),
                ),
                (
                    EdgePattern::Simple(SimpleEdge(Some("edge2".to_string()))),
                    input_parsing::Node(Some("invalid_label".to_string())),
                ),
            ],
        };
        let invalid_paths = query_engine.find_paths(&invalid_pattern_2);
        assert!(invalid_paths.is_empty()); // Expect no valid paths
    }

    #[test]
    fn test_find_path_simple_variable_length_1() {
        let mut graph = Graph::new(3, 2);
        // graph: A -> B -> C
        graph.add_node(0, "A".to_string(), vec!["label1".to_string()]);
        graph.add_node(1, "B".to_string(), vec!["label2".to_string()]);
        graph.add_node(2, "C".to_string(), vec!["label3".to_string()]);
        graph.add_edge(0, "edge1".to_string(), 0, 1);
        graph.add_edge(1, "edge2".to_string(), 1, 2);

        let query_engine = QueryEngine::new(graph);
        let valid_pattern = Pattern {
            start_node: input_parsing::Node(Some("label1".to_string())),
            pattern_fragments: vec![
                (
                    EdgePattern::VariableLengthSimple(Box::new((
                        SimpleEdge(Some("edge1".to_string())),
                        input_parsing::Repetions {
                            min_count: 1,
                            max_count: 2,
                        },
                    ))),
                    input_parsing::Node(Some("label2".to_string())),
                ),
                (
                    EdgePattern::Simple(SimpleEdge(Some("edge2".to_string()))),
                    input_parsing::Node(Some("label3".to_string())),
                ),
            ],
        };
        let paths = query_engine.find_paths(&valid_pattern);
        assert_eq!(paths.len(), 1); // Expect one valid path

        let valid_pattern_2 = Pattern {
            start_node: input_parsing::Node(Some("label1".to_string())),
            pattern_fragments: vec![
                (
                    EdgePattern::VariableLengthSimple(Box::new((
                        SimpleEdge(Some("edge1".to_string())),
                        input_parsing::Repetions {
                            min_count: 1,
                            max_count: 1,
                        },
                    ))),
                    input_parsing::Node(Some("label2".to_string())),
                ),
                (
                    EdgePattern::Simple(SimpleEdge(Some("edge2".to_string()))),
                    input_parsing::Node(Some("label3".to_string())),
                ),
            ],
        };
        let paths = query_engine.find_paths(&valid_pattern_2);
        assert_eq!(paths.len(), 1); // Expect one valid path

        let invalid_pattern = Pattern {
            start_node: input_parsing::Node(Some("label1".to_string())),
            pattern_fragments: vec![
                (
                    EdgePattern::VariableLengthSimple(Box::new((
                        SimpleEdge(Some("edge1".to_string())),
                        input_parsing::Repetions {
                            min_count: 2,
                            max_count: 2,
                        },
                    ))),
                    input_parsing::Node(Some("label2".to_string())),
                ),
                (
                    EdgePattern::Simple(SimpleEdge(Some("edge2".to_string()))),
                    input_parsing::Node(Some("label3".to_string())),
                ),
            ],
        };
        let invalid_paths = query_engine.find_paths(&invalid_pattern);
        assert!(invalid_paths.is_empty()); // Expect no valid paths

        let invalid_pattern_2 = Pattern {
            start_node: input_parsing::Node(Some("label1".to_string())),
            pattern_fragments: vec![
                (
                    EdgePattern::VariableLengthSimple(Box::new((
                        SimpleEdge(Some("edge1".to_string())),
                        input_parsing::Repetions {
                            min_count: 1,
                            max_count: 1,
                        },
                    ))),
                    input_parsing::Node(Some("label2".to_string())),
                ),
                (
                    EdgePattern::Simple(SimpleEdge(Some("invalid_edge".to_string()))),
                    input_parsing::Node(Some("label3".to_string())),
                ),
            ],
        };
        let invalid_paths = query_engine.find_paths(&invalid_pattern_2);
        assert!(invalid_paths.is_empty()); // Expect no valid paths
    }

    #[test]
    fn test_find_path_simple_variable_length_2() {
        let n = 5;
        let m = 5;
        let mut graph = Graph::new(n, m);
        // Create a simple cycle graph with n nodes and m edges
        // A -> B -> C -> D -> E -> A
        for i in 0..n {
            graph.add_node(i, format!("Node {}", i), vec![format!("Label {}", i)]);
            graph.add_edge(i, format!("Edge {}", i), i, (i + 1) % n);
        }

        let valid_pattern = Pattern {
            start_node: input_parsing::Node(Some("Label 0".to_string())),
            pattern_fragments: vec![(
                EdgePattern::VariableLengthSimple(Box::new((
                    SimpleEdge(None),
                    input_parsing::Repetions {
                        min_count: 1,
                        max_count: 2,
                    },
                ))),
                input_parsing::Node(None),
            )],
        };
        let query_engine = QueryEngine::new(graph);
        let paths = query_engine.find_paths(&valid_pattern);
        assert_eq!(paths.len(), 2); // Expect two valid path
    }

    #[test]
    fn test_find_graph_with_skip_connection() {
        let mut graph = Graph::new(4, 4);
        // graph: A -> B -> C -> D and A -> C
        graph.add_node(0, "A".to_string(), vec!["label1".to_string()]);
        graph.add_node(1, "B".to_string(), vec!["label2".to_string()]);
        graph.add_node(2, "C".to_string(), vec!["label3".to_string()]);
        graph.add_node(3, "D".to_string(), vec!["label4".to_string()]);
        graph.add_edge(0, "edge1".to_string(), 0, 1);
        graph.add_edge(1, "edge2".to_string(), 1, 2);
        graph.add_edge(2, "edge3".to_string(), 0, 2);
        graph.add_edge(3, "edge4".to_string(), 2, 3);

        let valid_pattern = Pattern {
            start_node: input_parsing::Node(Some("label1".to_string())),
            pattern_fragments: vec![
                (
                    EdgePattern::VariableLengthSimple(Box::new((
                        SimpleEdge(None),
                        input_parsing::Repetions {
                            min_count: 1,
                            max_count: 2,
                        },
                    ))),
                    input_parsing::Node(None),
                ),
                (
                    EdgePattern::Simple(SimpleEdge(Some("edge4".to_string()))),
                    input_parsing::Node(Some("label4".to_string())),
                ),
            ],
        };
        let query_engine = QueryEngine::new(graph);
        let paths: Vec<Vec<usize>> = query_engine.find_paths(&valid_pattern);
        assert_eq!(paths.len(), 2); // Expect two valid paths
    }
}
