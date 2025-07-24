use crate::graph::Graph;
use crate::input_parsing::{self, EdgePattern, Pattern, SimpleEdge};
use crate::query::QueryEngine;

#[test]
fn test_find_paths() {
    let graph = Graph::new(0, 0);
    let mut query_engine = QueryEngine::new(graph);
    let pattern = Pattern {
        start_node: input_parsing::Node(Some("A".to_string())),
        pattern_fragments: vec![],
    };
    let paths = query_engine.find_paths(&pattern);
    assert!(paths.is_empty()); // Placeholder assertion
}

#[test]
fn test_find_path_from_start_simple() {
    let graph = create_simple_graph();

    let mut query_engine = QueryEngine::new(graph);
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
    assert!(
        invalid_paths.is_empty(),
        "Expected no valid paths, but found {:?}",
        invalid_paths
    );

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
    let graph = create_simple_graph();

    let mut query_engine = QueryEngine::new(graph);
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
    // Expect no valid paths
    assert!(
        invalid_paths.is_empty(),
        "Expected no valid paths, but found {:?}",
        invalid_paths
    );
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
    let mut query_engine = QueryEngine::new(graph);
    let paths = query_engine.find_paths(&valid_pattern);
    assert_eq!(paths.len(), 1); // Expect one valid path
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
    let mut query_engine = QueryEngine::new(graph);
    let paths: Vec<Vec<usize>> = query_engine.find_paths(&valid_pattern);
    assert_eq!(paths.len(), 1); // Expect a valid path
}

#[test]
fn test_find_start_points_empty_pattern() {
    let graph = create_simple_graph();
    let query_engine = QueryEngine::new(graph);
    let pattern = Pattern {
        start_node: input_parsing::Node(Some("label1".to_string())),
        pattern_fragments: vec![],
    };
    let startpoints = query_engine.find_startpoints(pattern);
    assert_eq!(startpoints.len(), 1); // Expect one startpoint
    assert_eq!(startpoints[0], 0); // The startpoint should be the node with id 0
}

#[test]
fn test_find_start_point_variable_length_pattern() {
    let graph = create_simple_graph();
    let query_engine = QueryEngine::new(graph);
    let pattern = Pattern {
        start_node: input_parsing::Node(Some("label1".to_string())),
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
    let startpoints = query_engine.find_startpoints(pattern);
    assert_eq!(startpoints.len(), 1); // Expect one startpoint
    assert_eq!(startpoints[0], 0); // The startpoint should be the node with id 0
}

#[test]
fn test_find_start_point_complex_variable_length_pattern() {
    let graph = create_simple_graph();
    let query_engine = QueryEngine::new(graph);
    let pattern = Pattern {
        start_node: input_parsing::Node(Some("label1".to_string())),
        pattern_fragments: vec![(
            EdgePattern::VariableLengthComplex(Box::new((
                vec![(SimpleEdge(None), input_parsing::Node(None))],
                input_parsing::Repetions {
                    min_count: 1,
                    max_count: 2,
                },
            ))),
            input_parsing::Node(Some("label2".to_string())),
        )],
    };
    let startpoints = query_engine.find_startpoints(pattern);
    assert_eq!(startpoints.len(), 1); // Expect one startpoint
    assert_eq!(startpoints[0], 0); // The startpoint should be the node with id 0
}

#[test]
fn test_find_start_point_complex_variable_length_pattern_2() {
    let graph = create_simple_graph();
    let query_engine = QueryEngine::new(graph);
    let pattern = Pattern {
        start_node: input_parsing::Node(Some("label1".to_string())),
        pattern_fragments: vec![(
            EdgePattern::VariableLengthComplex(Box::new((
                vec![(SimpleEdge(None), input_parsing::Node(None))],
                input_parsing::Repetions {
                    min_count: 1,
                    max_count: 2,
                },
            ))),
            input_parsing::Node(Some("label3".to_string())),
        )],
    };
    let startpoints = query_engine.find_startpoints(pattern);
    assert_eq!(startpoints.len(), 1); // Expect one startpoint
    assert_eq!(startpoints[0], 0); // The startpoint should be the node with id 0
}

#[test]
fn test_find_endpoints_empty_pattern() {
    let graph = create_simple_graph();
    let query_engine = QueryEngine::new(graph);
    let pattern = Pattern {
        start_node: input_parsing::Node(Some("label1".to_string())),
        pattern_fragments: vec![],
    };
    let endpoints = query_engine.find_endpoints(pattern);
    assert_eq!(endpoints.len(), 1); // Expect one endpoint
    assert_eq!(endpoints[0], 0); // The endpoint should be the start node
}

#[test]
fn test_find_endpoints_with_pattern() {
    let graph = create_simple_graph();
    let query_engine = QueryEngine::new(graph);
    let pattern = Pattern {
        start_node: input_parsing::Node(Some("label1".to_string())),
        pattern_fragments: vec![(
            EdgePattern::Simple(SimpleEdge(Some("edge1".to_string()))),
            input_parsing::Node(Some("label2".to_string())),
        )],
    };
    let endpoints = query_engine.find_endpoints(pattern);
    assert_eq!(endpoints.len(), 1); // Expect one endpoint
    assert_eq!(endpoints[0], 1); // The endpoint should be the node
}

#[test]
fn test_find_endpoints_variable_length_pattern() {
    let graph = create_simple_graph();
    let query_engine = QueryEngine::new(graph);
    let pattern = Pattern {
        start_node: input_parsing::Node(Some("label1".to_string())),
        pattern_fragments: vec![(
            EdgePattern::VariableLengthSimple(Box::new((
                SimpleEdge(None),
                input_parsing::Repetions {
                    min_count: 1,
                    max_count: 2,
                },
            ))),
            input_parsing::Node(Some("label3".to_string())),
        )],
    };
    let endpoints = query_engine.find_endpoints(pattern);
    assert_eq!(endpoints.len(), 1); // Expect one endpoint
    assert_eq!(endpoints[0], 2); // The endpoint should be the last node
}

#[test]
fn test_find_end_point_complex_variable_length_pattern() {
    let graph = create_simple_graph();
    let query_engine = QueryEngine::new(graph);
    let pattern = Pattern {
        start_node: input_parsing::Node(Some("label1".to_string())),
        pattern_fragments: vec![(
            EdgePattern::VariableLengthComplex(Box::new((
                vec![(SimpleEdge(None), input_parsing::Node(None))],
                input_parsing::Repetions {
                    min_count: 1,
                    max_count: 2,
                },
            ))),
            input_parsing::Node(Some("label2".to_string())),
        )],
    };
    let endpoints = query_engine.find_endpoints(pattern);
    assert_eq!(endpoints.len(), 1); // Expect one endpoint
    assert_eq!(endpoints[0], 1); // The endpoint should be the node with id 1
}

#[test]
fn test_find_end_point_complex_variable_length_pattern_2() {
    let graph = create_simple_graph();
    let query_engine = QueryEngine::new(graph);
    let pattern = Pattern {
        start_node: input_parsing::Node(Some("label1".to_string())),
        pattern_fragments: vec![(
            EdgePattern::VariableLengthComplex(Box::new((
                vec![(SimpleEdge(None), input_parsing::Node(None))],
                input_parsing::Repetions {
                    min_count: 1,
                    max_count: 2,
                },
            ))),
            input_parsing::Node(Some("label3".to_string())),
        )],
    };
    let endpoints = query_engine.find_endpoints(pattern);
    assert_eq!(endpoints.len(), 1); // Expect one endpoint
    assert_eq!(endpoints[0], 2); // The endpoint should be the node with id 2
}

#[test]
fn test_find_pairs_simple_example() {
    let graph = create_simple_graph();
    let query_engine = QueryEngine::new(graph);
    //() --> ()
    let pattern = Pattern {
        start_node: input_parsing::Node(None),
        pattern_fragments: vec![(
            EdgePattern::Simple(SimpleEdge(None)),
            input_parsing::Node(None),
        )],
    };
    let pairs = query_engine.find_pairs(pattern);
    assert_eq!(pairs.len(), 2);
    assert!(pairs.contains(&(0, 1, 1)));
    assert!(pairs.contains(&(1, 2, 1)));

    let pattern_without_match = Pattern {
        start_node: input_parsing::Node(Some("invalid".to_owned())),
        pattern_fragments: vec![(
            EdgePattern::Simple(SimpleEdge(None)),
            input_parsing::Node(None),
        )],
    };
    let empty_pairs = query_engine.find_pairs(pattern_without_match);
    assert!(empty_pairs.is_empty());
}

#[test]
fn test_find_pairs_simple_pattern() {
    let graph = create_simple_graph();
    let query_engine = QueryEngine::new(graph);
    let pattern = Pattern {
        start_node: input_parsing::Node(Some("label1".to_string())),
        pattern_fragments: vec![
            (
                EdgePattern::Simple(SimpleEdge(None)),
                input_parsing::Node(None),
            ),
            (
                EdgePattern::Simple(SimpleEdge(None)),
                input_parsing::Node(None),
            ),
        ],
    };
    let pairs = query_engine.find_pairs(pattern);
    assert_eq!(pairs.len(), 1); // Expect one pair
    assert_eq!(pairs[0], (0, 2, 2));
}

#[test]
fn test_find_pairs_empty_pattern() {
    let graph = create_simple_graph();
    let query_engine = QueryEngine::new(graph);
    let pattern = Pattern {
        start_node: input_parsing::Node(Some("label1".to_string())),
        pattern_fragments: vec![],
    };
    let pairs = query_engine.find_pairs(pattern);
    assert_eq!(pairs.len(), 1); // Expect one endpoint
    assert_eq!(pairs[0], (0, 0, 0)); // The endpoint should be the start node
}

#[test]
fn test_find_pairs_simple_variable_length_pattern() {
    let graph = create_simple_graph();
    let query_engine = QueryEngine::new(graph);
    //(label1) -->{1,2} ()
    let pattern = Pattern {
        start_node: input_parsing::Node(Some("label1".to_string())),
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
    let pairs = query_engine.find_pairs(pattern);
    assert_eq!(pairs.len(), 2); // Expect two pairs
    assert!(pairs.contains(&(0, 1, 1)));
    assert!(pairs.contains(&(0, 2, 2)));
}

#[test]
fn test_find_pairs_complex_variable_length_pattern() {
    let graph = create_simple_graph();
    let query_engine = QueryEngine::new(graph);
    //(label1) [-"edge1"->()]{1,2} ("label2")
    let mut pattern = Pattern {
        start_node: input_parsing::Node(Some("label1".to_string())),
        pattern_fragments: vec![(
            EdgePattern::VariableLengthComplex(Box::new((
                vec![(
                    SimpleEdge(Some("edge1".to_owned())),
                    input_parsing::Node(None),
                )],
                input_parsing::Repetions {
                    min_count: 1,
                    max_count: 2,
                },
            ))),
            input_parsing::Node(Some("label2".to_string())),
        )],
    };
    let mut pairs = query_engine.find_pairs(pattern);
    assert_eq!(pairs.len(), 1); // Expect one pair
    assert_eq!(pairs[0], (0, 1, 1)); // The startpoint should be the node with id 1

    pattern = Pattern {
        start_node: input_parsing::Node(Some("label1".to_string())),
        pattern_fragments: vec![(
            EdgePattern::VariableLengthComplex(Box::new((
                vec![(SimpleEdge(None), input_parsing::Node(None))],
                input_parsing::Repetions {
                    min_count: 1,
                    max_count: 2,
                },
            ))),
            input_parsing::Node(Some("label3".to_string())),
        )],
    };
    pairs = query_engine.find_pairs(pattern);
    assert_eq!(pairs.len(), 1); // Expect two pairs
    assert_eq!(pairs[0], (0, 2, 2));
}

// Helper function to create a simple graph with structure: A -> B -> C
fn create_simple_graph() -> Graph {
    let mut graph = Graph::new(3, 2);
    graph.add_node(0, "A".to_string(), vec!["label1".to_string()]);
    graph.add_node(1, "B".to_string(), vec!["label2".to_string()]);
    graph.add_node(2, "C".to_string(), vec!["label3".to_string()]);
    graph.add_edge(0, "edge1".to_string(), 0, 1);
    graph.add_edge(1, "edge2".to_string(), 1, 2);
    graph
}
