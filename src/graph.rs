use std::{collections::BTreeSet, usize};

pub struct Node {
    pub value: String,
    pub labels: BTreeSet<String>,
    pub outgoing_edges: Vec<usize>,
    pub incoming_edges: Vec<usize>,
}

pub struct Edge {
    pub label: String,
    pub start: usize,
    pub end: usize,
}

pub struct Graph<'a> {
    nodes: Vec<Node>,
    edges: Vec<Edge>,
    label_to_node: BTreeSet<(&'a str, usize)>,
    label_to_edge: BTreeSet<(&'a str, usize)>,
}

impl<'a> Graph<'a> {
    fn new(n: usize, m: usize) -> Self {
        Self {
            nodes: Vec::with_capacity(n),
            edges: Vec::with_capacity(m),
            label_to_node: BTreeSet::new(),
            label_to_edge: BTreeSet::new(),
        }
    }

    fn add_node(&'a mut self, id: usize, value: String, labels: Vec<String>) {
        self.nodes[id] = Node {
            value: value,
            labels: BTreeSet::new(),
            outgoing_edges: Vec::new(),
            incoming_edges: Vec::new(),
        };
        for label in labels {
            self.nodes[id].labels.insert(label);
        }

        for label in self.nodes[id].labels.iter() {
            self.label_to_node.insert((label, id));
        }
    }

    fn add_edge(&'a mut self, id: usize, label: String, start: usize, end: usize) {
        self.edges[id] = Edge {
            label: label,
            start: start,
            end: end,
        };
        self.nodes[start].outgoing_edges.push(id);
        self.nodes[end].incoming_edges.push(id);
        self.label_to_edge.insert((&self.edges[id].label, id));
    }

    fn get_node_by_id(&self, id: usize) -> &Node {
        return &self.nodes[id];
    }

    fn get_edge_by_id(&self, id: usize) -> &Edge {
        return &self.edges[id];
    }

    fn get_nodes_by_label(&self, label: &str) -> Vec<&Node> {
        self.label_to_node
            .range((label, 0)..(label, usize::MAX))
            .map(|(_, id)| &self.nodes[*id])
            .collect()
    }

    fn get_edges_by_label(&self, label: &str) -> Vec<&Edge> {
        self.label_to_edge
            .range((label, 0)..(label, usize::MAX))
            .map(|(_, id)| &self.edges[*id])
            .collect()
    }

    fn node_has_label(&self, node_id: usize, label: &String) -> bool {
        self.nodes[node_id].labels.contains(label)
    }

    fn edge_has_label(&self, edge_id: usize, label: &String) -> bool {
        self.edges[edge_id].label == *label
    }

    fn get_outgoing_edges(&self, id: usize) -> &Vec<usize> {
        &self.nodes[id].outgoing_edges
    }

    fn get_incoming_edges(&self, id: usize) -> &Vec<usize> {
        &self.nodes[id].incoming_edges
    }
}
