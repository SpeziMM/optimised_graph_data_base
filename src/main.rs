use std::io::{self, Write};

mod graph;
mod input_parsing;
mod output_parsing;
mod query;
mod dfs_search_engine;
mod bfs_search_engine;
mod search_helpers;
mod variable_length_dfs_search;
mod variable_length_bfs_search;

#[cfg(test)]
mod query_tests;
mod search_helpers_test;

fn main() {
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    //Parse parameters
    let mut parameter_line: String = String::new();
    stdin.read_line(&mut parameter_line).unwrap();
    let (n, m) = input_parsing::parse_params(parameter_line);
    let mut graph = graph::Graph::new(n, m);

    //Parse nodes
    for _ in 0..n {
        let mut line: String = String::new();
        stdin.read_line(&mut line).unwrap();
        let (id, value, labels) = input_parsing::parse_add_node(line);
        graph.add_node(id, value, labels);
    }

    //Parse edges
    for _ in 0..n {
        let mut line: String = String::new();
        stdin.read_line(&mut line).unwrap();
        let (id, start, end, label) = input_parsing::parse_add_edge(line);
        graph.add_edge(id, label, start, end);
    }

    //Parse commands
    let mut query_engine = query::QueryEngine::new(graph);
    
    loop {
        let mut line: String = String::new();
        stdin.read_line(&mut line).unwrap();
        let command = input_parsing::parse_command(line);
        let response = query_engine.execute_command(command);
        
        if response.is_empty() {
            return; // Exit command
        }
        
        let _ = stdout.write(response.as_bytes());
    }
}
