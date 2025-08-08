use rustc_hash::FxHashMap;

/// enum representing input commands (doesn't include the setup commands)
#[derive(Debug, PartialEq, Eq)]
pub enum Command {
    GetParams,
    /// (node id)
    GetNode(usize),
    /// (edge id)
    GetEdge(usize),
    /// (pattern, contained node labels, contained edge labels)
    Startpoints(Option<Pattern>, Vec<usize>, Vec<usize>),
    /// (pattern, contained node labels, contained edge labels)
    Endpoints(Option<Pattern>, Vec<usize>, Vec<usize>),
    /// (pattern, contained node labels, contained edge labels)
    Pairs(Option<Pattern>, Vec<usize>, Vec<usize>),
    Exit,
}

/// represents an input pattern
#[derive(Debug, PartialEq, Eq)]
pub struct Pattern {
    pub start_node: Node,
    pub pattern_fragments: Vec<(EdgePattern, Node)>,
}

/// represents a node with an optional label
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct Node(pub Option<usize>);

/// represents an edge with an optional label
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
pub struct SimpleEdge(pub Option<usize>);

/// represents an edge pattern between nodes
#[derive(Debug, PartialEq, Eq, Clone)]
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
#[derive(Debug, PartialEq, Eq, Clone, Copy)]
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

/// the different possible results from parse_edge_pattern()
enum ParseEdgePatternResult {
    /// normal successful parse
    Success(EdgePattern),
    /// this is returnded if the last node inside a complex variable length pattern had an invalid label and the repititions allowed a count of 1
    ///
    /// this is inserted as a sequence of edge patterns and nodes, since it cannot be repeated more than once
    InvalidMiddle(Vec<(SimpleEdge, Node)>, SimpleEdge),
    /// unknown label anywhere else
    Fail,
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

/// parsing the "ADD NODE" command, returns a tuple of (node id, value, label ids)
pub fn parse_add_node(
    input: &[u8],
    node_labels: &mut Vec<String>,
    node_label_map: &mut FxHashMap<String, usize>,
) -> (usize, String, Vec<usize>) {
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

        labels.push(get_or_create_label_id(
            &input[start_label..end_label],
            node_labels,
            node_label_map,
        ));

        start_label = end_label + 1;
    }

    (id, value, labels)
}

/// parsing the "ADD EDGE" command, returns a tuple of (edge id, source node id, target node id, label id)
pub fn parse_add_edge(
    input: &[u8],
    edge_labels: &mut Vec<String>,
    edge_label_map: &mut FxHashMap<String, usize>,
) -> (usize, usize, usize, usize) {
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
    let label = get_or_create_label_id(&input[start_label..end_label], edge_labels, edge_label_map);

    (edge_id, source_id, target_id, label)
}

/// if the label is already known, then its id is returned
///
/// otherwise, a new label id is created, the datastructures are updated accordingly and the id is returned
fn get_or_create_label_id(
    new_label: &[u8],
    labels: &mut Vec<String>,
    label_map: &mut FxHashMap<String, usize>,
) -> usize {
    // check if the label already exists
    match get_label_id(new_label, label_map) {
        // label already exists
        Some(label_id) => label_id,
        None => {
            let label_id = labels.len();
            let label_string = slice_to_string(new_label);

            labels.push(label_string.clone());
            label_map.insert(label_string, label_id);
            label_id
        }
    }
}

/// returns the id of a given label, only if the label already exists
fn get_label_id(label: &[u8], label_map: &FxHashMap<String, usize>) -> Option<usize> {
    label_map
        .get(unsafe {
            // SAFETY: we are only working with utf8 chars
            str::from_utf8_unchecked(label)
        })
        .copied()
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

/// struct used for parsing a single command
#[derive(Debug)]
pub struct ParseCommandInstance<'a> {
    input: &'a [u8],
    running_idx: usize,
    node_label_map: &'a FxHashMap<String, usize>,
    edge_label_map: &'a FxHashMap<String, usize>,
    contained_node_labels: Vec<usize>,
    contained_edge_labels: Vec<usize>,
}

impl<'a> ParseCommandInstance<'a> {
    pub fn new(
        input: &'a [u8],
        node_label_map: &'a FxHashMap<String, usize>,
        edge_label_map: &'a FxHashMap<String, usize>,
    ) -> Self {
        ParseCommandInstance {
            input,
            running_idx: 0,
            node_label_map,
            edge_label_map,
            contained_node_labels: Vec::new(),
            contained_edge_labels: Vec::new(),
        }
    }

    /// parse any non-setup command
    pub fn parse_command(mut self) -> Command {
        if self.input[1] == b'X' {
            return Command::Exit;
        }

        // "GET" commands
        if self.input[0] == b'G' {
            if self.input[4] == b'P' {
                return Command::GetParams;
            }

            // bounds of the id in the string
            let start_id = 9;
            let end_id = self.input.len() - 1;

            let id = parse_usize(self.input, start_id, end_id);

            if self.input[4] == b'N' {
                return Command::GetNode(id);
            }
            return Command::GetEdge(id);
        }

        if self.input[0] == b'S' {
            self.running_idx = 12;
            Command::Startpoints(
                self.parse_pattern(),
                self.contained_node_labels,
                self.contained_edge_labels,
            )
        } else if self.input[0] == b'E' {
            self.running_idx = 10;
            Command::Endpoints(
                self.parse_pattern(),
                self.contained_node_labels,
                self.contained_edge_labels,
            )
        } else {
            self.running_idx = 6;
            Command::Pairs(
                self.parse_pattern(),
                self.contained_node_labels,
                self.contained_edge_labels,
            )
        }
    }

    fn parse_pattern(&mut self) -> Option<Pattern> {
        self.skip_whitespaces();
        let start_node = self.parse_node()?;

        let mut pattern = Pattern {
            start_node,
            pattern_fragments: Vec::new(),
        };

        self.skip_whitespaces();

        while self.running_idx < self.input.len() - 1 {
            let edge_pattern = match self.parse_edge_pattern() {
                ParseEdgePatternResult::Fail => return None,
                ParseEdgePatternResult::Success(edge_pat) => edge_pat,
                ParseEdgePatternResult::InvalidMiddle(fragments, simple_edge) => {
                    pattern.pattern_fragments.extend(
                        fragments
                            .into_iter()
                            .map(|(edge, node)| (EdgePattern::Simple(edge), node)),
                    );
                    EdgePattern::Simple(simple_edge)
                }
            };
            self.skip_whitespaces();
            let node = self.parse_node()?;
            self.skip_whitespaces();

            pattern.pattern_fragments.push((edge_pattern, node));
        }

        Some(pattern)
    }

    fn parse_node(&mut self) -> Option<Node> {
        self.running_idx += 1;
        self.skip_whitespaces();

        // node without a label
        if self.input[self.running_idx] == b')' {
            self.running_idx += 1;
            return Some(Node(None));
        }

        let end_label = find_next_index_with_char(self.input, self.running_idx, ')');
        let label_id = get_label_id(
            &self.input[self.running_idx..end_label],
            self.node_label_map,
        )?;
        self.running_idx = end_label + 1;

        self.contained_node_labels.push(label_id);
        Some(Node(Some(label_id)))
    }

    /// parses an edge pattern
    ///
    /// a complex variable length pattern ending in a node with an invalid pattern will be converted to a sequence of simple edges and nodes
    fn parse_edge_pattern(&mut self) -> ParseEdgePatternResult {
        // simple edge or variable length simple
        if self.input[self.running_idx] == b'-' {
            let Some(simple_edge) = self.parse_simple_edge() else {
                return ParseEdgePatternResult::Fail;
            };
            self.skip_whitespaces();

            // variable length
            if self.input[self.running_idx] == b'{' {
                ParseEdgePatternResult::Success(EdgePattern::VariableLengthSimple(Box::new((
                    simple_edge,
                    self.parse_repetitions(),
                ))))
            } else {
                ParseEdgePatternResult::Success(EdgePattern::Simple(simple_edge))
            }
        } else {
            let mut pattern_fragments = Vec::new();
            let mut aborted_simple_edge = None;

            self.running_idx += 1;
            self.skip_whitespaces();
            while self.input[self.running_idx] == b'-' {
                let Some(simple_edge) = self.parse_simple_edge() else {
                    return ParseEdgePatternResult::Fail;
                };
                self.skip_whitespaces();
                let Some(node) = self.parse_node() else {
                    aborted_simple_edge = Some(simple_edge);
                    break;
                };
                pattern_fragments.push((simple_edge, node));
                self.skip_whitespaces();
            }
            self.skip_whitespaces();
            // check if while loop was aborted before the last iteration
            if self.input[self.running_idx] == b'-' {
                return ParseEdgePatternResult::Fail;
            }

            self.running_idx = find_next_index_with_char(self.input, self.running_idx, ']') + 1;
            self.skip_whitespaces();
            let repetitions = self.parse_repetitions();

            match aborted_simple_edge {
                None => {
                    if repetitions.min_count == 1 {
                        self.contained_node_labels.pop();
                    }
                    ParseEdgePatternResult::Success(EdgePattern::VariableLengthComplex(Box::new((
                        pattern_fragments,
                        repetitions,
                    ))))
                }
                Some(simple_edge) => {
                    if repetitions.min_count > 1 {
                        ParseEdgePatternResult::Fail
                    } else {
                        ParseEdgePatternResult::InvalidMiddle(pattern_fragments, simple_edge)
                    }
                }
            }
        }
    }

    fn parse_simple_edge(&mut self) -> Option<SimpleEdge> {
        self.running_idx += 1;
        self.skip_whitespaces();

        // no label
        if self.input[self.running_idx] == b'-' {
            self.running_idx += 2;
            return Some(SimpleEdge(None));
        }

        let end_label = find_next_index_with_char(self.input, self.running_idx, '-');
        let label_id = get_label_id(
            &self.input[self.running_idx..end_label],
            self.edge_label_map,
        )?;
        self.running_idx = end_label + 2;

        self.contained_edge_labels.push(label_id);
        Some(SimpleEdge(Some(label_id)))
    }

    fn parse_repetitions(&mut self) -> Repetions {
        let comma_pos = find_next_index_with_char(self.input, self.running_idx, ',');

        let min_reps = parse_u32(self.input, self.running_idx + 1, comma_pos);

        if self.input[comma_pos + 1] == b'-' {
            self.running_idx = comma_pos + 3;
            Repetions {
                min_count: min_reps,
                max_count: 0,
            }
        } else {
            let end_bracket_pos = find_next_index_with_char(self.input, comma_pos, '}');

            let max_reps = parse_u32(self.input, comma_pos + 1, end_bracket_pos);

            self.running_idx = end_bracket_pos + 1;
            Repetions {
                min_count: min_reps,
                max_count: max_reps,
            }
        }
    }

    fn skip_whitespaces(&mut self) {
        while self.input[self.running_idx] == b' ' {
            self.running_idx += 1;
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
            parse_add_node(
                "ADD NODE 0 \"value\"\n".as_bytes(),
                &mut Vec::new(),
                &mut FxHashMap::default()
            ),
            (0, "value".to_string(), Vec::new())
        );
        assert_eq!(
            parse_add_node(
                "ADD NODE 0 \"value\" \n".as_bytes(),
                &mut Vec::new(),
                &mut FxHashMap::default()
            ),
            (0, "value".to_string(), Vec::new())
        );

        let mut node_labels = Vec::new();
        let mut node_label_map = FxHashMap::default();

        assert_eq!(
            parse_add_node(
                "ADD NODE 0 \"value\" label\n".as_bytes(),
                &mut node_labels,
                &mut node_label_map
            ),
            (0, "value".to_string(), vec![0])
        );
        assert_eq!(node_labels, vec!["label".to_string()]);
        assert_eq!(node_label_map["label"], 0);

        assert_eq!(
            parse_add_node(
                "ADD NODE 2737935 \"b\" a b c label5 82 label\n".as_bytes(),
                &mut node_labels,
                &mut node_label_map
            ),
            (2737935, "b".to_string(), vec![1, 2, 3, 4, 5, 0])
        );
        assert_eq!(
            node_labels,
            vec![
                "label".to_string(),
                "a".to_string(),
                "b".to_string(),
                "c".to_string(),
                "label5".to_string(),
                "82".to_string()
            ]
        );
        assert_eq!(node_label_map["label"], 0);
        assert_eq!(node_label_map["a"], 1);
        assert_eq!(node_label_map["b"], 2);
        assert_eq!(node_label_map["c"], 3);
        assert_eq!(node_label_map["label5"], 4);
        assert_eq!(node_label_map["82"], 5);
    }

    #[test]
    fn test_parse_add_edge() {
        let mut edge_labels = Vec::new();
        let mut edge_label_map = FxHashMap::default();

        assert_eq!(
            parse_add_edge(
                "ADD EDGE 0 1 2 abcd\n".as_bytes(),
                &mut edge_labels,
                &mut edge_label_map
            ),
            (0, 1, 2, 0)
        );
        assert_eq!(edge_labels, vec!["abcd".to_string()]);
        assert_eq!(edge_label_map["abcd"], 0);

        assert_eq!(
            parse_add_edge(
                "ADD EDGE 34785 2349085 9283745 hwuefihu83945uzhtwserodf8\n".as_bytes(),
                &mut edge_labels,
                &mut edge_label_map
            ),
            (34785, 2349085, 9283745, 1)
        );
        assert_eq!(
            edge_labels,
            vec!["abcd".to_string(), "hwuefihu83945uzhtwserodf8".to_string()]
        );
        assert_eq!(edge_label_map["abcd"], 0);
        assert_eq!(edge_label_map["hwuefihu83945uzhtwserodf8"], 1);
    }

    #[test]
    fn test_parse_command_simple() {
        let node_label_map = FxHashMap::default();
        let edge_label_map = FxHashMap::default();

        let mut parse_instance =
            ParseCommandInstance::new("EXIT\n".as_bytes(), &node_label_map, &edge_label_map);
        assert_eq!(parse_instance.parse_command(), Command::Exit);

        parse_instance = ParseCommandInstance::new(
            "GET PARAMETERS\n".as_bytes(),
            &node_label_map,
            &edge_label_map,
        );
        assert_eq!(parse_instance.parse_command(), Command::GetParams);

        parse_instance =
            ParseCommandInstance::new("GET NODE 0\n".as_bytes(), &node_label_map, &edge_label_map);
        assert_eq!(parse_instance.parse_command(), Command::GetNode(0));

        parse_instance = ParseCommandInstance::new(
            "GET NODE 7894392\n".as_bytes(),
            &node_label_map,
            &edge_label_map,
        );
        assert_eq!(parse_instance.parse_command(), Command::GetNode(7894392));

        parse_instance =
            ParseCommandInstance::new("GET EDGE 1\n".as_bytes(), &node_label_map, &edge_label_map);
        assert_eq!(parse_instance.parse_command(), Command::GetEdge(1));

        parse_instance = ParseCommandInstance::new(
            "GET EDGE 89123743\n".as_bytes(),
            &node_label_map,
            &edge_label_map,
        );
        assert_eq!(parse_instance.parse_command(), Command::GetEdge(89123743));
    }

    #[test]
    fn test_parse_command_with_pattern() {
        let mut node_label_map = FxHashMap::default();
        node_label_map.insert("Start".to_string(), 0);
        node_label_map.insert("Finish".to_string(), 1);
        node_label_map.insert("Attraction".to_string(), 2);
        node_label_map.insert("Country".to_string(), 3);
        node_label_map.insert("Links".to_string(), 4);
        node_label_map.insert("Mitte".to_string(), 5);
        node_label_map.insert("Rechts".to_string(), 6);
        node_label_map.insert("a".to_string(), 7);
        node_label_map.insert("b".to_string(), 8);
        node_label_map.insert("c".to_string(), 9);
        node_label_map.insert("d".to_string(), 10);
        node_label_map.insert("e".to_string(), 11);
        node_label_map.insert("f".to_string(), 12);
        node_label_map.insert("g".to_string(), 13);

        let mut edge_label_map = FxHashMap::default();
        edge_label_map.insert("EDGE".to_string(), 0);
        edge_label_map.insert("LOCATED_IN".to_string(), 1);
        edge_label_map.insert("NACHBAR".to_string(), 2);
        edge_label_map.insert("W".to_string(), 3);
        edge_label_map.insert("X".to_string(), 4);
        edge_label_map.insert("Y".to_string(), 5);
        edge_label_map.insert("Z".to_string(), 6);

        let mut parse_instance = ParseCommandInstance::new(
            "PAIRS ()-->()\n".as_bytes(),
            &node_label_map,
            &edge_label_map,
        );
        assert_eq!(
            parse_instance.parse_command(),
            Command::Pairs(
                Some(Pattern {
                    start_node: Node(None),
                    pattern_fragments: vec![(EdgePattern::Simple(SimpleEdge(None)), Node(None))]
                }),
                Vec::new(),
                Vec::new()
            )
        );

        parse_instance = ParseCommandInstance::new(
            "ENDPOINTS (Start)-EDGE->(Finish)\n".as_bytes(),
            &node_label_map,
            &edge_label_map,
        );
        assert_eq!(
            parse_instance.parse_command(),
            Command::Endpoints(
                Some(Pattern {
                    start_node: Node(Some(0)),
                    pattern_fragments: vec![(
                        EdgePattern::Simple(SimpleEdge(Some(0))),
                        Node(Some(1))
                    )]
                }),
                vec![0, 1],
                vec![0]
            )
        );

        parse_instance = ParseCommandInstance::new(
            "STARTPOINTS (Attraction)-->{1,2}()-LOCATED_IN->(Country)\n".as_bytes(),
            &node_label_map,
            &edge_label_map,
        );
        assert_eq!(
            parse_instance.parse_command(),
            Command::Startpoints(
                Some(Pattern {
                    start_node: Node(Some(2)),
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
                        (EdgePattern::Simple(SimpleEdge(Some(1))), Node(Some(3)))
                    ]
                }),
                vec![2, 3],
                vec![1]
            )
        );

        parse_instance = ParseCommandInstance::new(
            "PAIRS (Links)[-NACHBAR->()-->(Mitte)]{1,-}(Rechts)\n".as_bytes(),
            &node_label_map,
            &edge_label_map,
        );
        assert_eq!(
            parse_instance.parse_command(),
            Command::Pairs(
                Some(Pattern {
                    start_node: Node(Some(4)),
                    pattern_fragments: vec![(
                        EdgePattern::VariableLengthComplex(Box::new((
                            vec![
                                (SimpleEdge(Some(2)), Node(None)),
                                (SimpleEdge(None), Node(Some(5)))
                            ],
                            Repetions {
                                min_count: 1,
                                max_count: 0
                            }
                        ))),
                        Node(Some(6))
                    )]
                }),
                vec![4, 6],
                vec![2]
            )
        );

        parse_instance = ParseCommandInstance::new(
            "ENDPOINTS (a) [ -W-> (b) -X-> (c) ] {23874,23875} (d) -Y-> (e) [ -Z-> (f) ] {823745,-} (g) \n".as_bytes(),
            &node_label_map,
            &edge_label_map,
        );
        assert_eq!(
            parse_instance.parse_command(),
            Command::Endpoints(
                Some(Pattern {
                    start_node: Node(Some(7)),
                    pattern_fragments: vec![
                        (
                            EdgePattern::VariableLengthComplex(Box::new((
                                vec![
                                    (SimpleEdge(Some(3)), Node(Some(8))),
                                    (SimpleEdge(Some(4)), Node(Some(9)))
                                ],
                                Repetions {
                                    min_count: 23874,
                                    max_count: 23875
                                }
                            ))),
                            Node(Some(10))
                        ),
                        (EdgePattern::Simple(SimpleEdge(Some(5))), Node(Some(11))),
                        (
                            EdgePattern::VariableLengthComplex(Box::new((
                                vec![(SimpleEdge(Some(6)), Node(Some(12)))],
                                Repetions {
                                    min_count: 823745,
                                    max_count: 0
                                }
                            ))),
                            Node(Some(13))
                        )
                    ]
                }),
                vec![7, 8, 9, 10, 11, 12, 13],
                vec![3, 4, 5, 6]
            )
        );

        parse_instance = ParseCommandInstance::new(
            "PAIRS (a)[-W->(b)-X->(UNKNOWN)]{23874,23875}(d)-Y->(e)[-Z->(f)]{823745,-}(g)\n"
                .as_bytes(),
            &node_label_map,
            &edge_label_map,
        );
        assert!(matches!(
            parse_instance.parse_command(),
            Command::Pairs(None, _, _)
        ));

        parse_instance = ParseCommandInstance::new(
            "ENDPOINTS (a)[-X->(b)-Y->(UNKNOWN)]{1,26}(c)\n".as_bytes(),
            &node_label_map,
            &edge_label_map,
        );
        assert_eq!(
            parse_instance.parse_command(),
            Command::Endpoints(
                Some(Pattern {
                    start_node: Node(Some(7)),
                    pattern_fragments: (vec![
                        (EdgePattern::Simple(SimpleEdge(Some(4))), Node(Some(8))),
                        (EdgePattern::Simple(SimpleEdge(Some(5))), Node(Some(9)))
                    ])
                }),
                vec![7, 8, 9],
                vec![4, 5]
            )
        )
    }
}
