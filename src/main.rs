use std::io::{self, Write};

use rustc_hash::FxHashMap;

use crate::parsing::input_parsing::{self, ParseCommandInstance};

mod graph;
mod parsing {
    pub(crate) mod input_parsing;
    pub(crate) mod output_parsing;
}
mod query;
mod helpers {
    pub(crate) mod search_helpers;
    pub(crate) mod variable_search_helpers;
}
mod search {
    pub(crate) mod optimized_seen;
    pub(crate) mod search_engine;
    pub(crate) mod variable_length_search;
}

#[cfg(test)]
mod own_tests {
    mod query_tests;
    mod search_helpers_test;
}

fn main() {
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    //Data Structures for converting labels to internal ids
    let mut node_labels: Vec<String> = Vec::new();
    let mut node_label_map: FxHashMap<String, usize> = FxHashMap::default();
    let mut edge_labels: Vec<String> = Vec::new();
    let mut edge_label_map: FxHashMap<String, usize> = FxHashMap::default();

    //Parse parameters
    let mut parameter_line: String = String::new();
    stdin.read_line(&mut parameter_line).unwrap();
    let (n, m) = input_parsing::parse_params(parameter_line.as_bytes());
    let mut graph = graph::Graph::new(n, m);

    //Parse nodes
    for _ in 0..n {
        let mut line: String = String::new();
        stdin.read_line(&mut line).unwrap();
        let (id, value, labels) =
            input_parsing::parse_add_node(line.as_bytes(), &mut node_labels, &mut node_label_map);
        graph.add_node(id, value, labels);
    }

    //Parse edges
    for _ in 0..m {
        let mut line: String = String::new();
        stdin.read_line(&mut line).unwrap();
        let (id, start, end, label) =
            input_parsing::parse_add_edge(line.as_bytes(), &mut edge_labels, &mut edge_label_map);
        graph.add_edge(id, label, start, end);
    }

    //Sort the graphs lookup stuctures, because query outputs might not be sorted otherwise
    graph.sort_data_structures();

    //Parse commands
    let mut query_engine = query::QueryEngine::new(graph);

    loop {
        let mut line: String = String::new();
        stdin.read_line(&mut line).unwrap();
        let command = ParseCommandInstance::new(line.as_bytes(), &node_label_map, &edge_label_map)
            .parse_command();
        let response =
            query_engine.execute_command(command, node_labels.as_slice(), edge_labels.as_slice());

        if response.is_empty() {
            return; // Exit command
        }

        let _ = stdout.write(response.as_bytes());
        let _ = stdout.flush();
    }
}
