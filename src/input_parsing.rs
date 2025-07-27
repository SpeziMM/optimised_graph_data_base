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
pub fn parse_params(input: &[u8]) -> (usize, usize) {
    // bounds of the first number (number of nodes) in the input string
    let start_nodes = 11;
    let end_nodes = find_next_index_with_char(input, start_nodes, ' ');

    // bounds of the second number (number of edges) in the input string
    let start_edges = end_nodes + 1;
    let end_edges = input.len() - 1;

    let num_nodes = parse_usize(input, start_nodes, end_nodes);
    let num_edges = parse_usize(input, start_edges, end_edges);

    (num_nodes, num_edges)
}

/// parsing the "ADD NODE" command, returns a tuple of (node id, value, labels)
pub fn parse_add_node(input: &[u8]) -> (usize, String, Vec<String>) {
    // bounds of the id in the input string
    let start_id = 9;
    let end_id = find_next_index_with_char(input, start_id, ' ');

    // bounds of the value in the input string
    let start_value = end_id + 2;
    let end_value = find_next_index_with_char(input, start_value, '"');

    let id = parse_usize(input, start_id, end_id);
    let value = slice_to_string(&input[start_value..end_value]);
    let mut labels = Vec::new();

    let mut start_label = end_value + 2;

    if start_label >= input.len() - 1 {
        return (id, value, labels);
    }

    loop {
        let end_label = std::cmp::min(
            find_next_index_with_char(input, start_label, ' '),
            find_next_index_with_char(input, start_label, '\n'),
        );

        if start_label == end_label {
            break;
        }

        labels.push(slice_to_string(&input[start_label..end_label]));
        start_label = end_label + 1;
    }

    (id, value, labels)
}

/// parsing the "ADD EDGE" command, returns a tuple of (edge id, source node id, target node id, label)
pub fn parse_add_edge(input: &[u8]) -> (usize, usize, usize, String) {
    // bounds of the edge id in the input string
    let start_edge_id = 9;
    let end_edge_id = find_next_index_with_char(input, start_edge_id, ' ');

    // bounds of the source node id in the input string
    let start_source_id = end_edge_id + 1;
    let end_source_id = find_next_index_with_char(input, start_source_id, ' ');

    // bounds of the target node id in the input string
    let start_target_id = end_source_id + 1;
    let end_target_id = find_next_index_with_char(input, start_target_id, ' ');

    // bounds of the label in the input string
    let start_label = end_target_id + 1;
    let end_label = input.len() - 1;

    let edge_id = parse_usize(input, start_edge_id, end_edge_id);
    let source_id = parse_usize(input, start_source_id, end_source_id);
    let target_id = parse_usize(input, start_target_id, end_target_id);
    let label = slice_to_string(&input[start_label..end_label]);

    (edge_id, source_id, target_id, label)
}

/// returns the index of the next occurrence of the character
///
/// returns input.len() if there is no occurrence after start_idx
fn find_next_index_with_char(input: &[u8], start_idx: usize, character: char) -> usize {
    let mut result = start_idx;
    for &c in input[start_idx..].iter() {
        if c == character as u8 {
            return result;
        }
        result += 1;
    }
    input.len()
}

/// parse any non-setup command
pub fn parse_command(input: &[u8]) -> Command {
    if input[1] == 'X' as u8 {
        return Command::Exit;
    }

    // "GET" commands
    if input[0] == 'G' as u8 {
        if input[4] == 'P' as u8 {
            return Command::GetParams;
        }

        // bounds of the id in the string
        let start_id = 9;
        let end_id = input.len() - 1;

        let id = parse_usize(input, start_id, end_id);

        if input[4] == 'N' as u8 {
            return Command::GetNode(id);
        }
        return Command::GetEdge(id);
    }

    if input[0] == 'S' as u8 {
        Command::Startpoints(parse_pattern(input, 12))
    } else if input[0] == 'E' as u8 {
        Command::Endpoints(parse_pattern(input, 10))
    } else {
        Command::Pairs(parse_pattern(input, 6))
    }
}

fn parse_pattern(input: &[u8], start_idx: usize) -> Pattern {
    let mut running_idx = start_idx;

    let mut pattern = Pattern {
        start_node: parse_node(input, &mut running_idx),
        pattern_fragments: Vec::new(),
    };

    skip_whitespaces(input, &mut running_idx);

    while running_idx < input.len() - 1 {
        let edge_pattern = parse_edge_pattern(input, &mut running_idx);
        skip_whitespaces(input, &mut running_idx);
        let node = parse_node(input, &mut running_idx);
        skip_whitespaces(input, &mut running_idx);

        pattern.pattern_fragments.push((edge_pattern, node));
    }

    pattern
}

fn parse_node(input: &[u8], running_idx: &mut usize) -> Node {
    *running_idx += 1;
    skip_whitespaces(input, running_idx);

    // node without a label
    if input[*running_idx] == ')' as u8 {
        *running_idx += 1;
        return Node(None);
    }

    let end_label = find_next_index_with_char(input, *running_idx, ')');
    let result = Node(Some(slice_to_string(&input[*running_idx..end_label])));
    *running_idx = end_label + 1;
    result
}

fn parse_edge_pattern(input: &[u8], running_idx: &mut usize) -> EdgePattern {
    // simple edge or variable length simple
    if input[*running_idx] == '-' as u8 {
        let simple_edge = parse_simple_edge(input, running_idx);
        skip_whitespaces(input, running_idx);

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
        skip_whitespaces(input, running_idx);
        while input[*running_idx] == '-' as u8 {
            let simple_edge = parse_simple_edge(input, running_idx);
            skip_whitespaces(input, running_idx);
            pattern_fragments.push((
                simple_edge,
                parse_node(input, running_idx),
            ));
            skip_whitespaces(input, running_idx);
        }
        *running_idx += 1;
        skip_whitespaces(input, running_idx);
        EdgePattern::VariableLengthComplex(Box::new((
            pattern_fragments,
            parse_repetitions(input, running_idx),
        )))
    }
}

fn parse_simple_edge(input: &[u8], running_idx: &mut usize) -> SimpleEdge {
    *running_idx += 1;
    skip_whitespaces(input, running_idx);

    // no label
    if input[*running_idx] == '-' as u8 {
        *running_idx += 2;
        return SimpleEdge(None);
    }

    let end_label = find_next_index_with_char(input, *running_idx, '-');
    let result = SimpleEdge(Some(slice_to_string(&input[*running_idx..end_label])));
    *running_idx = end_label + 2;
    result
}

fn parse_repetitions(input: &[u8], running_idx: &mut usize) -> Repetions {
    let comma_pos = find_next_index_with_char(input, *running_idx, ',');

    let min_reps = parse_u32(input, *running_idx + 1, comma_pos);

    if input[comma_pos + 1] == '-' as u8 {
        *running_idx = comma_pos + 3;
        Repetions {
            min_count: min_reps,
            max_count: 0,
        }
    } else {
        let end_bracket_pos = find_next_index_with_char(input, comma_pos, '}');

        let max_reps = parse_u32(input, comma_pos + 1, end_bracket_pos);

        *running_idx = end_bracket_pos + 1;
        Repetions {
            min_count: min_reps,
            max_count: max_reps,
        }
    }
}

/// parses a section of a u8 slice to a u32 number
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

/// parses a section of a u8 slice to a usize number
///
/// the section is [from, to)
///
/// the u8s are interpreted as utf8 chars
///
/// does not check whether the chars represent numbers
fn parse_usize(input: &[u8], from: usize, to: usize) -> usize {
    let mut result = 0;
    let mut idx = from;

    while idx < to {
        result = result * 10 + input[idx] as usize - 48;
        idx += 1;
    }
    result
}

/// create an owned String from a u8 slice
fn slice_to_string(slice: &[u8]) -> String {
    unsafe {
        // SAFETY: we are only working with utf8 chars
        str::from_utf8_unchecked(slice)
    }
    .to_owned()
}

fn skip_whitespaces(input: &[u8], running_idx: &mut usize) {
    while input[*running_idx] == ' ' as u8 {
        *running_idx += 1;
    }
}

#[cfg(test)]
mod unit_tests {
    use super::*;

    #[test]
    fn test_parse_params() {
        assert_eq!(parse_params("PARAMETERS 2 5\n".as_bytes()), (2, 5));
        assert_eq!(
            parse_params("PARAMETERS 15 38294\n".as_bytes()),
            (15, 38294)
        );
    }

    #[test]
    fn test_parse_add_node() {
        assert_eq!(
            parse_add_node("ADD NODE 0 \"value\"\n".as_bytes()),
            (0, "value".to_string(), Vec::new())
        );
        assert_eq!(
            parse_add_node("ADD NODE 0 \"value\" \n".as_bytes()),
            (0, "value".to_string(), Vec::new())
        );
        assert_eq!(
            parse_add_node("ADD NODE 0 \"value\" label\n".as_bytes()),
            (0, "value".to_string(), vec!["label".to_string()])
        );
        assert_eq!(
            parse_add_node("ADD NODE 2737935 \"b\" a b c label5 82\n".as_bytes()),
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
            parse_add_edge("ADD EDGE 0 1 2 abcd\n".as_bytes()),
            (0, 1, 2, "abcd".to_string())
        );
        assert_eq!(
            parse_add_edge("ADD EDGE 34785 2349085 9283745 hwuefihu83945uzhtwserodf8\n".as_bytes()),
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
        assert_eq!(parse_command("EXIT\n".as_bytes()), Command::Exit);
        assert_eq!(
            parse_command("GET PARAMETERS\n".as_bytes()),
            Command::GetParams
        );
        assert_eq!(
            parse_command("GET NODE 0\n".as_bytes()),
            Command::GetNode(0)
        );
        assert_eq!(
            parse_command("GET NODE 7894392\n".as_bytes()),
            Command::GetNode(7894392)
        );
        assert_eq!(
            parse_command("GET EDGE 1\n".as_bytes()),
            Command::GetEdge(1)
        );
        assert_eq!(
            parse_command("GET EDGE 89123743\n".as_bytes()),
            Command::GetEdge(89123743)
        );
    }

    #[test]
    fn test_parse_command_with_pattern() {
        assert_eq!(
            parse_command("PAIRS ()-->()\n".as_bytes()),
            Command::Pairs(Pattern {
                start_node: Node(None),
                pattern_fragments: vec![(EdgePattern::Simple(SimpleEdge(None)), Node(None))]
            })
        );
        assert_eq!(
            parse_command("ENDPOINTS (Start)-EDGE->(Finish)\n".as_bytes()),
            Command::Endpoints(Pattern {
                start_node: Node(Some("Start".to_string())),
                pattern_fragments: vec![(
                    EdgePattern::Simple(SimpleEdge(Some("EDGE".to_string()))),
                    Node(Some("Finish".to_string()))
                )]
            })
        );
        assert_eq!(
            parse_command("STARTPOINTS (Attraction)-->{1,2}()-LOCATED_IN->(Country)\n".as_bytes()),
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
            parse_command("PAIRS (Links)[-NACHBAR->()-->(Mitte)]{1,-}(Rechts)\n".as_bytes()),
            Command::Pairs(Pattern {
                start_node: Node(Some("Links".to_string())),
                pattern_fragments: vec![(
                    EdgePattern::VariableLengthComplex(Box::new((
                        vec![
                            (SimpleEdge(Some("NACHBAR".to_string())), Node(None)),
                            (SimpleEdge(None), Node(Some("Mitte".to_string())))
                        ],
                        Repetions {
                            min_count: 1,
                            max_count: 0
                        }
                    ))),
                    Node(Some("Rechts".to_string()))
                )]
            })
        );
        assert_eq!(
            parse_command(
                "ENDPOINTS (a) [ -W-> (b) -X-> (c) ] {23874,23875} (d) -Y-> (e) [ -Z-> (f) ] {823745,-} (g) \n"
                    .as_bytes()
            ),
            Command::Endpoints(Pattern {
                start_node: Node(Some("a".to_string())),
                pattern_fragments: vec![
                    (
                        EdgePattern::VariableLengthComplex(Box::new((
                            vec![
                                (
                                    SimpleEdge(Some("W".to_string())),
                                    Node(Some("b".to_string()))
                                ),
                                (
                                    SimpleEdge(Some("X".to_string())),
                                    Node(Some("c".to_string()))
                                )
                            ],
                            Repetions {
                                min_count: 23874,
                                max_count: 23875
                            }
                        ))),
                        Node(Some("d".to_string()))
                    ),
                    (
                        EdgePattern::Simple(SimpleEdge(Some("Y".to_string()))),
                        Node(Some("e".to_string()))
                    ),
                    (
                        EdgePattern::VariableLengthComplex(Box::new((
                            vec![(
                                SimpleEdge(Some("Z".to_string())),
                                Node(Some("f".to_string()))
                            )],
                            Repetions {
                                min_count: 823745,
                                max_count: 0
                            }
                        ))),
                        Node(Some("g".to_string()))
                    )
                ]
            })
        );
    }
}
