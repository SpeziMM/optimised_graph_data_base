use crate::graph::{Edge, Graph};
use crate::helpers::search_helpers::SearchHelpers;
use crate::input_parsing::{Node, SimpleEdge};
use crate::parsing::input_parsing::{EdgePattern, Pattern, Repetions};

#[test]
fn test_simple_edge_matches_pattern() {
    let edge = Edge {
        start: 0,
        end: 1,
        label: 0,
    };
    let simple_edge = SimpleEdge(Some(0));
    assert!(SearchHelpers::edge_matches_pattern(&edge, simple_edge));

    let invalid_simple_edge = SimpleEdge(Some(1));
    assert!(!SearchHelpers::edge_matches_pattern(
        &edge,
        invalid_simple_edge
    ));
}

#[test]
fn test_node_matches_pattern() {
    let mut graph = Graph::new(1, 0);
    graph.add_node(0, "A".to_string(), vec![1]);

    let neighbor = 0;
    let node_pattern = Node(Some(1));
    assert!(SearchHelpers::node_matches_pattern(
        &graph,
        neighbor,
        node_pattern.0
    ));

    let invalid_node_pattern = Node(Some(0));
    assert!(!SearchHelpers::node_matches_pattern(
        &graph,
        neighbor,
        invalid_node_pattern.0
    ));
}

#[test]
fn test_pattern_contains_variable_length() {
    assert!(SearchHelpers::pattern_contains_variable_length(&Pattern {
        start_node: Node(None),
        pattern_fragments: vec![
            (EdgePattern::Simple(SimpleEdge(None)), Node(None)),
            (
                EdgePattern::VariableLengthSimple(Box::new((
                    SimpleEdge(None),
                    Repetions {
                        min_count: 1,
                        max_count: 2
                    }
                ))),
                Node(None)
            )
        ]
    }));
    assert!(SearchHelpers::pattern_contains_variable_length(&Pattern {
        start_node: Node(None),
        pattern_fragments: vec![
            (EdgePattern::Simple(SimpleEdge(None)), Node(None)),
            (
                EdgePattern::VariableLengthComplex(Box::new((
                    vec![(SimpleEdge(None), Node(None))],
                    Repetions {
                        min_count: 1,
                        max_count: 2
                    }
                ))),
                Node(None)
            )
        ]
    }));

    assert!(!SearchHelpers::pattern_contains_variable_length(&Pattern {
        start_node: Node(None),
        pattern_fragments: vec![(EdgePattern::Simple(SimpleEdge(None)), Node(None)),]
    }));
}

