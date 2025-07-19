use std::io::{self, Write};

mod graph;
mod input_parsing;
mod output_parsing;
mod query;

#[cfg(test)]
mod query_tests;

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
    loop {
        let mut line: String = String::new();
        stdin.read_line(&mut line).unwrap();
        let command = input_parsing::parse_command(line);
        match command {
            input_parsing::Command::GetParams => {
                let _ = stdout.write(
                    output_parsing::parse_get_params_result(graph.get_parameters()).as_bytes(),
                );
            }
            input_parsing::Command::GetNode(id) => {
                let node = graph.get_node_by_id(id);
                let _ = stdout.write(output_parsing::parse_get_node_results(id, node).as_bytes());
            }
            input_parsing::Command::GetEdge(id) => {
                let edge = graph.get_edge_by_id(id);
                let _ = stdout.write(output_parsing::parse_get_edge_results(id, edge).as_bytes());
            }
            input_parsing::Command::Startpoints(pattern) => {
                let result: Vec<usize> = todo!();
                let _ = stdout.write(output_parsing::parse_startpoints_results(result).as_bytes());
            }
            input_parsing::Command::Endpoints(pattern) => {
                let result: Vec<usize> = todo!();
                let _ = stdout.write(output_parsing::parse_endpoints_results(result).as_bytes());
            }
            input_parsing::Command::Pairs(pattern) => {
                let result: Vec<(usize, usize, u32)> = todo!();
                let _ = stdout.write(output_parsing::parse_pairs_results(result).as_bytes());
            }
            input_parsing::Command::Exit => return,
        }
    }
}
