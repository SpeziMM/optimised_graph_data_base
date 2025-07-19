use crate::graph::{Edge, Graph};
use crate::input_parsing::{Node, SimpleEdge};
use crate::search_engine::SearchEngine;

#[test]
fn test_simple_edge_matches_pattern() {
    let graph = Graph::new(0, 0);
    let search_engine = SearchEngine::new(&graph);
    let edge = Edge {
        start: 0,
        end: 1,
        label: "A".to_string(),
    };
    let simple_edge = SimpleEdge(Some("A".to_string()));
    assert!(search_engine.edge_matches_pattern(&edge, &simple_edge));
    
    let invalid_simple_edge = SimpleEdge(Some("B".to_string()));
    assert!(!search_engine.edge_matches_pattern(&edge, &invalid_simple_edge));
}

#[test]
fn test_node_matches_pattern() {
    let mut graph = Graph::new(1, 0);
    graph.add_node(0, "A".to_string(), vec!["label1".to_string()]);

    let search_engine = SearchEngine::new(&graph);
    let neighbor = 0;
    let node_pattern = Node(Some("label1".to_string()));
    assert!(search_engine.node_matches_pattern(neighbor, &node_pattern.0));

    let invalid_node_pattern = Node(Some("label2".to_string()));
    assert!(!search_engine.node_matches_pattern(neighbor, &invalid_node_pattern.0));
}