use std::vec;

use crate::graph::{Edge, Graph};
use crate::input_parsing::{self, EdgePattern, Pattern, SimpleEdge};
use crate::parsing::input_parsing::{Node, Repetions};
use crate::query::QueryEngine;

#[test]
fn test_find_start_points_empty_pattern() {
    let graph = create_simple_graph();
    let query_engine = QueryEngine::new(graph);
    let pattern = Pattern {
        start_node: input_parsing::Node(Some(0)),
        pattern_fragments: vec![],
    };
    let startpoints = query_engine.find_startpoints(pattern, vec![0], vec![]);
    assert_eq!(startpoints.len(), 1); // Expect one startpoint
    assert_eq!(startpoints[0], 0); // The startpoint should be the node with id 0
}

#[test]
fn test_find_start_point_variable_length_pattern() {
    let graph = create_simple_graph();
    let query_engine = QueryEngine::new(graph);
    let pattern = Pattern {
        start_node: input_parsing::Node(Some(0)),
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
    let startpoints = query_engine.find_startpoints(pattern, vec![0], vec![]);
    assert_eq!(startpoints.len(), 1); // Expect one startpoint
    assert_eq!(startpoints[0], 0); // The startpoint should be the node with id 0
}

#[test]
fn test_find_start_point_complex_variable_length_pattern() {
    let graph = create_simple_graph();
    let query_engine = QueryEngine::new(graph);
    let pattern = Pattern {
        start_node: input_parsing::Node(Some(0)),
        pattern_fragments: vec![(
            EdgePattern::VariableLengthComplex(Box::new((
                vec![(SimpleEdge(None), input_parsing::Node(None))],
                input_parsing::Repetions {
                    min_count: 1,
                    max_count: 2,
                },
            ))),
            input_parsing::Node(Some(1)),
        )],
    };
    let startpoints = query_engine.find_startpoints(pattern, vec![0, 1], vec![]);
    assert_eq!(startpoints.len(), 1); // Expect one startpoint
    assert_eq!(startpoints[0], 0); // The startpoint should be the node with id 0
}

#[test]
fn test_find_start_point_complex_variable_length_pattern_2() {
    let graph = create_simple_graph();
    let query_engine = QueryEngine::new(graph);
    let pattern = Pattern {
        start_node: input_parsing::Node(Some(0)),
        pattern_fragments: vec![(
            EdgePattern::VariableLengthComplex(Box::new((
                vec![(SimpleEdge(None), input_parsing::Node(None))],
                input_parsing::Repetions {
                    min_count: 1,
                    max_count: 2,
                },
            ))),
            input_parsing::Node(Some(2)),
        )],
    };
    let startpoints = query_engine.find_startpoints(pattern, vec![0, 2], vec![]);
    assert_eq!(startpoints.len(), 1); // Expect one startpoint
    assert_eq!(startpoints[0], 0); // The startpoint should be the node with id 0
}

#[test]
fn test_find_endpoints_empty_pattern() {
    let graph = create_simple_graph();
    let query_engine = QueryEngine::new(graph);
    let pattern = Pattern {
        start_node: input_parsing::Node(Some(0)),
        pattern_fragments: vec![],
    };
    let endpoints = query_engine.find_endpoints(pattern, vec![0], vec![]);
    assert_eq!(endpoints.len(), 1); // Expect one endpoint
    assert_eq!(endpoints[0], 0); // The endpoint should be the start node
}

#[test]
fn test_find_endpoints_simple_pattern() {
    let graph = create_simple_graph();
    let query_engine = QueryEngine::new(graph);
    let pattern = Pattern {
        start_node: input_parsing::Node(Some(0)),
        pattern_fragments: vec![(
            EdgePattern::Simple(SimpleEdge(Some(0))),
            input_parsing::Node(Some(1)),
        )],
    };
    let endpoints = query_engine.find_endpoints(pattern, vec![0, 1], vec![]);
    assert_eq!(endpoints.len(), 1); // Expect one endpoint
    assert_eq!(endpoints[0], 1); // The endpoint should be the node 
    let pattern2 = Pattern {
        start_node: input_parsing::Node(None),
        pattern_fragments: vec![
            (
                EdgePattern::Simple(SimpleEdge(Some(0))),
                input_parsing::Node(None),
            ),
            (
                EdgePattern::Simple(SimpleEdge(None)),
                input_parsing::Node(Some(2)),
            ),
        ],
    };
    let endpoints = query_engine.find_endpoints(pattern2, vec![2], vec![0]);
    assert_eq!(endpoints.len(), 1);
    assert_eq!(endpoints[0], 2);
}

#[test]
fn test_find_endpoints_variable_length_pattern() {
    let graph = create_simple_graph();
    let query_engine = QueryEngine::new(graph);
    let pattern = Pattern {
        start_node: input_parsing::Node(Some(0)),
        pattern_fragments: vec![(
            EdgePattern::VariableLengthSimple(Box::new((
                SimpleEdge(None),
                input_parsing::Repetions {
                    min_count: 1,
                    max_count: 2,
                },
            ))),
            input_parsing::Node(Some(2)),
        )],
    };
    let endpoints = query_engine.find_endpoints(pattern, vec![0, 2], vec![]);
    assert_eq!(endpoints.len(), 1); // Expect one endpoint
    assert_eq!(endpoints[0], 2); // The endpoint should be the last node
}

#[test]
fn test_find_endpoint_complex_variable_length_pattern() {
    let graph = create_simple_graph();
    let query_engine = QueryEngine::new(graph);
    //A --> B
    let pattern = Pattern {
        start_node: input_parsing::Node(Some(0)),
        pattern_fragments: vec![(
            EdgePattern::VariableLengthComplex(Box::new((
                vec![(SimpleEdge(None), input_parsing::Node(None))],
                input_parsing::Repetions {
                    min_count: 1,
                    max_count: 1,
                },
            ))),
            input_parsing::Node(Some(1)),
        )],
    };
    let endpoints = query_engine.find_endpoints(pattern, vec![0, 1], vec![]);
    assert_eq!(endpoints.len(), 1); // Expect one endpoint
    assert_eq!(endpoints[0], 1); // The endpoint should be the node with id 1
}

#[test]
fn test_find_endpoint_complex_variable_length_pattern_2() {
    let graph = create_simple_graph();
    let query_engine = QueryEngine::new(graph);
    // (label1) [-->()]{1,2} (label3)
    let pattern = Pattern {
        start_node: input_parsing::Node(Some(0)),
        pattern_fragments: vec![(
            EdgePattern::VariableLengthComplex(Box::new((
                vec![(SimpleEdge(None), input_parsing::Node(None))],
                input_parsing::Repetions {
                    min_count: 1,
                    max_count: 2,
                },
            ))),
            input_parsing::Node(Some(2)),
        )],
    };
    let endpoints = query_engine.find_endpoints(pattern, vec![0, 2], vec![]);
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
    let pairs = query_engine.find_pairs(pattern, vec![], vec![]);
    assert_eq!(pairs.len(), 2);
    assert!(pairs.contains(&(0, 1, 1)));
    assert!(pairs.contains(&(1, 2, 1)));
}

#[test]
fn test_find_pairs_simple_pattern() {
    let graph = create_simple_graph();
    let query_engine = QueryEngine::new(graph);
    let pattern = Pattern {
        start_node: input_parsing::Node(Some(0)),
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
    let pairs = query_engine.find_pairs(pattern, vec![0], vec![]);
    assert_eq!(pairs.len(), 1); // Expect one pair
    assert_eq!(pairs[0], (0, 2, 2));
}

#[test]
fn test_find_pairs_empty_pattern() {
    let graph = create_simple_graph();
    let query_engine = QueryEngine::new(graph);
    let pattern = Pattern {
        start_node: input_parsing::Node(Some(0)),
        pattern_fragments: vec![],
    };
    let pairs = query_engine.find_pairs(pattern, vec![0], vec![]);
    assert_eq!(pairs.len(), 1); // Expect one endpoint
    assert_eq!(pairs[0], (0, 0, 0)); // The endpoint should be the start node
}

#[test]
fn test_find_pairs_simple_variable_length_pattern() {
    let graph = create_simple_graph();
    let query_engine = QueryEngine::new(graph);
    //(label1) -->{1,2} ()
    let pattern = Pattern {
        start_node: input_parsing::Node(Some(0)),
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
    let pairs = query_engine.find_pairs(pattern, vec![0], vec![]);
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
        start_node: input_parsing::Node(Some(0)),
        pattern_fragments: vec![(
            EdgePattern::VariableLengthComplex(Box::new((
                vec![(SimpleEdge(Some(0)), input_parsing::Node(None))],
                input_parsing::Repetions {
                    min_count: 1,
                    max_count: 2,
                },
            ))),
            input_parsing::Node(Some(1)),
        )],
    };
    let mut pairs = query_engine.find_pairs(pattern, vec![0, 1], vec![]);
    assert_eq!(pairs.len(), 1); // Expect one pair
    assert_eq!(pairs[0], (0, 1, 1)); // The startpoint should be the node with id 1

    pattern = Pattern {
        start_node: input_parsing::Node(Some(0)),
        pattern_fragments: vec![(
            EdgePattern::VariableLengthComplex(Box::new((
                vec![(SimpleEdge(None), input_parsing::Node(None))],
                input_parsing::Repetions {
                    min_count: 1,
                    max_count: 2,
                },
            ))),
            input_parsing::Node(Some(2)),
        )],
    };
    pairs = query_engine.find_pairs(pattern, vec![0, 2], vec![]);
    assert_eq!(pairs.len(), 1); // Expect two pairs
    assert_eq!(pairs[0], (0, 2, 2));
}

#[test]
fn test_pairs_finds_only_shortest_path() {
    // -------->
    //0 -> 1 -> 2
    //       <-
    let mut graph = Graph::new(3, 4);
    graph.add_node(0, "v".to_owned(), vec![0]);
    graph.add_node(1, "v".to_owned(), vec![1]);
    graph.add_node(2, "v".to_owned(), vec![2]);
    graph.add_edge(0, 0, 0, 1);
    graph.add_edge(1, 0, 1, 2);
    graph.add_edge(2, 0, 2, 1);
    graph.add_edge(3, 0, 0, 2);

    let query_engine = QueryEngine::new(graph);
    //(label0) [-->()]{1,-} (label1)
    let pattern = Pattern {
        start_node: input_parsing::Node(Some(0)),
        pattern_fragments: vec![(
            EdgePattern::VariableLengthComplex(Box::new((
                vec![(SimpleEdge(None), input_parsing::Node(None))],
                input_parsing::Repetions {
                    min_count: 1,
                    max_count: 100,
                },
            ))),
            input_parsing::Node(Some(1)),
        )],
    };

    let pairs = query_engine.find_pairs(pattern, vec![0, 1], vec![]);
    assert_eq!(pairs.len(), 1);
    assert_eq!(pairs[0], (0, 1, 1));
}

#[test]
fn test_complex_variable_length_pattern_unrolling() {
    // Create a more complex graph to test the unrolling behavior
    // Graph structure: Links -> Node1 -> Mitte -> Node2 -> Rechts
    //                         -> Node3 -> Mitte -> Node4 -> Rechts
    let mut graph = Graph::new(6, 8);

    // Add nodes
    graph.add_node(0, "Links".to_string(), vec![0]);
    graph.add_node(1, "Node1".to_string(), vec![1]);
    graph.add_node(2, "Mitte".to_string(), vec![2]);
    graph.add_node(3, "Node2".to_string(), vec![1]);
    graph.add_node(4, "Node3".to_string(), vec![1]);
    graph.add_node(5, "Rechts".to_string(), vec![3]);

    // Add edges to create the pattern structure
    // First path: Links -NACHBAR-> Node1 --> Mitte -NACHBAR-> Node2 --> Rechts
    graph.add_edge(0, 0, 0, 1);
    graph.add_edge(1, 1, 1, 2);
    graph.add_edge(2, 0, 2, 3);
    graph.add_edge(3, 1, 3, 5);

    // Second path for more complex unrolling: Links -NACHBAR-> Node3 --> Mitte
    graph.add_edge(4, 0, 0, 4);
    graph.add_edge(5, 1, 4, 2);

    // Self-loop on Mitte for extended patterns
    graph.add_edge(6, 0, 2, 1);
    graph.add_edge(7, 1, 1, 2);

    let query_engine = QueryEngine::new(graph);

    // Test the complex pattern: (Links) [-NACHBAR-> () --> (Mitte)]{1,-} (Rechts)
    let pattern: Pattern = Pattern {
        start_node: input_parsing::Node(Some(0)),
        pattern_fragments: vec![(
            EdgePattern::VariableLengthComplex(Box::new((
                vec![
                    (SimpleEdge(Some(0)), input_parsing::Node(None)),
                    (SimpleEdge(Some(1)), input_parsing::Node(Some(2))),
                ],
                input_parsing::Repetions {
                    min_count: 1,
                    max_count: u32::MAX, // Unlimited repetitions {1,-}
                },
            ))),
            input_parsing::Node(Some(3)),
        )],
    };

    // Test find_startpoints - should find Links node
    let startpoints = query_engine.find_startpoints(pattern, vec![0, 2, 3], vec![0, 1]);
    assert_eq!(startpoints.len(), 1);
    assert_eq!(startpoints[0], 0); // Links node

    let pattern: Pattern = Pattern {
        start_node: input_parsing::Node(Some(0)),
        pattern_fragments: vec![(
            EdgePattern::VariableLengthComplex(Box::new((
                vec![
                    (SimpleEdge(Some(0)), input_parsing::Node(None)),
                    (SimpleEdge(Some(1)), input_parsing::Node(Some(2))),
                ],
                input_parsing::Repetions {
                    min_count: 1,
                    max_count: u32::MAX, // Unlimited repetitions {1,-}
                },
            ))),
            input_parsing::Node(Some(3)),
        )],
    };
    // Test find_endpoints - should find Rechts node
    let endpoints = query_engine.find_endpoints(pattern, vec![0, 2, 3], vec![0, 1]);
    assert_eq!(endpoints.len(), 1);
    assert_eq!(endpoints[0], 5); // Rechts node

    let pattern: Pattern = Pattern {
        start_node: input_parsing::Node(Some(0)),
        pattern_fragments: vec![(
            EdgePattern::VariableLengthComplex(Box::new((
                vec![
                    (SimpleEdge(Some(0)), input_parsing::Node(None)),
                    (SimpleEdge(Some(1)), input_parsing::Node(Some(2))),
                ],
                input_parsing::Repetions {
                    min_count: 1,
                    max_count: u32::MAX, // Unlimited repetitions {1,-}
                },
            ))),
            input_parsing::Node(Some(3)),
        )],
    };
    // Test find_pairs - should find paths corresponding to the "unrolled" patterns:
    // 1. (Links) -NACHBAR-> () --> (Rechts) - if there's a direct path
    // 2. (Links) -NACHBAR-> () --> (Mitte) -NACHBAR-> () --> (Rechts)
    // 3. Longer patterns with multiple repetitions through Mitte
    let pairs = query_engine.find_pairs(pattern, vec![0, 2, 3], vec![]);

    // We expect at least one pair representing the basic pattern match
    assert!(!pairs.is_empty(), "Should find at least one matching path");

    // Verify that we have the expected start and end points
    for &(start, end, _length) in &pairs {
        assert_eq!(start, 0, "All paths should start from Links node (id=0)");
        assert_eq!(end, 5, "All paths should end at Rechts node (id=5)");
    }

    // The length should be at least 4 (minimum: Links -> Node -> Mitte -> Node -> Rechts)
    let min_length = pairs.iter().map(|&(_, _, length)| length).min().unwrap();
    assert!(
        min_length >= 4,
        "Minimum path length should be at least 4 edges"
    );
}

#[test]
fn test_complex_variable_length_pattern_fixed_equivalents() {
    // Test that demonstrates the "unrolling" concept more explicitly
    // Create a simpler graph for clearer demonstration
    let mut graph = Graph::new(6, 8);

    graph.add_node(0, "Links".to_string(), vec![0]);
    graph.add_node(1, "Node1".to_string(), vec![1]);
    graph.add_node(2, "Mitte".to_string(), vec![2]);
    graph.add_node(3, "Node2".to_string(), vec![1]);
    graph.add_node(4, "Node3".to_string(), vec![1]);
    graph.add_node(5, "Rechts".to_string(), vec![3]);

    // Add edges to create the pattern structure
    // First path: Links -NACHBAR-> Node1 --> Mitte -NACHBAR-> Node2 --> Rechts
    graph.add_edge(0, 0, 0, 1);
    graph.add_edge(1, 1, 1, 2);
    graph.add_edge(2, 0, 2, 3);
    graph.add_edge(3, 1, 3, 5);

    // Second path for more complex unrolling: Links -NACHBAR-> Node3 --> Mitte
    graph.add_edge(4, 0, 0, 4);
    graph.add_edge(5, 1, 4, 2);

    // Self-loop on Mitte for extended patterns
    graph.add_edge(6, 0, 2, 1);
    graph.add_edge(7, 1, 1, 2);

    let query_engine = QueryEngine::new(graph);

    // Test the variable length complex pattern
    let variable_pattern = Pattern {
        start_node: input_parsing::Node(Some(0)),
        pattern_fragments: vec![(
            EdgePattern::VariableLengthComplex(Box::new((
                vec![
                    (SimpleEdge(Some(0)), input_parsing::Node(None)),
                    (SimpleEdge(Some(1)), input_parsing::Node(None)),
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
        start_node: input_parsing::Node(Some(0)),
        pattern_fragments: vec![(
            EdgePattern::VariableLengthComplex(Box::new((
                vec![
                    (SimpleEdge(Some(0)), input_parsing::Node(None)),
                    (SimpleEdge(Some(1)), input_parsing::Node(None)),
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
        start_node: input_parsing::Node(Some(0)),
        pattern_fragments: vec![(
            EdgePattern::VariableLengthComplex(Box::new((
                vec![
                    (SimpleEdge(Some(0)), input_parsing::Node(None)),
                    (SimpleEdge(Some(1)), input_parsing::Node(None)),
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
    let fixed_pairs_1 = query_engine.find_pairs(fixed_pattern_1, vec![0], vec![]);
    let fixed_pairs_2 = query_engine.find_pairs(fixed_pattern_2, vec![0], vec![]);

    // Get results from variable length pattern
    let variable_pairs = query_engine.find_pairs(variable_pattern, vec![0], vec![]);

    // The variable length pattern should match the union of the fixed patterns
    println!("Variable length pattern matches: {:?}", variable_pairs);
    println!("Fixed pattern 1 matches: {:?}", fixed_pairs_1);
    println!("Fixed pattern 2 matches: {:?}", fixed_pairs_2);

    // Verify that variable pattern includes matches from both fixed patterns
    assert!(
        !variable_pairs.is_empty(),
        "Variable pattern should find matches"
    );

    // The variable pattern should find at least as many or the same matches as the union of fixed patterns
    let total_fixed_matches = fixed_pairs_1.len() + fixed_pairs_2.len();
    assert!(
        variable_pairs.len() >= total_fixed_matches,
        "Variable pattern should match at least the union of fixed pattern matches"
    );
}

#[test]
fn test_find_subpattern_before_node_label() {
    let query_engine = QueryEngine::new(Graph::new(0, 0));

    assert_eq!(
        query_engine.find_subpattern_before_node_label(
            0,
            &Pattern {
                start_node: input_parsing::Node(Some(0)),
                pattern_fragments: vec![(
                    EdgePattern::Simple(SimpleEdge(Some(0))),
                    input_parsing::Node(Some(1))
                )]
            }
        ),
        Pattern {
            start_node: input_parsing::Node(Some(0)),
            pattern_fragments: Vec::new()
        }
    );

    assert_eq!(
        query_engine.find_subpattern_before_node_label(
            3,
            &Pattern {
                start_node: input_parsing::Node(Some(0)),
                pattern_fragments: vec![
                    (
                        EdgePattern::VariableLengthComplex(Box::new((
                            vec![
                                (SimpleEdge(Some(0)), input_parsing::Node(Some(1))),
                                (SimpleEdge(Some(1)), input_parsing::Node(Some(2))),
                            ],
                            Repetions {
                                min_count: 234,
                                max_count: 456
                            },
                        ))),
                        input_parsing::Node(Some(3)),
                    ),
                    (
                        EdgePattern::VariableLengthSimple(Box::new((
                            SimpleEdge(Some(2)),
                            Repetions {
                                min_count: 12,
                                max_count: 14
                            }
                        ))),
                        input_parsing::Node(Some(4))
                    )
                ]
            }
        ),
        Pattern {
            start_node: input_parsing::Node(Some(0)),
            pattern_fragments: vec![(
                EdgePattern::VariableLengthComplex(Box::new((
                    vec![
                        (SimpleEdge(Some(0)), input_parsing::Node(Some(1))),
                        (SimpleEdge(Some(1)), input_parsing::Node(Some(2))),
                    ],
                    Repetions {
                        min_count: 234,
                        max_count: 456
                    },
                ))),
                input_parsing::Node(Some(3)),
            )]
        },
    );

    assert_eq!(
        query_engine.find_subpattern_before_node_label(
            1,
            &Pattern {
                start_node: input_parsing::Node(Some(0)),
                pattern_fragments: vec![
                    (
                        EdgePattern::VariableLengthComplex(Box::new((
                            vec![
                                (SimpleEdge(Some(0)), input_parsing::Node(Some(1))),
                                (SimpleEdge(Some(1)), input_parsing::Node(Some(2))),
                            ],
                            Repetions {
                                min_count: 234,
                                max_count: 456
                            },
                        ))),
                        input_parsing::Node(Some(3)),
                    ),
                    (
                        EdgePattern::Simple(SimpleEdge(Some(2))),
                        input_parsing::Node(Some(1))
                    )
                ]
            }
        ),
        Pattern {
            start_node: input_parsing::Node(Some(0)),
            pattern_fragments: vec![(
                EdgePattern::Simple(SimpleEdge(Some(0))),
                input_parsing::Node(Some(1))
            )],
        },
    );
}

#[test]
fn test_find_subpattern_after_node_label() {
    let query_engine = QueryEngine::new(Graph::new(0, 0));

    assert_eq!(
        query_engine.find_subpattern_after_node_label(
            0,
            &Pattern {
                start_node: input_parsing::Node(Some(0)),
                pattern_fragments: Vec::new()
            }
        ),
        Pattern {
            start_node: input_parsing::Node(Some(0)),
            pattern_fragments: Vec::new()
        }
    );

    assert_eq!(
        query_engine.find_subpattern_after_node_label(
            0,
            &Pattern {
                start_node: input_parsing::Node(None),
                pattern_fragments: vec![(
                    EdgePattern::VariableLengthComplex(Box::new((
                        vec![(SimpleEdge(None), input_parsing::Node(Some(1)),)],
                        Repetions {
                            min_count: 1,
                            max_count: 1
                        }
                    ))),
                    input_parsing::Node(Some(0))
                )]
            }
        ),
        Pattern {
            start_node: input_parsing::Node(Some(0)),
            pattern_fragments: Vec::new()
        }
    );

    //Test wether the resulting pattern is in correct order
    assert_eq!(
        query_engine.find_subpattern_after_node_label(
            0,
            &Pattern {
                start_node: input_parsing::Node(Some(1)),
                pattern_fragments: vec![
                    (
                        EdgePattern::Simple(SimpleEdge(None)),
                        input_parsing::Node(Some(0))
                    ),
                    (
                        EdgePattern::Simple(SimpleEdge(None)),
                        input_parsing::Node(Some(2))
                    ),
                    (
                        EdgePattern::Simple(SimpleEdge(None)),
                        input_parsing::Node(Some(3))
                    )
                ]
            }
        ),
        Pattern {
            start_node: input_parsing::Node(Some(0)),
            pattern_fragments: vec![
                (
                    EdgePattern::Simple(SimpleEdge(None)),
                    input_parsing::Node(Some(2))
                ),
                (
                    EdgePattern::Simple(SimpleEdge(None)),
                    input_parsing::Node(Some(3))
                )
            ],
        }
    );

    assert_eq!(
        query_engine.find_subpattern_after_node_label(
            1,
            &Pattern {
                start_node: input_parsing::Node(Some(1)),
                pattern_fragments: vec![(
                    EdgePattern::VariableLengthSimple(Box::new((
                        SimpleEdge(Some(0)),
                        Repetions {
                            min_count: 123,
                            max_count: 456
                        }
                    ))),
                    input_parsing::Node(Some(1))
                )]
            }
        ),
        Pattern {
            start_node: input_parsing::Node(Some(1)),
            pattern_fragments: Vec::new()
        }
    );

    assert_eq!(
        query_engine.find_subpattern_after_node_label(
            1,
            &Pattern {
                start_node: input_parsing::Node(Some(0)),
                pattern_fragments: vec![
                    (
                        EdgePattern::Simple(SimpleEdge(Some(0))),
                        input_parsing::Node(Some(1))
                    ),
                    (
                        EdgePattern::VariableLengthComplex(Box::new((
                            vec![(SimpleEdge(Some(1)), input_parsing::Node(Some(1)),)],
                            Repetions {
                                min_count: 1,
                                max_count: 456
                            }
                        ))),
                        input_parsing::Node(Some(2))
                    )
                ]
            }
        ),
        Pattern {
            start_node: input_parsing::Node(Some(1)),
            pattern_fragments: vec![(
                EdgePattern::VariableLengthComplex(Box::new((
                    vec![(SimpleEdge(Some(1)), input_parsing::Node(Some(1)))],
                    Repetions {
                        min_count: 1,
                        max_count: 456
                    }
                ))),
                input_parsing::Node(Some(2))
            )]
        }
    );

    assert_eq!(
        query_engine.find_subpattern_after_node_label(
            1,
            &Pattern {
                start_node: input_parsing::Node(Some(0)),
                pattern_fragments: vec![
                    (
                        EdgePattern::Simple(SimpleEdge(Some(0))),
                        input_parsing::Node(Some(1))
                    ),
                    (
                        EdgePattern::VariableLengthComplex(Box::new((
                            vec![(SimpleEdge(Some(1)), input_parsing::Node(Some(1)))],
                            Repetions {
                                min_count: 123,
                                max_count: 456
                            }
                        ))),
                        input_parsing::Node(Some(2))
                    )
                ]
            }
        ),
        Pattern {
            start_node: input_parsing::Node(Some(1)),
            pattern_fragments: vec![(
                EdgePattern::Simple(SimpleEdge(Some(1))),
                input_parsing::Node(Some(2))
            )]
        }
    );

    assert_eq!(
        query_engine.find_subpattern_after_node_label(
            2,
            &Pattern {
                start_node: input_parsing::Node(Some(0)),
                pattern_fragments: vec![
                    (
                        EdgePattern::Simple(SimpleEdge(Some(0))),
                        input_parsing::Node(Some(1))
                    ),
                    (
                        EdgePattern::VariableLengthComplex(Box::new((
                            vec![
                                (SimpleEdge(Some(1)), input_parsing::Node(Some(2))),
                                (SimpleEdge(Some(2)), input_parsing::Node(Some(3)))
                            ],
                            Repetions {
                                min_count: 1,
                                max_count: 456
                            }
                        ))),
                        input_parsing::Node(Some(4))
                    )
                ]
            }
        ),
        Pattern {
            start_node: input_parsing::Node(Some(2)),
            pattern_fragments: vec![(
                EdgePattern::Simple(SimpleEdge(Some(2))),
                input_parsing::Node(Some(4))
            )]
        }
    );

    assert_eq!(
        query_engine.find_subpattern_after_node_label(
            1,
            &Pattern {
                start_node: input_parsing::Node(None),
                pattern_fragments: vec![
                    (
                        EdgePattern::VariableLengthComplex(Box::new((
                            vec![
                                (SimpleEdge(Some(0)), input_parsing::Node(None)),
                                (SimpleEdge(None), input_parsing::Node(Some(0)))
                            ],
                            Repetions {
                                min_count: 1,
                                max_count: 0
                            }
                        ))),
                        input_parsing::Node(None)
                    ),
                    (
                        EdgePattern::Simple(SimpleEdge(None)),
                        input_parsing::Node(Some(1))
                    ),
                    (
                        EdgePattern::Simple(SimpleEdge(None)),
                        input_parsing::Node(None)
                    ),
                    (
                        EdgePattern::VariableLengthComplex(Box::new((
                            vec![
                                (SimpleEdge(None), input_parsing::Node(None)),
                                (SimpleEdge(None), input_parsing::Node(Some(1)))
                            ],
                            Repetions {
                                min_count: 1,
                                max_count: 0
                            }
                        ))),
                        input_parsing::Node(Some(2))
                    ),
                ]
            }
        ),
        Pattern {
            start_node: input_parsing::Node(Some(1)),
            pattern_fragments: vec![
                (
                    EdgePattern::Simple(SimpleEdge(None)),
                    input_parsing::Node(None)
                ),
                (
                    EdgePattern::VariableLengthComplex(Box::new((
                        vec![
                            (SimpleEdge(None), input_parsing::Node(None)),
                            (SimpleEdge(None), input_parsing::Node(Some(1)))
                        ],
                        Repetions {
                            min_count: 1,
                            max_count: 0
                        }
                    ))),
                    input_parsing::Node(Some(2))
                ),
            ]
        }
    )
}

#[test]
fn test_find_subpattern_before_edge_label() {
    let query_engine = QueryEngine::new(Graph::new(0, 0));

    assert_eq!(
        query_engine.find_subpattern_before_edge_label(
            0,
            &Pattern {
                start_node: input_parsing::Node(Some(0)),
                pattern_fragments: vec![(
                    EdgePattern::Simple(SimpleEdge(Some(0))),
                    input_parsing::Node(Some(1))
                )]
            }
        ),
        Pattern {
            start_node: input_parsing::Node(Some(0)),
            pattern_fragments: Vec::new()
        },
    );

    assert_eq!(
        query_engine.find_subpattern_before_edge_label(
            2,
            &Pattern {
                start_node: input_parsing::Node(Some(0)),
                pattern_fragments: vec![
                    (
                        EdgePattern::VariableLengthComplex(Box::new((
                            vec![
                                (SimpleEdge(Some(0)), input_parsing::Node(Some(1))),
                                (SimpleEdge(Some(1)), input_parsing::Node(Some(2))),
                            ],
                            Repetions {
                                min_count: 234,
                                max_count: 456
                            },
                        ))),
                        input_parsing::Node(Some(3)),
                    ),
                    (
                        EdgePattern::VariableLengthSimple(Box::new((
                            SimpleEdge(Some(2)),
                            Repetions {
                                min_count: 12,
                                max_count: 14
                            }
                        ))),
                        input_parsing::Node(Some(4))
                    )
                ]
            }
        ),
        Pattern {
            start_node: input_parsing::Node(Some(0)),
            pattern_fragments: vec![(
                EdgePattern::VariableLengthComplex(Box::new((
                    vec![
                        (SimpleEdge(Some(0)), input_parsing::Node(Some(1))),
                        (SimpleEdge(Some(1)), input_parsing::Node(Some(2))),
                    ],
                    Repetions {
                        min_count: 234,
                        max_count: 456
                    },
                ))),
                input_parsing::Node(Some(3)),
            )]
        },
    );

    assert_eq!(
        query_engine.find_subpattern_before_edge_label(
            1,
            &Pattern {
                start_node: input_parsing::Node(Some(0)),
                pattern_fragments: vec![
                    (
                        EdgePattern::VariableLengthComplex(Box::new((
                            vec![
                                (SimpleEdge(Some(0)), input_parsing::Node(Some(1))),
                                (SimpleEdge(Some(1)), input_parsing::Node(Some(2))),
                            ],
                            Repetions {
                                min_count: 234,
                                max_count: 456
                            },
                        ))),
                        input_parsing::Node(Some(3)),
                    ),
                    (
                        EdgePattern::Simple(SimpleEdge(Some(2))),
                        input_parsing::Node(Some(4))
                    )
                ]
            }
        ),
        Pattern {
            start_node: input_parsing::Node(Some(0)),
            pattern_fragments: vec![(
                EdgePattern::Simple(SimpleEdge(Some(0))),
                input_parsing::Node(Some(1))
            )],
        },
    );

    assert_eq!(
        query_engine.find_subpattern_before_edge_label(
            0,
            &Pattern {
                start_node: input_parsing::Node(Some(0)),
                pattern_fragments: vec![
                    (
                        EdgePattern::VariableLengthComplex(Box::new((
                            vec![
                                (SimpleEdge(Some(0)), input_parsing::Node(Some(1))),
                                (SimpleEdge(Some(1)), input_parsing::Node(Some(2))),
                            ],
                            Repetions {
                                min_count: 234,
                                max_count: 456
                            },
                        ))),
                        input_parsing::Node(Some(3)),
                    ),
                    (
                        EdgePattern::Simple(SimpleEdge(Some(2))),
                        input_parsing::Node(Some(4))
                    )
                ]
            }
        ),
        Pattern {
            start_node: input_parsing::Node(Some(0)),
            pattern_fragments: Vec::new(),
        },
    );
}

#[test]
pub fn test_find_subpattern_after_edge_label() {
    let query_engine = QueryEngine::new(Graph::new(0, 0));

    assert_eq!(
        query_engine.find_subpattern_after_edge_label(
            0,
            &Pattern {
                start_node: input_parsing::Node(Some(0)),
                pattern_fragments: vec![(
                    EdgePattern::Simple(SimpleEdge(Some(0))),
                    input_parsing::Node(Some(1))
                )]
            }
        ),
        Pattern {
            start_node: input_parsing::Node(Some(1)),
            pattern_fragments: Vec::new()
        },
    );

    assert_eq!(
        query_engine.find_subpattern_after_edge_label(
            1,
            &Pattern {
                start_node: input_parsing::Node(Some(0)),
                pattern_fragments: vec![
                    (
                        EdgePattern::VariableLengthComplex(Box::new((
                            vec![
                                (SimpleEdge(Some(0)), input_parsing::Node(Some(1))),
                                (SimpleEdge(Some(1)), input_parsing::Node(Some(2))),
                            ],
                            Repetions {
                                min_count: 234,
                                max_count: 456
                            },
                        ))),
                        input_parsing::Node(Some(3)),
                    ),
                    (
                        EdgePattern::Simple(SimpleEdge(Some(2))),
                        input_parsing::Node(Some(4))
                    )
                ]
            }
        ),
        Pattern {
            start_node: input_parsing::Node(Some(3)),
            pattern_fragments: vec![(
                EdgePattern::Simple(SimpleEdge(Some(2))),
                input_parsing::Node(Some(4))
            )],
        },
    );

    assert_eq!(
        query_engine.find_subpattern_after_edge_label(
            0,
            &Pattern {
                start_node: input_parsing::Node(Some(0)),
                pattern_fragments: vec![
                    (
                        EdgePattern::VariableLengthComplex(Box::new((
                            vec![
                                (SimpleEdge(Some(0)), input_parsing::Node(Some(1))),
                                (SimpleEdge(Some(1)), input_parsing::Node(Some(2))),
                            ],
                            Repetions {
                                min_count: 234,
                                max_count: 456
                            },
                        ))),
                        input_parsing::Node(Some(3)),
                    ),
                    (
                        EdgePattern::Simple(SimpleEdge(Some(2))),
                        input_parsing::Node(Some(4))
                    )
                ]
            }
        ),
        Pattern {
            start_node: input_parsing::Node(Some(1)),
            pattern_fragments: vec![
                (
                    EdgePattern::Simple(SimpleEdge(Some(1))),
                    input_parsing::Node(Some(3))
                ),
                (
                    EdgePattern::Simple(SimpleEdge(Some(2))),
                    input_parsing::Node(Some(4))
                )
            ]
        },
    );

    //Test if complex patterns without the label are added as a whole
    assert_eq!(
        query_engine.find_subpattern_after_edge_label(
            1,
            &Pattern {
                start_node: input_parsing::Node(Some(0)),
                pattern_fragments: vec![
                    (EdgePattern::Simple(SimpleEdge(Some(1))), Node(Some(1))),
                    (
                        EdgePattern::VariableLengthComplex(Box::new((
                            vec![
                                (SimpleEdge(Some(0)), input_parsing::Node(Some(2))),
                                (SimpleEdge(Some(0)), input_parsing::Node(Some(3))),
                            ],
                            Repetions {
                                min_count: 234,
                                max_count: 456
                            },
                        ))),
                        input_parsing::Node(Some(4)),
                    ),
                    (
                        EdgePattern::Simple(SimpleEdge(Some(2))),
                        input_parsing::Node(Some(5))
                    )
                ]
            }
        ),
        Pattern {
            start_node: input_parsing::Node(Some(1)),
            pattern_fragments: vec![
                (
                    EdgePattern::VariableLengthComplex(Box::new((
                        vec![
                            (SimpleEdge(Some(0)), input_parsing::Node(Some(2))),
                            (SimpleEdge(Some(0)), input_parsing::Node(Some(3))),
                        ],
                        Repetions {
                            min_count: 234,
                            max_count: 456
                        },
                    ))),
                    input_parsing::Node(Some(4)),
                ),
                (
                    EdgePattern::Simple(SimpleEdge(Some(2))),
                    input_parsing::Node(Some(5))
                )
            ]
        }
    );

    assert_eq!(
        query_engine.find_subpattern_after_edge_label(
            0,
            &Pattern {
                start_node: input_parsing::Node(Some(0)),
                pattern_fragments: vec![
                    (
                        EdgePattern::Simple(SimpleEdge(Some(0))),
                        input_parsing::Node(Some(1))
                    ),
                    (
                        EdgePattern::Simple(SimpleEdge(Some(0))),
                        input_parsing::Node(Some(2))
                    )
                ]
            }
        ),
        Pattern {
            start_node: input_parsing::Node(Some(2)),
            pattern_fragments: Vec::new()
        },
    )
}

// Helper function to create a simple graph with structure: A -> B -> C
fn create_simple_graph() -> Graph {
    let mut graph = Graph::new(3, 2);
    graph.add_node(0, "A".to_string(), vec![0]);
    graph.add_node(1, "B".to_string(), vec![1]);
    graph.add_node(2, "C".to_string(), vec![2]);
    graph.add_edge(0, 0, 0, 1);
    graph.add_edge(1, 1, 1, 2);
    graph
}
