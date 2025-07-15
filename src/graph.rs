use std::{collections::BTreeSet, usize};

#[derive(Debug, PartialEq, Eq, Default, Clone)]
pub struct Node {
    pub value: String,
    pub labels: BTreeSet<String>,
    pub outgoing_edges: Vec<usize>,
    pub incoming_edges: Vec<usize>,
}

#[derive(Debug, PartialEq, Eq, Default, Clone)]
pub struct Edge {
    pub label: String,
    pub start: usize,
    pub end: usize,
}

pub struct Graph {
    nodes: Vec<Node>,
    edges: Vec<Edge>,
    label_to_node: BTreeSet<(String, usize)>,
    label_to_edge: BTreeSet<(String, usize)>,
}

impl Graph {
    pub fn new(n: usize, m: usize) -> Self {
        Self {
            nodes: vec![Node::default(); n],
            edges: vec![Edge::default(); m],
            label_to_node: BTreeSet::new(),
            label_to_edge: BTreeSet::new(),
        }
    }

    pub fn add_node(&mut self, id: usize, value: String, labels: Vec<String>) {
        for label in labels.iter() {
            self.label_to_node.insert((label.clone(), id));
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

    pub fn add_edge(&mut self, id: usize, label: String, start: usize, end: usize) {
        self.label_to_edge.insert((label.clone(), id));
        self.edges[id] = Edge {
            label: label,
            start: start,
            end: end,
        };
        self.nodes[start].outgoing_edges.push(id);
        self.nodes[end].incoming_edges.push(id);
    }

    pub fn get_parameters(&self) -> (usize, usize) {
        return (self.nodes.len(), self.edges.len());
    }

    pub fn get_node_by_id(&self, id: usize) -> &Node {
        return &self.nodes[id];
    }

    pub fn get_edge_by_id(&self, id: usize) -> &Edge {
        return &self.edges[id];
    }

    pub fn get_nodes_by_label(&self, label: &str) -> Vec<&Node> {
        self.label_to_node
            .range((label.to_string(), 0)..(label.to_string(), usize::MAX))
            .map(|(_, id)| &self.nodes[*id])
            .collect()
    }

    pub fn get_edges_by_label(&self, label: &str) -> Vec<&Edge> {
        self.label_to_edge
            .range((label.to_string(), 0)..(label.to_string(), usize::MAX))
            .map(|(_, id)| &self.edges[*id])
            .collect()
    }

    pub fn node_has_label(&self, node_id: usize, label: &str) -> bool {
        self.nodes[node_id].labels.contains(label)
    }

    pub fn edge_has_label(&self, edge_id: usize, label: &str) -> bool {
        self.edges[edge_id].label == *label
    }

    pub fn get_outgoing_edges(&self, id: usize) -> &Vec<usize> {
        &self.nodes[id].outgoing_edges
    }

    pub fn get_incoming_edges(&self, id: usize) -> &Vec<usize> {
        &self.nodes[id].incoming_edges
    }
}
