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
    let end_nodes = find_next_index_with_char(input.as_bytes(), start_nodes, ' ' as u8);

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
    let end_id = find_next_index_with_char(input.as_bytes(), start_id, ' ' as u8);

    // bounds of the value in the input string
    let start_value = end_id + 2;
    let end_value = find_next_index_with_char(input.as_bytes(), start_value, '"' as u8);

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
    let end_edge_id = find_next_index_with_char(input.as_bytes(), start_edge_id, ' ' as u8);

    // bounds of the source node id in the input string
    let start_source_id = end_edge_id + 1;
    let end_source_id = find_next_index_with_char(input.as_bytes(), start_source_id, ' ' as u8);

    // bounds of the target node id in the input string
    let start_target_id = end_source_id + 1;
    let end_target_id = find_next_index_with_char(input.as_bytes(), start_target_id, ' ' as u8);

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
fn find_next_index_with_char(string: &[u8], start_idx: usize, character: u8) -> usize {
    let mut result = start_idx;
    for &c in string[start_idx..].iter() {
        if c == character as u8 {
            return result;
        }
        result += 1;
    }
    panic!("no matching char found");
}

/// parse any non-setup command
pub fn parse_command(input: String) -> Command {
    let bytes = input.as_bytes();

    if bytes[1] == 'X' as u8 {
        return Command::Exit;
    }

    // "GET" commands
    if bytes[0] == 'G' as u8 {
        if bytes[4] == 'P' as u8 {
            return Command::GetParams;
        }

        // bounds of the id in the string
        let start_id = 9;
        let end_id = input.len() - 1;

        let id = input[start_id..end_id].parse().expect("parsing error");

        if bytes[4] == 'N' as u8 {
            return Command::GetNode(id);
        }
        return Command::GetEdge(id);
    }

    if bytes[0] == 'S' as u8 {
        Command::Startpoints(parse_pattern(bytes, 12))
    } else if bytes[0] == 'E' as u8 {
        Command::Endpoints(parse_pattern(bytes, 10))
    } else {
        Command::Pairs(parse_pattern(bytes, 6))
    }
}

fn parse_pattern(input: &[u8], start_idx: usize) -> Pattern {
    let mut running_idx = start_idx;

    let mut pattern = Pattern {
        start_node: parse_node(input, &mut running_idx),
        pattern_fragments: Vec::new(),
    };

    while running_idx < input.len() - 1 {
        pattern.pattern_fragments.push((
            parse_edge_pattern(input, &mut running_idx),
            parse_node(input, &mut running_idx),
        ));
    }

    pattern
}

fn parse_node(input: &[u8], running_idx: &mut usize) -> Node {
    // node without a label
    if input[*running_idx + 1] == ')' as u8 {
        *running_idx += 2;
        return Node(None);
    }

    let end_label = find_next_index_with_char(input, *running_idx, ')' as u8);
    let result = Node(Some(unsafe {
        // SAFETY: we are only working with utf8 chars
        String::from_utf8_unchecked(input[*running_idx + 1..end_label].to_vec())
    }));
    *running_idx = end_label + 1;
    result
}

fn parse_edge_pattern(input: &[u8], running_idx: &mut usize) -> EdgePattern {
    // simple edge or variable length simple
    if input[*running_idx] == '-' as u8 {
        let simple_edge = parse_simple_edge(input, running_idx);

        // variable length
        if input[*running_idx] == '{' as u8 {
            EdgePattern::VariableLengthSimple(Box::new((
                simple_edge,
                parse_repetitions(input, running_idx),
            )))
        } else {
            EdgePattern::Simple(simple_edge)
        }
    } else {
        let mut pattern_fragments = Vec::new();
        *running_idx += 1;
        while input[*running_idx] == '-' as u8 {
            pattern_fragments.push((
                parse_simple_edge(input, running_idx),
                parse_node(input, running_idx),
            ));
        }
        *running_idx += 1;
        EdgePattern::VariableLengthComplex(Box::new((
            pattern_fragments,
            parse_repetitions(input, running_idx),
        )))
    }
}

fn parse_simple_edge(input: &[u8], running_idx: &mut usize) -> SimpleEdge {
    // no label
    if input[*running_idx + 1] == '-' as u8 {
        *running_idx += 3;
        return SimpleEdge(None);
    }

    let end_label = find_next_index_with_char(input, *running_idx + 1, '-' as u8);
    let result = SimpleEdge(Some(unsafe {
        String::from_utf8_unchecked(input[*running_idx + 1..end_label].to_vec())
    }));
    *running_idx = end_label + 2;
    result
}

fn parse_repetitions(input: &[u8], running_idx: &mut usize) -> Repetions {
    let comma_pos = find_next_index_with_char(input, *running_idx, ',' as u8);

    let min_reps = parse_u32(input, *running_idx + 1, comma_pos);

    if input[comma_pos + 1] == '-' as u8 {
        *running_idx = comma_pos + 3;
        Repetions {
            min_count: min_reps,
            max_count: 0,
        }
    } else {
        let end_bracket_pos = find_next_index_with_char(input, comma_pos, '}' as u8);

        let max_reps = parse_u32(input, comma_pos + 1, end_bracket_pos);

        *running_idx = end_bracket_pos + 1;
        Repetions {
            min_count: min_reps,
            max_count: max_reps,
        }
    }
}

/// parses a section of a u8 slice to a number
///
/// the section is [from, to)
///
/// the u8s are interpreted as utf8 chars
///
/// does not check whether the chars represent numbers
fn parse_u32(input: &[u8], from: usize, to: usize) -> u32 {
    let mut result = 0;
    let mut idx = from;

    while idx < to {
        result = result * 10 + input[idx] as u32 - 48;
        idx += 1;
    }
    result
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

    #[test]
    fn test_parse_command_simple() {
        assert_eq!(parse_command("EXIT\n".to_string()), Command::Exit);
        assert_eq!(
            parse_command("GET PARAMETERS\n".to_string()),
            Command::GetParams
        );
        assert_eq!(
            parse_command("GET NODE 0\n".to_string()),
            Command::GetNode(0)
        );
        assert_eq!(
            parse_command("GET NODE 7894392\n".to_string()),
            Command::GetNode(7894392)
        );
        assert_eq!(
            parse_command("GET EDGE 1\n".to_string()),
            Command::GetEdge(1)
        );
        assert_eq!(
            parse_command("GET EDGE 89123743\n".to_string()),
            Command::GetEdge(89123743)
        );
    }

    #[test]
    fn test_parse_command_with_pattern() {
        assert_eq!(
            parse_command("PAIRS ()-->()\n".to_string()),
            Command::Pairs(Pattern {
                start_node: Node(None),
                pattern_fragments: vec![(EdgePattern::Simple(SimpleEdge(None)), Node(None))]
            })
        );
        assert_eq!(
            parse_command("ENDPOINTS (Start)-EDGE->(Finish)".to_string()),
            Command::Endpoints(Pattern {
                start_node: Node(Some("Start".to_string())),
                pattern_fragments: vec![(
                    EdgePattern::Simple(SimpleEdge(Some("EDGE".to_string()))),
                    Node(Some("Finish".to_string()))
                )]
            })
        );
        assert_eq!(
            parse_command("STARTPOINTS (Attraction)-->{1,2}()-LOCATED_IN->(Country)".to_string()),
            Command::Startpoints(Pattern {
                start_node: Node(Some("Attraction".to_string())),
                pattern_fragments: vec![
                    (
                        EdgePattern::VariableLengthSimple(Box::new((
                            SimpleEdge(None),
                            Repetions {
                                min_count: 1,
                                max_count: 2
                            }
                        ))),
                        Node(None)
                    ),
                    (
                        EdgePattern::Simple(SimpleEdge(Some("LOCATED_IN".to_string()))),
                        Node(Some("Country".to_string()))
                    )
                ]
            })
        );
        assert_eq!(
            parse_command("PAIRS (Links)[-NACHBAR->()-->(Mitte)]{1,-}(Rechts)".to_string()),
            Command::Pairs(Pattern {
                start_node: Node(Some("Links".to_string())),
                pattern_fragments: vec![
                    (
                        EdgePattern::VariableLengthComplex(Box::new((
                            vec![
                                (
                                    SimpleEdge(Some("NACHBAR".to_string())),
                                    Node(None)
                                ),
                                (
                                    SimpleEdge(None),
                                    Node(Some("Mitte".to_string()))
                                )
                            ],
                            Repetions { min_count: 1, max_count: 0 }
                        ))),
                        Node(Some("Rechts".to_string()))
                    )
                ]
            })
        );
    }
}
