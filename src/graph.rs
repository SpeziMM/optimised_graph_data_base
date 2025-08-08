use std::collections::VecDeque;

use rustc_hash::FxHashSet;

use crate::helpers::search_helpers::{SearchHelpers, VariablePathState};

/// Data structure for the nodes of the graph. Has an id, a value, labels and stores the ids of incoming and outgoing edges
#[derive(Debug, PartialEq, Eq, Default, Clone)]
pub struct Node {
    pub value: String,
    pub labels: FxHashSet<usize>,
    pub outgoing_edges: Vec<usize>,
    pub incoming_edges: Vec<usize>,
}

/// Data structure for the edges of the graph. Has an id, a label and the ids of the start and end node
#[derive(Debug, PartialEq, Eq, Default, Clone)]
pub struct Edge {
    pub label: usize,
    pub start: usize,
    pub end: usize,
}

/// Data structure for a graph. Consists of labeled nodes and edges
pub struct Graph {
    // Vector storing all the nodes of the graph
    nodes: Vec<Node>,
    // Vector storing all the edges of the graph
    edges: Vec<Edge>,
    // Used to access nodes by label
    label_to_node: Vec<Vec<usize>>,
    // Used to access edges by label
    label_to_edge: Vec<Vec<usize>>,

    distances_to_label: Vec<Vec<u32>>,
    distances_to_label_reverse: Vec<Vec<u32>>,


    // So we don't have to create a new Vector for every get_all_node_ids() call
    all_node_ids: Vec<usize>,
}

impl Graph {
    /// Constructs a new graph with n nodes and m edges
    pub fn new(n: usize, m: usize) -> Self {
        Self {
            nodes: vec![Node::default(); n],
            edges: vec![Edge::default(); m],
            label_to_node: Vec::new(),
            label_to_edge: Vec::new(),
            distances_to_label: Vec::new(),
            distances_to_label_reverse: Vec::new(),
            all_node_ids: (0..n).collect(),
        }
    }

    /// Adds a new node with the given parameters to the graph
    pub fn add_node(&mut self, id: usize, value: String, labels: Vec<usize>) {
        for &label in labels.iter() {
            while label >= self.label_to_node.len() {
                self.label_to_node.push(Vec::new());
                self.distances_to_label.push(Vec::new());
                self.distances_to_label_reverse.push(Vec::new())
            }
            self.label_to_node[label].push(id);
        }

        self.nodes[id] = Node {
            value: value,
            labels: FxHashSet::default(),
            outgoing_edges: Vec::new(),
            incoming_edges: Vec::new(),
        };
        for label in labels {
            self.nodes[id].labels.insert(label);
        }
    }

    /// Adds a new edge with the given parameters to the graph
    pub fn add_edge(&mut self, id: usize, label: usize, start: usize, end: usize) {
        while label >= self.label_to_edge.len() {
            self.label_to_edge.push(Vec::new());
        }
        self.label_to_edge[label].push(id);

        self.edges[id] = Edge {
            label: label,
            start: start,
            end: end,
        };
        self.nodes[start].outgoing_edges.push(id);
        self.nodes[end].incoming_edges.push(id);
    }

    /// Sorts the vectors inside label_to_node and label_to_edge
    pub fn sort_data_structures(&mut self) {
        for vector in self.label_to_node.iter_mut() {
            vector.sort_unstable();
        }
        for vector in self.label_to_edge.iter_mut() {
            vector.sort_unstable();
        }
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
    pub fn get_nodes_by_label(&self, label: usize) -> &[usize] {
        self.label_to_node[label].as_slice()
    }

    /// Gets the ids of all the edges with the given label
    pub fn get_edges_by_label(&self, label: usize) -> &[usize] {
        self.label_to_edge[label].as_slice()
    }

    /// Checks whether the node with the given id has the given label
    pub fn node_has_label(&self, node_id: usize, label: usize) -> bool {
        self.nodes[node_id].labels.contains(&label)
    }

    /// Checks whether the node with the given id has the given label, if no label is provided, then true is returned
    pub fn node_has_label_optional(&self, node_id: usize, label_optional: Option<usize>) -> bool {
        match label_optional {
            None => true,
            Some(label) => self.node_has_label(node_id, label),
        }
    }

    /// Checks whether the edge with the given id has the given label
    pub fn edge_has_label(&self, edge_id: usize, label: usize) -> bool {
        self.edges[edge_id].label == label
    }

    /// Gets ids of all outgoing edges of the node with the given id
    pub fn get_outgoing_edges(&self, id: usize) -> &[usize] {
        self.nodes[id].outgoing_edges.as_slice()
    }

    /// Gets ids of all incoming edges of the node with the given id
    pub fn get_incoming_edges(&self, id: usize) -> &[usize] {
        self.nodes[id].incoming_edges.as_slice()
    }

    pub(crate) fn get_all_node_ids(&self) -> &[usize] {
        self.all_node_ids.as_slice()
    }

    pub fn find_all_points_bfs(
        &self,
        start_state: &VariablePathState,
        reverse: bool,
        max_length: u32,
        end_node_label: Option<usize>,
    ) -> Vec<(usize, usize)> {
        let mut visited = FxHashSet::default();
        let mut queue = std::collections::VecDeque::new();
        let mut result: Vec<(usize, usize)> = Vec::new();

        visited.insert(start_state.current);
        let edges = SearchHelpers::get_edges(self, start_state.current, reverse);
        for &edge_id in edges {
            let next_node = SearchHelpers::get_neighbor(&self.edges[edge_id], reverse);
            if !start_state.seen.contains(next_node) {
                queue.push_back((next_node, 1));
            }
        }

        while let Some((node_id, length)) = queue.pop_front() {
            if length > max_length || start_state.seen.contains(node_id) || !visited.insert(node_id)
            {
                continue;
            }
            if self.node_has_label_optional(node_id, end_node_label) {
                result.push((node_id, length as usize));
            }

            let edges = SearchHelpers::get_edges(self, node_id, reverse);
            for &edge_id in edges {
                let next_node = SearchHelpers::get_neighbor(&self.edges[edge_id], reverse);
                if !visited.contains(&next_node) && !start_state.seen.contains(next_node) {
                    queue.push_back((next_node, length + 1));
                }
            }
        }
        result
    }

    /// Returns the shortest distance from
    pub fn get_distance_from_node_to_label(
        &self,
        label: usize,
        node_id: usize,
        reverse: bool,
    ) -> u32 {
        if reverse {
            self.distances_to_label_reverse[label][node_id]
        } else {
            self.distances_to_label[label][node_id]
        }
    }

    pub fn calculate_node_to_label_distances(&mut self, label: usize, reverse: bool) {
        if reverse && self.distances_to_label_reverse[label].is_empty()
            || self.distances_to_label[label].is_empty()
        {
            let start_nodes = self.get_nodes_by_label(label);
            let mut result = vec![u32::MAX; self.nodes.len()];
            let mut seen = vec![false; self.nodes.len()];
            let mut queue: VecDeque<(usize, u32)> = VecDeque::new();

            for start_node in start_nodes {
                queue.push_back((*start_node, 0));
                seen[*start_node] = true;
            }
            while let Some((node, layer)) = queue.pop_front() {
                result[node] = layer;
                
                let neighbors: Box<dyn Iterator<Item = usize>> = if !reverse {
                    Box::new(
                        self.get_node_by_id(node)
                            .incoming_edges
                            .iter()
                            .map(|edge_id| self.get_edge_by_id(*edge_id))
                            .map(|edge| edge.start),
                    )
                } else {
                    Box::new(
                        self.get_node_by_id(node)
                            .outgoing_edges
                            .iter()
                            .map(|edge_id| self.get_edge_by_id(*edge_id))
                            .map(|edge| edge.end),
                    )
                };

                for neighbor in neighbors {
                    if seen[neighbor] {
                        continue;
                    }
                    queue.push_back((neighbor, layer + 1));
                    seen[neighbor] = true;
                }
            }

            if reverse {
                self.distances_to_label_reverse[label] = result;
            } else {
                self.distances_to_label[label] = result;
            }
        }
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
        graph.add_node(0, "test".to_string(), vec![0]);

        let node = &graph.nodes[0];
        assert_eq!(node.value, "test", "Wrong value");
        assert!(node.labels.contains(&0), "Label not set");
        assert_eq!(node.incoming_edges.len(), 0, "Incoming edges incorrect");
        assert_eq!(node.outgoing_edges.len(), 0, "Outgoing edges incorrect");
        assert_eq!(
            graph.label_to_node,
            vec![vec![0]],
            "Node not added to the label data structure"
        );
        assert!(graph.label_to_edge.is_empty());
    }

    /// Tests whether adding an edge is working correctly.
    /// This especially tests, if the data structures of the graph and the nodes of the graph are in the correct state
    #[test]
    fn test_add_edge() {
        let mut graph = Graph::new(2, 2);
        graph.add_node(0, "test".to_string(), Vec::new());
        graph.add_node(1, "test".to_string(), Vec::new());
        graph.add_edge(1, 0, 0, 1);

        let edge = &graph.edges[1];
        assert_eq!(edge.label, 0, "Wrong label");
        assert_eq!(edge.start, 0, "wrong start node");
        assert_eq!(edge.end, 1, "wrong end node");
        assert_eq!(
            graph.label_to_edge,
            vec![vec![1]],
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
        graph.add_node(0, "test".to_string(), vec![0]);
        graph.add_node(1, "test".to_string(), vec![1]);
        let mut labels = FxHashSet::default();
        labels.insert(1);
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
        graph.add_edge(0, 0, 0, 1);
        graph.add_edge(1, 1, 0, 1);
        assert_eq!(
            *graph.get_edge_by_id(1),
            Edge {
                label: 1,
                start: 0,
                end: 1
            }
        )
    }

    /// Tests whether getting nodes with a given label returns all the correct nodes
    #[test]
    fn test_get_nodes_by_label() {
        let mut graph = Graph::new(3, 0);
        graph.add_node(0, "test".to_string(), vec![1]);
        graph.add_node(1, "test".to_string(), vec![1, 2]);
        graph.add_node(2, "test".to_string(), vec![2]);

        let nodes = graph.get_nodes_by_label(1);
        assert_eq!(nodes.len(), 2, "Found too many or not enough nodes");
        assert_eq!(nodes[0], 0);
        assert_eq!(nodes[1], 1);

        let empty = graph.get_nodes_by_label(0);
        assert!(empty.is_empty());
    }

    /// Tests whether getting edges with a given label returns all the correct edges
    #[test]
    fn test_get_edges_by_label() {
        let mut graph = Graph::new(2, 3);
        graph.add_node(0, "test".to_string(), vec![]);
        graph.add_node(1, "test".to_string(), vec![]);

        graph.add_edge(0, 1, 0, 1);
        graph.add_edge(1, 1, 0, 1);
        graph.add_edge(2, 2, 0, 1);

        let edges = graph.get_edges_by_label(1);
        assert_eq!(edges.len(), 2, "Found too many or not enough nodes");
        assert_eq!(edges[0], 0);
        assert_eq!(edges[1], 1);

        let empty = graph.get_edges_by_label(0);
        assert!(empty.is_empty());
    }

    /// Tests whether checking if a node has a given label returns the correct values
    #[test]
    fn test_node_has_label() {
        let mut graph = Graph::new(1, 0);
        graph.add_node(0, "test".to_string(), vec![0]);

        assert!(graph.node_has_label(0, 0));
        assert!(!graph.node_has_label(0, 1));
    }

    /// Tests whether checking if a edge has a given label returns the correct values
    #[test]
    fn test_edge_has_label() {
        let mut graph = Graph::new(2, 1);
        graph.add_node(0, "test".to_string(), vec![]);
        graph.add_node(1, "test".to_string(), vec![]);

        graph.add_edge(0, 0, 0, 1);

        assert!(graph.edge_has_label(0, 0));
        assert!(!graph.edge_has_label(0, 1));
    }

    /// Tests whether getting the outgoing edges of a given node returns the ids all the correct edges
    #[test]
    fn test_get_outgoing_edges() {
        let mut graph = Graph::new(3, 2);
        graph.add_node(0, "test".to_string(), vec![]);
        graph.add_node(1, "test".to_string(), vec![]);
        graph.add_node(2, "test".to_string(), vec![]);

        graph.add_edge(0, 0, 0, 1);
        graph.add_edge(1, 0, 0, 2);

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

        graph.add_edge(0, 0, 0, 1);
        graph.add_edge(1, 0, 0, 2);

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
