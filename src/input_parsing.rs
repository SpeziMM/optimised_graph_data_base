/// enum representing input commands (doesn't include the setup commands)
#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    GetParams,
    /// (node id)
    GetNode(usize),
    /// (edge id)
    GetEdge(usize),
    Startpoints(Pattern),
    Endpoints(Pattern),
    Pairs(Pattern),
    Exit,
}

/// represents an input pattern
#[derive(Debug, PartialEq, Eq)]
pub struct Pattern {
    pub start_node: Node,
    pub pattern_fragments: Vec<(EdgePattern, Node)>,
}

/// represents a node with an optional label
#[derive(Debug, PartialEq, Eq)]
pub struct Node(pub Option<String>);

/// represents an edge with an optional label
#[derive(Debug, PartialEq, Eq)]
pub struct SimpleEdge(pub Option<String>);

/// represents an edge pattern between nodes
#[derive(Debug, PartialEq, Eq)]
pub enum EdgePattern {
    /// just a simple edge
    Simple(SimpleEdge),
    /// a pattern of variable length that just contains a simple edge
    VariableLengthSimple(Box<(SimpleEdge, Repetions)>),
    /// a pattern of variable length that contains a complex pattern
    VariableLengthComplex(Box<(Vec<(SimpleEdge, Node)>, Repetions)>),
}

/// the number of times an edge pattern can be repeated
///
/// if max_count is zero, then the amount of possible repetitions is not bounded from above
#[derive(Debug, PartialEq, Eq)]
pub struct Repetions {
    pub min_count: u32,
    pub max_count: u32,
}

impl Repetions {
    /// whether the amount of possible repetions is bounded from above
    pub fn is_upper_bounded(&self) -> bool {
        self.max_count != 0
    }
}

/// parsing the "PARAMETERS" command, returns a tuple of (number_nodes, number_edges)
pub fn parse_params(input: String) -> (usize, usize) {
    // bounds of the first number (number of nodes) in the input string
    let start_nodes = 11;
    let end_nodes = find_next_index_with_char(&input, start_nodes, ' ');

    // bounds of the second number (number of edges) in the input string
    let start_edges = end_nodes + 1;
    let end_edges = input.len() - 1;

    let num_nodes = input[start_nodes..end_nodes]
        .parse()
        .expect("parsing error");
    let num_edges = input[start_edges..end_edges]
        .parse()
        .expect("parsing error");

    (num_nodes, num_edges)
}

/// parsing the "ADD NODE" command, returns a tuple of (node id, value, labels)
pub fn parse_add_node(input: String) -> (usize, String, Vec<String>) {
    // bounds of the id in the input string
    let start_id = 9;
    let end_id = find_next_index_with_char(&input, start_id, ' ');

    // bounds of the value in the input string
    let start_value = end_id + 2;
    let end_value = find_next_index_with_char(&input, start_value, '"');

    let mut labels = Vec::new();

    let mut start_label = std::cmp::min(end_value + 2, input.len() - 1);

    loop {
        match input[start_label..]
            .find(' ')
            .or_else(|| input[start_label..].find('\n'))
        {
            None => break,
            Some(found_idx) => {
                if found_idx == 0 {
                    break;
                }

                let end_label = start_label + found_idx;
                labels.push(input[start_label..end_label].to_string());
                start_label = end_label + 1;
            }
        }
    }

    let id = input[start_id..end_id].parse().expect("parsing error");
    let value = input[start_value..end_value].to_string();

    (id, value, labels)
}

/// parsing the "ADD EDGE" command, returns a tuple of (edge id, source node id, target node id, label)
pub fn parse_add_edge(input: String) -> (usize, usize, usize, String) {
    // bounds of the edge id in the input string
    let start_edge_id = 9;
    let end_edge_id = find_next_index_with_char(&input, start_edge_id, ' ');

    // bounds of the source node id in the input string
    let start_source_id = end_edge_id + 1;
    let end_source_id = find_next_index_with_char(&input, start_source_id, ' ');

    // bounds of the target node id in the input string
    let start_target_id = end_source_id + 1;
    let end_target_id = find_next_index_with_char(&input, start_target_id, ' ');

    // bounds of the label in the input string
    let start_label = end_target_id + 1;
    let end_label = input.len() - 1;

    let edge_id = input[start_edge_id..end_edge_id]
        .parse()
        .expect("parsing error");
    let source_id = input[start_source_id..end_source_id]
        .parse()
        .expect("parsing error");
    let target_id = input[start_target_id..end_target_id]
        .parse()
        .expect("parsing error");
    let label = input[start_label..end_label].to_string();

    (edge_id, source_id, target_id, label)
}

/// returns the index of the next occurrence of the character, panics if there is no occurrence after start_idx
fn find_next_index_with_char(string: &str, start_idx: usize, character: char) -> usize {
    string[start_idx..].find(character).unwrap() + start_idx
}

/// parse any non-setup command
pub fn parse_command(input: String) -> Command {
    todo!()
}

#[cfg(test)]
mod unit_tests {
    use super::*;

    #[test]
    fn test_parse_params() {
        assert_eq!(parse_params("PARAMETERS 2 5\n".to_string()), (2, 5));
        assert_eq!(
            parse_params("PARAMETERS 15 38294\n".to_string()),
            (15, 38294)
        );
    }

    #[test]
    fn test_parse_add_node() {
        assert_eq!(
            parse_add_node("ADD NODE 0 \"value\"\n".to_string()),
            (0, "value".to_string(), Vec::new())
        );
        assert_eq!(
            parse_add_node("ADD NODE 0 \"value\" \n".to_string()),
            (0, "value".to_string(), Vec::new())
        );
        assert_eq!(
            parse_add_node("ADD NODE 0 \"value\" label\n".to_string()),
            (0, "value".to_string(), vec!["label".to_string()])
        );
        assert_eq!(
            parse_add_node("ADD NODE 2737935 \"b\" a b c label5 82\n".to_string()),
            (
                2737935,
                "b".to_string(),
                vec![
                    "a".to_string(),
                    "b".to_string(),
                    "c".to_string(),
                    "label5".to_string(),
                    "82".to_string()
                ]
            )
        );
    }

    #[test]
    fn test_parse_add_edge() {
        assert_eq!(
            parse_add_edge("ADD EDGE 0 1 2 abcd\n".to_string()),
            (0, 1, 2, "abcd".to_string())
        );
        assert_eq!(
            parse_add_edge(
                "ADD EDGE 34785 2349085 9283745 hwuefihu83945uzhtwserodf8\n".to_string()
            ),
            (
                34785,
                2349085,
                9283745,
                "hwuefihu83945uzhtwserodf8".to_string()
            )
        );
    }
}
