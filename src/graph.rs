use std::{collections::BTreeSet, usize};

/// Data structure for the nodes of the graph. Has an id, a value, labels and stores the ids of incoming and outgoing edges
#[derive(Debug, PartialEq, Eq, Default, Clone)]
pub struct Node {
    pub value: String,
    pub labels: BTreeSet<String>,
    pub outgoing_edges: Vec<usize>,
    pub incoming_edges: Vec<usize>,
}

/// Data structure for the edges of the graph. Has an id, a label and the ids of the start and end node
#[derive(Debug, PartialEq, Eq, Default, Clone)]
pub struct Edge {
    pub label: String,
    pub start: usize,
    pub end: usize,
}

/// Data structure for a graph. Consists of labeled nodes and edges
pub struct Graph {
    // Vector storing all the nodes of the graph
    nodes: Vec<Node>,
    // Vector storing all the edges of the graph
    edges: Vec<Edge>,
    // Stores sorted pairs of (label, node_id). Used to access nodes by label
    label_to_node: BTreeSet<(String, usize)>,
    // Stores sorted pairs of (label, edge_id). Used to access edges by label
    label_to_edge: BTreeSet<(String, usize)>,
}

impl Graph {
    /// Constructs a new graph with n nodes and m edges
    pub fn new(n: usize, m: usize) -> Self {
        Self {
            nodes: vec![Node::default(); n],
            edges: vec![Edge::default(); m],
            label_to_node: BTreeSet::new(),
            label_to_edge: BTreeSet::new(),
        }
    }

    /// Adds a new node with the given parameters to the graph
    pub fn add_node(&mut self, id: usize, value: String, labels: Vec<String>) {
        for label in labels.iter() {
            self.label_to_node.insert((label.to_owned(), id));
        }

        self.nodes[id] = Node {
            value: value,
            labels: BTreeSet::new(),
            outgoing_edges: Vec::new(),
            incoming_edges: Vec::new(),
        };
        for label in labels {
            self.nodes[id].labels.insert(label);
        }
    }

    /// Adds a new edge with the given parameters to the graph
    pub fn add_edge(&mut self, id: usize, label: String, start: usize, end: usize) {
        self.label_to_edge.insert((label.to_owned(), id));
        self.edges[id] = Edge {
            label: label,
            start: start,
            end: end,
        };
        self.nodes[start].outgoing_edges.push(id);
        self.nodes[end].incoming_edges.push(id);
    }

    /// Gets the parameters of the graph (#nodes, #edges)
    pub fn get_parameters(&self) -> (usize, usize) {
        return (self.nodes.len(), self.edges.len());
    }

    /// Gets the parameters of the graph (#nodes, #edges)
    pub fn get_node_by_id(&self, id: usize) -> &Node {
        return &self.nodes[id];
    }

    /// Gets a reference to the edge by the id
    pub fn get_edge_by_id(&self, id: usize) -> &Edge {
        return &self.edges[id];
    }

    /// Gets the ids of all the nodes with the given label
    pub fn get_nodes_by_label(&self, label: &str) -> Vec<usize> {
        self.label_to_node
            .range((label.to_owned(), 0)..(label.to_owned(), usize::MAX))
            .map(|(_, id)| *id)
            .collect()
    }

    /// Gets the ids of all the edges with the given label
    pub fn get_edges_by_label(&self, label: &str) -> Vec<usize> {
        self.label_to_edge
            .range((label.to_owned(), 0)..(label.to_owned(), usize::MAX))
            .map(|(_, id)| *id)
            .collect()
    }

    /// Checks whether the node with the given id has the given label
    pub fn node_has_label(&self, node_id: usize, label: &str) -> bool {
        self.nodes[node_id].labels.contains(label)
    }

    /// Checks whether the edge with the given id has the given label
    pub fn edge_has_label(&self, edge_id: usize, label: &str) -> bool {
        self.edges[edge_id].label == *label
    }

    /// Gets ids of all outgoing edges of the node with the given id
    pub fn get_outgoing_edges(&self, id: usize) -> &Vec<usize> {
        &self.nodes[id].outgoing_edges
    }

    /// Gets ids of all incoming edges of the node with the given id
    pub fn get_incoming_edges(&self, id: usize) -> &Vec<usize> {
        &self.nodes[id].incoming_edges
    }
    
    pub(crate) fn get_all_node_ids(&self) -> Vec<usize> {
        (0..self.nodes.len()).collect()
    }
}

/// The unit tests for the graph module
#[cfg(test)]
mod unit_tests {
    use super::*;

    /// Tests whether the graph creation is working properly, in specific, if the fields are initialized correctly
    #[test]
    fn test_graph_creation() {
        let graph = Graph::new(5, 3);
        assert_eq!(graph.nodes.len(), 5);
        assert_eq!(graph.edges.len(), 3);
        assert_eq!(graph.label_to_node.len(), 0);
        assert_eq!(graph.label_to_edge.len(), 0);
    }

    /// Tests whether adding a node is working correctly.
    /// This especially tests, if the data structures of the graph are in the correct state
    #[test]
    fn test_add_node() {
        let mut graph = Graph::new(1, 0);
        graph.add_node(0, "test".to_string(), vec!["label".to_string()]);

        let node = &graph.nodes[0];
        assert_eq!(node.value, "test", "Wrong value");
        assert!(node.labels.contains(&"label".to_string()), "Label not set");
        assert_eq!(node.incoming_edges.len(), 0, "Incoming edges incorrect");
        assert_eq!(node.outgoing_edges.len(), 0, "Outgoing edges incorrect");
        assert!(
            graph.label_to_node.contains(&("label".to_string(), 0)),
            "Node not added to the label data structure"
        );
        assert!(graph.label_to_edge.is_empty());
    }

    /// Tests whether adding a edge is working correctly.
    /// This especially tests, if the data structures of the graph and the nodes of the graph are in the correct state
    #[test]
    fn test_add_edge() {
        let mut graph = Graph::new(2, 2);
        graph.add_node(0, "test".to_string(), Vec::new());
        graph.add_node(1, "test".to_string(), Vec::new());
        graph.add_edge(1, "label".to_string(), 0, 1);

        let edge = &graph.edges[1];
        assert_eq!(edge.label, "label", "Wrong label");
        assert_eq!(edge.start, 0, "wrong start node");
        assert_eq!(edge.end, 1, "wrong end node");
        assert!(
            graph.label_to_edge.contains(&("label".to_string(), 1)),
            "Edge not added to the label data structure"
        );
        assert!(graph.label_to_node.is_empty());

        assert_eq!(graph.nodes[0].outgoing_edges.len(), 1);
        assert_eq!(graph.nodes[0].incoming_edges.len(), 0);
        assert!(graph.nodes[0].outgoing_edges.contains(&1));

        assert_eq!(graph.nodes[1].incoming_edges.len(), 1);
        assert_eq!(graph.nodes[1].outgoing_edges.len(), 0);
        assert!(graph.nodes[1].incoming_edges.contains(&1));
    }

    /// Tests whether getting the parameters of the graph returns the correct values
    #[test]
    fn test_get_parameters() {
        let graph = Graph::new(22, 71);
        assert_eq!(graph.get_parameters(), (22, 71))
    }

    /// Tests whether getting a node returns the correct node with the correct values
    #[test]
    fn test_get_node() {
        let mut graph = Graph::new(2, 0);
        graph.add_node(0, "test".to_string(), vec!["false".to_string()]);
        graph.add_node(1, "test".to_string(), vec!["correct".to_string()]);
        let mut labels = BTreeSet::new();
        labels.insert("correct".to_string());
        assert_eq!(
            *graph.get_node_by_id(1),
            Node {
                value: "test".to_string(),
                labels: labels,
                outgoing_edges: Vec::new(),
                incoming_edges: Vec::new()
            }
        )
    }

    /// Tests whether getting an edge returns the correct edge with the correct values
    #[test]
    fn test_get_edge() {
        let mut graph = Graph::new(2, 2);
        graph.add_node(0, "test".to_string(), Vec::new());
        graph.add_node(1, "test".to_string(), Vec::new());
        graph.add_edge(0, "false".to_string(), 0, 1);
        graph.add_edge(1, "correct".to_string(), 0, 1);
        assert_eq!(
            *graph.get_edge_by_id(1),
            Edge {
                label: "correct".to_string(),
                start: 0,
                end: 1
            }
        )
    }

    /// Tests whether getting nodes with a given label returns all the correct nodes
    #[test]
    fn test_get_nodes_by_label() {
        let mut graph = Graph::new(3, 0);
        graph.add_node(0, "test".to_string(), vec!["correct".to_string()]);
        graph.add_node(1, "test".to_string(), vec!["correct".to_string()]);
        graph.add_node(2, "test".to_string(), vec!["false".to_string()]);

        let nodes = graph.get_nodes_by_label("correct");
        assert_eq!(nodes.len(), 2, "Found too many or not enough nodes");
        assert_eq!(nodes[0], 0);
        assert_eq!(nodes[1], 1);

        let empty = graph.get_nodes_by_label("lorum ipsum");
        assert!(empty.is_empty());
    }

    /// Tests whether getting edges with a given label returns all the correct edges
    #[test]
    fn test_get_edges_by_label() {
        let mut graph = Graph::new(2, 3);
        graph.add_node(0, "test".to_string(), vec![]);
        graph.add_node(1, "test".to_string(), vec![]);

        graph.add_edge(0, "correct".to_string(), 0, 1);
        graph.add_edge(1, "correct".to_string(), 0, 1);
        graph.add_edge(2, "false".to_string(), 0, 1);

        let edges = graph.get_edges_by_label("correct");
        assert_eq!(edges.len(), 2, "Found too many or not enough nodes");
        assert_eq!(edges[0], 0);
        assert_eq!(edges[1], 1);

        let empty = graph.get_edges_by_label("lorum ipsum");
        assert!(empty.is_empty());
    }

    /// Tests whether checking if a node has a given label returns the correct values
    #[test]
    fn test_node_has_label() {
        let mut graph = Graph::new(1, 0);
        graph.add_node(0, "test".to_string(), vec!["correct".to_string()]);

        assert!(graph.node_has_label(0, "correct"));
        assert!(!graph.node_has_label(0, "lorum ipsum"));
    }

    /// Tests whether checking if a edge has a given label returns the correct values
    #[test]
    fn test_edge_has_label() {
        let mut graph = Graph::new(2, 1);
        graph.add_node(0, "test".to_string(), vec![]);
        graph.add_node(1, "test".to_string(), vec![]);

        graph.add_edge(0, "correct".to_string(), 0, 1);

        assert!(graph.edge_has_label(0, "correct"));
        assert!(!graph.edge_has_label(0, "lorum ipsum"));
    }

    /// Tests whether getting the outgoing edges of a given node returns the ids all the correct edges
    #[test]
    fn test_get_outgoing_edges() {
        let mut graph = Graph::new(3, 2);
        graph.add_node(0, "test".to_string(), vec![]);
        graph.add_node(1, "test".to_string(), vec![]);
        graph.add_node(2, "test".to_string(), vec![]);

        graph.add_edge(0, "correct".to_string(), 0, 1);
        graph.add_edge(1, "correct".to_string(), 0, 2);

        let outgoing_id0 = graph.get_outgoing_edges(0);
        assert_eq!(outgoing_id0.len(), 2);
        assert_eq!(outgoing_id0[0], 0);
        assert_eq!(outgoing_id0[1], 1);

        let outgoing_id1 = graph.get_outgoing_edges(1);
        assert!(outgoing_id1.is_empty())
    }

    /// Tests whether getting the incoming edges of a given node returns the ids all the correct edges
    #[test]
    fn test_get_incoming_edges() {
        let mut graph = Graph::new(3, 2);
        graph.add_node(0, "test".to_string(), vec![]);
        graph.add_node(1, "test".to_string(), vec![]);
        graph.add_node(2, "test".to_string(), vec![]);

        graph.add_edge(0, "correct".to_string(), 0, 1);
        graph.add_edge(1, "correct".to_string(), 0, 2);

        let incoming_id1 = graph.get_incoming_edges(1);
        assert_eq!(incoming_id1.len(), 1);
        assert_eq!(incoming_id1[0], 0);

        let incoming_id2 = graph.get_incoming_edges(2);
        assert_eq!(incoming_id2.len(), 1);
        assert_eq!(incoming_id2[0], 1);

        let incoming_id0 = graph.get_incoming_edges(0);
        assert!(incoming_id0.is_empty())
    }
}
