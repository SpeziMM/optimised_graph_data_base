use crate::graph::{Edge, Node};

pub fn parse_get_params_result((n, m): (usize, usize)) -> String {
    format!("{{\"num_nodes\":{},\"num_edges\":{}}}\n", n, m)
}

pub fn parse_get_node_results(id: usize, node: &Node) -> String {
    let labels = &node.labels;
    let mut labels_formatted: String = "[".to_owned();
    for label in labels {
        labels_formatted.push('\"');
        labels_formatted.push_str(label);
        labels_formatted.push('\"');
        labels_formatted.push(',');
    }
    labels_formatted.pop();
    labels_formatted.push(']');
    format!(
        "{{\"id\":{id},\"value\":\"{value}\",\"labels\":{labels}}}\n",
        id = id,
        value = node.value,
        labels = labels_formatted
    )
}

pub fn parse_get_edge_results(id: usize, edge: &Edge) -> String {
    format!(
        "{{\"id\":{id},\"source\":{source},\"target\":{target},\"label\":\"{label}\"}}\n",
        id = id,
        source = edge.start,
        target = edge.end,
        label = edge.label
    )
}

pub fn parse_startpoints_results(startpoints: Vec<usize>) -> String {
    let startpoints_formatted: String = parse_array(startpoints);
    format!("{{\"startpoints\":{}}}\n", startpoints_formatted)
}

pub fn parse_endpoints_results(endpoints: Vec<usize>) -> String {
    let endpoints_formatted: String = parse_array(endpoints);
    format!("{{\"endpoints\":{}}}\n", endpoints_formatted)
}

pub fn parse_pairs_results(pairs: Vec<(usize, usize, u32)>) -> String {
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

fn parse_array<T: ToString>(array: Vec<T>) -> String {
    let mut array_formated: String = "[".to_owned();
    for element in array {
        array_formated.push_str(&element.to_string());
        array_formated.push(',');
    }
    array_formated.pop();
    array_formated.push(']');
    array_formated
}

fn parse_array_of_strings(array: Vec<String>) -> String {
    let mut array_formated: String = "[".to_owned();
    for element in array {
        array_formated.push_str(&element);
        array_formated.push(',');
    }
    array_formated.pop();
    array_formated.push(']');
    array_formated
}
