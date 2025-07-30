use crate::graph::{Edge, Node};

/// Parses the results of a get parameters query
pub fn parse_get_params_result((n, m): (usize, usize)) -> String {
    format!("{{\"num_nodes\":{},\"num_edges\":{}}}\n", n, m)
}

/// Parses the results of a get node query
pub fn parse_get_node_results(id: usize, node: &Node, node_labels: &[String]) -> String {
    let labels = &node.labels;
    let mut labels_formatted: String = "[".to_owned();
    for &label in labels {
        labels_formatted.push('\"');
        labels_formatted.push_str(&node_labels[label]);
        labels_formatted.push('\"');
        labels_formatted.push(',');
    }
    if !labels.is_empty() {
        labels_formatted.pop();
    }
    labels_formatted.push(']');

    format!(
        "{{\"id\":{id},\"value\":\"{value}\",\"labels\":{labels}}}\n",
        id = id,
        value = node.value,
        labels = labels_formatted
    )
}

/// Parses the results of a get edge query
pub fn parse_get_edge_results(id: usize, edge: &Edge, edge_label: &str) -> String {
    format!(
        "{{\"id\":{id},\"source\":{source},\"target\":{target},\"label\":\"{label}\"}}\n",
        id = id,
        source = edge.start,
        target = edge.end,
        label = edge_label
    )
}

/// Parses the results of a startpoints query
pub fn parse_startpoints_results(startpoints: Vec<usize>) -> String {
    let startpoints_formatted: String = parse_array(startpoints);
    format!("{{\"startpoints\":{}}}\n", startpoints_formatted)
}

/// Parses the results of an endpoints query
pub fn parse_endpoints_results(endpoints: Vec<usize>) -> String {
    let endpoints_formatted: String = parse_array(endpoints);
    format!("{{\"endpoints\":{}}}\n", endpoints_formatted)
}

/// Parses the results of a pairs query
pub fn parse_pairs_results(pairs: Vec<(usize, usize, usize)>) -> String {
    let pairs_formatted = parse_array_of_strings(
        pairs
            .iter()
            .map(|(start, end, length)| {
                format!(
                    "{{\"start\":{start},\"end\":{end},\"distance\":{distance}}}",
                    start = start,
                    end = end,
                    distance = length
                )
            })
            .collect(),
    );
    format!("{{\"matches\":{}}}\n", pairs_formatted)
}

/// Parses the elements of an array into a String.
///
/// The resulting string looks like "[element0, element1, ...]"
/// The function works for arrays with generic entries, the entries only need to implement ToString
fn parse_array<T: ToString>(array: Vec<T>) -> String {
    let mut array_formated: String = "[".to_owned();
    for element in &array {
        array_formated.push_str(&element.to_string());
        array_formated.push(',');
    }
    if !array.is_empty() {
        array_formated.pop();
    }
    array_formated.push(']');
    array_formated
}

/// Parses the elements of an array of Strings into a String.
///
/// This extra method's purpose is that you can save a to_string call when the elements of the array are already strings
fn parse_array_of_strings(array: Vec<String>) -> String {
    let mut array_formated: String = "[".to_owned();
    for element in &array {
        array_formated.push_str(&element);
        array_formated.push(',');
    }
    if !array.is_empty() {
        array_formated.pop();
    }
    array_formated.push(']');
    array_formated
}

/// The unit tests for this module
#[cfg(test)]
mod unit_tests {

    use super::*;
    use std::{collections::BTreeSet, vec};

    //Tests whether the result of parsing the parameters is correct.
    #[test]
    fn test_parse_get_params_result() {
        assert_eq!(
            parse_get_params_result((1, 2)),
            "{\"num_nodes\":1,\"num_edges\":2}\n",
            "Parsing parameters is not working"
        );
    }

    //Tests whether the result of parsing the node data is correct
    #[test]
    fn test_parse_get_node_results() {
        let mut label_ids = BTreeSet::new();
        label_ids.insert(0);
        label_ids.insert(1);
        let node_labels = vec!["label1".to_string(), "label2".to_string()];
        assert_eq!(
            parse_get_node_results(
                0,
                &Node {
                    value: "test".to_string(),
                    labels: label_ids,
                    outgoing_edges: vec![],
                    incoming_edges: vec![]
                },
                node_labels.as_slice()
            ),
            "{\"id\":0,\"value\":\"test\",\"labels\":[\"label1\",\"label2\"]}\n",
            "Parsing a node is not working"
        );
        assert_eq!(
            parse_get_node_results(
                0,
                &Node {
                    value: "test".to_string(),
                    labels: BTreeSet::new(),
                    outgoing_edges: vec![],
                    incoming_edges: vec![]
                },
                node_labels.as_slice()
            ),
            "{\"id\":0,\"value\":\"test\",\"labels\":[]}\n",
            "Parsing a node with no labels is not working"
        );
    }

    //Tests whether the result of parsing the edge data is correct
    #[test]
    fn test_parse_get_edge_results() {
        assert_eq!(
            parse_get_edge_results(
                0,
                &Edge {
                    label: 0,
                    start: 0,
                    end: 1
                },
                "test"
            ),
            "{\"id\":0,\"source\":0,\"target\":1,\"label\":\"test\"}\n",
            "Parsing an edge is not working"
        );
    }

    //Tests whether parsing the results of a startpoints query is working properly
    #[test]
    fn test_parse_startpoints_results() {
        assert_eq!(
            parse_startpoints_results(vec![0, 1, 2]),
            "{\"startpoints\":[0,1,2]}\n"
        );
        assert_eq!(parse_startpoints_results(vec![]), "{\"startpoints\":[]}\n")
    }

    //Tests whether parsing the results of a endpoints query is working properly
    #[test]
    fn test_parse_endpoints_results() {
        assert_eq!(
            parse_endpoints_results(vec![0, 1, 2]),
            "{\"endpoints\":[0,1,2]}\n"
        );
        assert_eq!(parse_endpoints_results(vec![]), "{\"endpoints\":[]}\n")
    }

    //Tests whether parsing the results of a pairs query is working properly
    #[test]
    fn test_parse_pairs_results() {
        assert_eq!(
            parse_pairs_results(vec![(0, 1, 2), (3, 4, 5)]),
            "{\"matches\":[{\"start\":0,\"end\":1,\"distance\":2},{\"start\":3,\"end\":4,\"distance\":5}]}\n"
        );
        assert_eq!(parse_pairs_results(vec![]), "{\"matches\":[]}\n")
    }
}
