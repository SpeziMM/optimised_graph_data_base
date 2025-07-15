use std::io;

mod input_parsing;

mod graph;

fn main() {
    let stdin = io::stdin();
    let stdout = io::stdout();

    //Parse parameters
    let mut parameter_line: String = String::new();
    stdin.read_line(&mut parameter_line).unwrap();
    let (n,m) = input_parsing::parse_params(parameter_line);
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

    loop {
        let mut line: String = String::new();
        stdin.read_line(&mut line).unwrap();
        let command = input_parsing::parse_command(line);
        match command {
            input_parsing::Command::GetParams => todo!(),
            input_parsing::Command::GetNode(id) => todo!(),
            input_parsing::Command::GetEdge(id) => todo!(),
            input_parsing::Command::Startpoints(pattern) => todo!(),
            input_parsing::Command::Endpoints(pattern) => todo!(),
            input_parsing::Command::Pairs(pattern) => todo!(),
            input_parsing::Command::Exit => return,
        }
    }
}
