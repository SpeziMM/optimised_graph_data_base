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
                    max_count: 1,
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

#[test]
fn test_pairs_finds_only_shortest_path() {
    //0 -> 1 -> 2
    //       <-
    let mut graph = Graph::new(3, 3);
    graph.add_node(0, "v".to_owned(), vec!["label0".to_owned()]);
    graph.add_node(1, "v".to_owned(), vec!["label1".to_owned()]);
    graph.add_node(2, "v".to_owned(), vec!["label2".to_owned()]);
    graph.add_edge(0, "label".to_owned(), 0, 1);
    graph.add_edge(1, "label".to_owned(),1,2);
    graph.add_edge(2, "label".to_owned(),2,1);

    let query_engine = QueryEngine::new(graph);
    //(label0) -->{1,-} (label1)
    let mut pattern = Pattern {
        start_node: input_parsing::Node(Some("label0".to_string())),
        pattern_fragments: vec![(
            EdgePattern::VariableLengthComplex(Box::new((
                vec![(
                    SimpleEdge(None),
                    input_parsing::Node(None),
                )],
                input_parsing::Repetions {
                    min_count: 1,
                    max_count:100,
                },
            ))),
            input_parsing::Node(Some("label1".to_string())),
        )],
    };
}

#[test]
fn test_complex_variable_length_pattern_unrolling() {
    // Create a more complex graph to test the unrolling behavior
    // Graph structure: Links -> Node1 -> Mitte -> Node2 -> Rechts
    //                         -> Node3 -> Mitte -> Node4 -> Rechts
    let mut graph = Graph::new(6, 8);
    
    // Add nodes
    graph.add_node(0, "Links".to_string(), vec!["Links".to_string()]);
    graph.add_node(1, "Node1".to_string(), vec!["Middle".to_string()]);
    graph.add_node(2, "Mitte".to_string(), vec!["Mitte".to_string()]);
    graph.add_node(3, "Node2".to_string(), vec!["Middle".to_string()]);
    graph.add_node(4, "Node3".to_string(), vec!["Middle".to_string()]);
    graph.add_node(5, "Rechts".to_string(), vec!["Rechts".to_string()]);
    
    // Add edges to create the pattern structure
    // First path: Links -NACHBAR-> Node1 --> Mitte -NACHBAR-> Node2 --> Rechts
    graph.add_edge(0, "NACHBAR".to_string(), 0, 1);
    graph.add_edge(1, "TO".to_string(), 1, 2);
    graph.add_edge(2, "NACHBAR".to_string(), 2, 3);
    graph.add_edge(3, "TO".to_string(), 3, 5);
    
    // Second path for more complex unrolling: Links -NACHBAR-> Node3 --> Mitte
    graph.add_edge(4, "NACHBAR".to_string(), 0, 4);
    graph.add_edge(5, "TO".to_string(), 4, 2);
    
    // Self-loop on Mitte for extended patterns
    graph.add_edge(6, "NACHBAR".to_string(), 2, 1);
    graph.add_edge(7, "TO".to_string(), 1, 2);

    let query_engine = QueryEngine::new(graph);

    // Test the complex pattern: (Links) [-NACHBAR-> () --> (Mitte)]{1,-} (Rechts)
    let pattern: Pattern = Pattern {
        start_node: input_parsing::Node(Some("Links".to_string())),
        pattern_fragments: vec![(
            EdgePattern::VariableLengthComplex(Box::new((
                vec![
                    (SimpleEdge(Some("NACHBAR".to_string())), input_parsing::Node(None)),
                    (SimpleEdge(Some("TO".to_string())), input_parsing::Node(Some("Mitte".to_string()))),
                ],
                input_parsing::Repetions {
                    min_count: 1,
                    max_count: u32::MAX, // Unlimited repetitions {1,-}
                },
            ))),
            input_parsing::Node(Some("Rechts".to_string())),
        )],
    };

    // Test find_startpoints - should find Links node
    let startpoints = query_engine.find_startpoints(pattern);
    assert_eq!(startpoints.len(), 1);
    assert_eq!(startpoints[0], 0); // Links node

    let pattern: Pattern = Pattern {
    start_node: input_parsing::Node(Some("Links".to_string())),
    pattern_fragments: vec![(
        EdgePattern::VariableLengthComplex(Box::new((
            vec![
                (SimpleEdge(Some("NACHBAR".to_string())), input_parsing::Node(None)),
                (SimpleEdge(Some("TO".to_string())), input_parsing::Node(Some("Mitte".to_string()))),
            ],
            input_parsing::Repetions {
                min_count: 1,
                max_count: u32::MAX, // Unlimited repetitions {1,-}
            },
        ))),
        input_parsing::Node(Some("Rechts".to_string())),
    )],
};
    // Test find_endpoints - should find Rechts node
    let endpoints = query_engine.find_endpoints(pattern);
    assert_eq!(endpoints.len(), 1);
    assert_eq!(endpoints[0], 5); // Rechts node


    let pattern: Pattern = Pattern {
    start_node: input_parsing::Node(Some("Links".to_string())),
    pattern_fragments: vec![(
        EdgePattern::VariableLengthComplex(Box::new((
            vec![
                (SimpleEdge(Some("NACHBAR".to_string())), input_parsing::Node(None)),
                (SimpleEdge(Some("TO".to_string())), input_parsing::Node(Some("Mitte".to_string()))),
            ],
            input_parsing::Repetions {
                min_count: 1,
                max_count: u32::MAX, // Unlimited repetitions {1,-}
            },
        ))),
        input_parsing::Node(Some("Rechts".to_string())),
    )],
};
    // Test find_pairs - should find paths corresponding to the "unrolled" patterns:
    // 1. (Links) -NACHBAR-> () --> (Rechts) - if there's a direct path
    // 2. (Links) -NACHBAR-> () --> (Mitte) -NACHBAR-> () --> (Rechts)
    // 3. Longer patterns with multiple repetitions through Mitte
    let pairs = query_engine.find_pairs(pattern);
    
    // We expect at least one pair representing the basic pattern match
    assert!(!pairs.is_empty(), "Should find at least one matching path");
    
    // Verify that we have the expected start and end points
    for &(start, end, _length) in &pairs {
        assert_eq!(start, 0, "All paths should start from Links node (id=0)");
        assert_eq!(end, 5, "All paths should end at Rechts node (id=5)");
    }
    
    // The length should be at least 4 (minimum: Links -> Node -> Mitte -> Node -> Rechts)
    let min_length = pairs.iter().map(|&(_, _, length)| length).min().unwrap();
    assert!(min_length >= 4, "Minimum path length should be at least 4 edges");
}

#[test]
fn test_complex_variable_length_pattern_fixed_equivalents() {
    // Test that demonstrates the "unrolling" concept more explicitly
    // Create a simpler graph for clearer demonstration
    let mut graph = Graph::new(6, 8);

    graph.add_node(0, "Links".to_string(), vec!["Links".to_string()]);
    graph.add_node(1, "Node1".to_string(), vec!["Middle".to_string()]);
    graph.add_node(2, "Mitte".to_string(), vec!["Mitte".to_string()]);
    graph.add_node(3, "Node2".to_string(), vec!["Middle".to_string()]);
    graph.add_node(4, "Node3".to_string(), vec!["Middle".to_string()]);
    graph.add_node(5, "Rechts".to_string(), vec!["Rechts".to_string()]);
    
    // Add edges to create the pattern structure
    // First path: Links -NACHBAR-> Node1 --> Mitte -NACHBAR-> Node2 --> Rechts
    graph.add_edge(0, "NACHBAR".to_string(), 0, 1);
    graph.add_edge(1, "TO".to_string(), 1, 2);
    graph.add_edge(2, "NACHBAR".to_string(), 2, 3);
    graph.add_edge(3, "TO".to_string(), 3, 5);
    
    // Second path for more complex unrolling: Links -NACHBAR-> Node3 --> Mitte
    graph.add_edge(4, "NACHBAR".to_string(), 0, 4);
    graph.add_edge(5, "TO".to_string(), 4, 2);
    
    // Self-loop on Mitte for extended patterns
    graph.add_edge(6, "NACHBAR".to_string(), 2, 1);
    graph.add_edge(7, "TO".to_string(), 1, 2);

    let query_engine = QueryEngine::new(graph);

    // Test the variable length complex pattern
    let variable_pattern =  Pattern {
    start_node: input_parsing::Node(Some("Links".to_string())),
    pattern_fragments: vec![(
        EdgePattern::VariableLengthComplex(Box::new((
            vec![
                (SimpleEdge(Some("NACHBAR".to_string())), input_parsing::Node(None)),
                (SimpleEdge(Some("TO".to_string())),  input_parsing::Node(None)),
            ],
            input_parsing::Repetions {
                min_count: 1,
                max_count: u32::MAX, // Unlimited repetitions {1,-}
            },
        ))),
        input_parsing::Node(None),
    )],
};
    // Test equivalent fixed-length patterns that represent the "unrolling"
    
    let fixed_pattern_1 = Pattern {
    start_node: input_parsing::Node(Some("Links".to_string())),
    pattern_fragments: vec![(
        EdgePattern::VariableLengthComplex(Box::new((
            vec![
                (SimpleEdge(Some("NACHBAR".to_string())), input_parsing::Node(None)),
                (SimpleEdge(Some("TO".to_string())),  input_parsing::Node(None)),
            ],
            input_parsing::Repetions {
                min_count: 1,
                max_count: 1, // Fixed repetitions {1,1}
            },
        ))),
        input_parsing::Node(None),
    )],
};

    let fixed_pattern_2 = Pattern {
    start_node: input_parsing::Node(Some("Links".to_string())),
    pattern_fragments: vec![(
        EdgePattern::VariableLengthComplex(Box::new((
            vec![
                (SimpleEdge(Some("NACHBAR".to_string())), input_parsing::Node(None)),
                (SimpleEdge(Some("TO".to_string())), input_parsing::Node(None)),
            ],
            input_parsing::Repetions {
                min_count: 2,
                max_count: 2, // Fixed repetitions {2,2}
            },
        ))),
        input_parsing::Node(None),
    )],
};

    // Get results from fixed patterns
    let fixed_pairs_1 = query_engine.find_pairs(fixed_pattern_1);
    let fixed_pairs_2 = query_engine.find_pairs(fixed_pattern_2);


    // Get results from variable length pattern
    let variable_pairs = query_engine.find_pairs(variable_pattern);
    
    
    // The variable length pattern should match the union of the fixed patterns
    println!("Variable length pattern matches: {:?}", variable_pairs);
    println!("Fixed pattern 1 matches: {:?}", fixed_pairs_1);
    println!("Fixed pattern 2 matches: {:?}", fixed_pairs_2);
    
    // Verify that variable pattern includes matches from both fixed patterns
    assert!(!variable_pairs.is_empty(), "Variable pattern should find matches");
    
    // The variable pattern should find at least as many or the same matches as the union of fixed patterns
    let total_fixed_matches = fixed_pairs_1.len() + fixed_pairs_2.len();
    assert!(variable_pairs.len() >= total_fixed_matches, 
           "Variable pattern should match at least the union of fixed pattern matches");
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
