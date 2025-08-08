use std::collections::VecDeque;

use rustc_hash::{FxHashMap, FxHashSet};

use crate::graph::Graph;
use crate::helpers::search_helpers::SearchConfig;
use crate::parsing::input_parsing::{Command, EdgePattern, Node, Pattern, SimpleEdge};
use crate::parsing::output_parsing;
use crate::search::search_engine::SearchEngine;

pub struct QueryEngine {
    graph: Graph,
}

impl QueryEngine {
    pub fn new(graph: Graph) -> Self {
        QueryEngine { graph }
    }

    /// Execute query commands
    pub fn execute_command(
        &self,
        command: Command,
        node_labels: &[String],
        edge_labels: &[String],
    ) -> String {
        match command {
            Command::GetParams => {
                output_parsing::parse_get_params_result(self.graph.get_parameters())
            }
            Command::GetNode(id) => {
                let node = self.graph.get_node_by_id(id);
                output_parsing::parse_get_node_results(id, node, node_labels)
            }
            Command::GetEdge(id) => {
                let edge = self.graph.get_edge_by_id(id);
                output_parsing::parse_get_edge_results(id, edge, &edge_labels[edge.label])
            }
            Command::Startpoints(pattern_opt, contained_node_labels, contained_edge_labels) => {
                match pattern_opt {
                    None => output_parsing::parse_startpoints_results(Vec::new()),
                    Some(pattern) => {
                        let result = self.find_startpoints(
                            pattern,
                            contained_node_labels,
                            contained_edge_labels,
                        );
                        output_parsing::parse_startpoints_results(result)
                    }
                }
            }
            Command::Endpoints(pattern_opt, contained_node_labels, contained_edge_labels) => {
                match pattern_opt {
                    None => output_parsing::parse_endpoints_results(Vec::new()),
                    Some(pattern) => {
                        let result = self.find_endpoints(
                            pattern,
                            contained_node_labels,
                            contained_edge_labels,
                        );
                        output_parsing::parse_endpoints_results(result)
                    }
                }
            }
            Command::Pairs(pattern_opt, contained_node_labels, contained_edge_labels) => {
                match pattern_opt {
                    None => output_parsing::parse_pairs_results(Vec::new()),
                    Some(pattern) => {
                        let result =
                            self.find_pairs(pattern, contained_node_labels, contained_edge_labels);
                        output_parsing::parse_pairs_results(result)
                    }
                }
            }
            Command::Exit => String::new(),
        }
    }

    /// Find all startpoints that match the given pattern
    pub fn find_startpoints(
        &self,
        pattern: Pattern,
        contained_node_labels: Vec<usize>,
        contained_edge_labels: Vec<usize>,
    ) -> Vec<usize> {
        let mut dont_use = Vec::new();
        let start_nodes = self.get_candidate_nodes_general(
            &pattern,
            false,
            &mut dont_use,
            contained_node_labels,
            contained_edge_labels,
        );

        let mut result = Vec::new();
        let mut search_engine = SearchEngine::new(&self.graph);

        for &start_id in start_nodes {
            let config = SearchConfig {
                pattern: &pattern,
                reverse: false,
                single_match: true,
                end_node_label: None,
                algorithm: crate::helpers::search_helpers::SearchAlgorithm::DFS,
            };

            if search_engine.find_match(start_id, config) {
                result.push(start_id);
            }
        }

        debug_assert!(result.is_sorted());
        result
    }

    /// Find all endpoints that match the given pattern
    pub fn find_endpoints(
        &self,
        pattern: Pattern,
        contained_node_labels: Vec<usize>,
        contained_edge_labels: Vec<usize>,
    ) -> Vec<usize> {
        // Check if we should use the optimization:
        // - Last node isn't specified (end of pattern has no label)
        // - First node label is specified and occurs in less than 1/5 of all nodes
        let last_node_unspecified = pattern.pattern_fragments.is_empty() 
            || pattern.pattern_fragments.last().unwrap().1.0.is_none();
        
        let first_node_rare = if let Some(start_label) = pattern.start_node.0 {
            let start_label_frequency = self.graph.get_nodes_by_label(start_label).len();
            let total_nodes = self.graph.get_parameters().0;
            start_label_frequency < total_nodes / 5 
        } else {
            false
        };

        // Use optimization: search from start nodes to find all endpoints
        if last_node_unspecified && first_node_rare {
            let start_nodes = self.get_candidate_nodes(pattern.start_node.0);
            let mut result = Vec::new();
            let mut search_engine = SearchEngine::new(&self.graph);

            for &start_id in start_nodes {
                let config = SearchConfig {
                    pattern: &pattern,
                    reverse: false,
                    single_match: false, // Find all matches, not just one
                    end_node_label: None, // No specific end node label
                    algorithm: crate::helpers::search_helpers::SearchAlgorithm::BFS,
                };

                let mut endpoints = search_engine.find_nodes(start_id, config);
                result.append(&mut endpoints);
            }

            result.sort_unstable();
            result.dedup();
            return result;
        }

        // Original implementation for other cases
        let mut dont_use = Vec::new();
        let end_nodes = self.get_candidate_nodes_general(
            &pattern,
            true,
            &mut dont_use,
            contained_node_labels,
            contained_edge_labels,
        );

        let mut result = Vec::new();
        let mut search_engine = SearchEngine::new(&self.graph);

        for &end_id in end_nodes {
            let config = SearchConfig {
                pattern: &pattern,
                reverse: true,
                single_match: true,
                end_node_label: pattern.start_node.0,
                algorithm: crate::helpers::search_helpers::SearchAlgorithm::DFS,
            };

            if search_engine.find_match(end_id, config) {
                result.push(end_id);
            }
        }

        debug_assert!(result.is_sorted());
        result
    }

    /// Find pairs with optimization to start from rarest label
    pub fn find_pairs(
        &self,
        pattern: Pattern,
        contained_node_labels: Vec<usize>,
        contained_edge_labels: Vec<usize>,
    ) -> Vec<(usize, usize, usize)> {
        // Check if we should start from the end node (if it's rarer than start node)
        let start_node_freq = if let Some(start_label) = pattern.start_node.0 {
            self.graph.get_nodes_by_label(start_label).len()
        } else {
            usize::MAX 
        };



        let end_node_freq = if !pattern.pattern_fragments.is_empty() {
            if let Some(end_label) = pattern.pattern_fragments.last().unwrap().1.0 {
                self.graph.get_nodes_by_label(end_label).len()
            } else {
                usize::MAX 
            }
        } else {
            usize::MAX
        };

        let last_edge = if !pattern.pattern_fragments.is_empty() {
            &pattern.pattern_fragments.last().unwrap().0
        } else {
            &EdgePattern::Simple(SimpleEdge(None))
        };
        let is_simple_with_label = matches!(
            last_edge,
            EdgePattern::Simple(SimpleEdge(Some(_)))
        );

        // Determine if we should search from end to start (reverse)
        let use_reverse = end_node_freq < start_node_freq && is_simple_with_label;

        if use_reverse {
            // Search from end nodes backward to find start nodes
            let mut dont_use = Vec::new();
            let end_nodes = self.get_candidate_nodes_general(
                &pattern,
                true, // reverse = true to get end nodes
                &mut dont_use,
                contained_node_labels,
                contained_edge_labels,
            );

            let mut start_end_pairs: FxHashMap<(usize, usize), usize> = FxHashMap::default();
            let mut search_engine = SearchEngine::new(&self.graph);

            for &end_id in end_nodes {
                let config = SearchConfig {
                    pattern: &pattern,
                    reverse: true, // Search backwards
                    single_match: false,
                    end_node_label: pattern.start_node.0, // Look for start node label
                    algorithm: crate::helpers::search_helpers::SearchAlgorithm::BFS,
                };

                let results: Vec<(usize, usize)> = search_engine.find_nodes_with_length(end_id, config);

                // Deduplicate and keep minimum distance for each (start_node, end_id) pair
                for (start_node, length) in results {
                    let key = (start_node, end_id);
                    match start_end_pairs.get(&key) {
                        Some(&existing_length) => {
                            if length < existing_length {
                                start_end_pairs.insert(key, length);
                            }
                        }
                        None => {
                            start_end_pairs.insert(key, length);
                        }
                    }
                }
            }

            // Convert HashMap to result vector
            let mut result: Vec<(usize, usize, usize)> = start_end_pairs
                .into_iter()
                .map(|((start_node, end_node), length)| (start_node, end_node, length))
                .collect();

            result.sort_unstable();
            return result;
        }

        

        // Default: search from start nodes 
        let mut dont_use = Vec::new();
        let start_nodes = self.get_candidate_nodes_general(
            &pattern,
            false,
            &mut dont_use,
            contained_node_labels,
            contained_edge_labels,
        );

        let mut start_end_pairs: FxHashMap<(usize, usize), usize> = FxHashMap::default();
        let mut search_engine = SearchEngine::new(&self.graph);

        for &start_id in start_nodes {
            let config = SearchConfig {
                pattern: &pattern,
                reverse: false,
                single_match: false,
                end_node_label: None,
                algorithm: crate::helpers::search_helpers::SearchAlgorithm::BFS,
            };

            let results: Vec<(usize, usize)> =
                search_engine.find_nodes_with_length(start_id, config);

            // Deduplicate and keep minimum distance for each (start_id, end_node) pair
            for (end_node, length) in results {
                let key = (start_id, end_node);
                match start_end_pairs.get(&key) {
                    Some(&existing_length) => {
                        if length < existing_length {
                            start_end_pairs.insert(key, length);
                        }
                    }
                    None => {
                        start_end_pairs.insert(key, length);
                    }
                }
            }
        }

        // Convert HashMap to result vector
        let mut result: Vec<(usize, usize, usize)> = start_end_pairs
            .into_iter()
            .map(|((start_node, end_node), length)| (start_node, end_node, length))
            .collect();

        result.sort_unstable();
        result
    }

    /// Get candidate nodes based on label (or all nodes if no label)
    fn get_candidate_nodes(&self, node_label: Option<usize>) -> &[usize] {
        match node_label {
            Some(label) => self.graph.get_nodes_by_label(label),
            None => self.graph.get_all_node_ids(),
        }
    }

    /// Get candidate node based on a search starting from the rarest node/edge label or just based on the label of the node itself.
    /// This depends on how rare the rarest label is.
    ///
    /// output_vec should not be used afterwards, as it only contains the result, if candidates came from the rarest label
    fn get_candidate_nodes_general<'a>(
        &'a self,
        pattern: &Pattern,
        reverse: bool,
        output_vec: &'a mut Vec<usize>,
        contained_node_labels: Vec<usize>,
        contained_edge_labels: Vec<usize>,
    ) -> &'a [usize] {

        if reverse && !pattern.pattern_fragments.is_empty() {
            return self.get_candidate_nodes(pattern.pattern_fragments.last().unwrap().1.0);
        } else {
            return self.get_candidate_nodes(pattern.start_node.0);
        }
        // if !self.contains_unbound_or_long_pattern(&pattern, reverse) {
        //     if reverse && !pattern.pattern_fragments.is_empty() {
        //         return self.get_candidate_nodes(pattern.pattern_fragments.last().unwrap().1.0);
        //     } else {
        //         return self.get_candidate_nodes(pattern.start_node.0);
        //     }
        // }

        let (rarest_node_label, rarest_node_freq) =
            self.find_rarest_node_label(contained_node_labels);
        let (rarest_edge_label, rarest_edge_freq) =
            self.find_rarest_edge_label(contained_edge_labels);

        if rarest_node_freq < rarest_edge_freq && rarest_node_freq < 0.01 {
            self.get_candidate_nodes_considering_rarest_label(
                pattern,
                reverse,
                rarest_node_label,
                false,
                output_vec,
            )
        } else if rarest_edge_freq < 0.01 {
            self.get_candidate_nodes_considering_rarest_label(
                pattern,
                reverse,
                rarest_edge_label,
                true,
                output_vec,
            )
        } else if reverse && !pattern.pattern_fragments.is_empty() {
            self.get_candidate_nodes(pattern.pattern_fragments.last().unwrap().1.0)
        } else {
            self.get_candidate_nodes(pattern.start_node.0)
        }
    }

    fn contains_unbound_or_long_pattern(&self, pattern: &Pattern, reverse: bool) -> bool {
        if pattern.pattern_fragments.is_empty() {
            return false;
        }

        let fragments_iter: Box<dyn Iterator<Item = (usize, &(EdgePattern, Node))>> = if reverse {
            Box::new(pattern.pattern_fragments.iter().enumerate().rev())
        } else {
            Box::new(pattern.pattern_fragments.iter().enumerate())
        };

        for (i, (edge_pattern, _)) in fragments_iter {
            // Skip the last element (or first if reverse)
            if (!reverse && i == pattern.pattern_fragments.len() - 1) || (reverse && i == 0) {
                break;
            }
            match edge_pattern {
                EdgePattern::VariableLengthSimple(variable_pattern) => {
                    if !variable_pattern.1.is_upper_bounded() || variable_pattern.1.max_count > 100
                    {
                        return true;
                    }
                }
                EdgePattern::VariableLengthComplex(variable_pattern) => {
                    if !variable_pattern.1.is_upper_bounded() || variable_pattern.1.max_count > 100
                    {
                        return true;
                    }
                }
                _ => {}
            }
        }
        false
    }

    fn get_candidate_nodes_considering_rarest_label<'a>(
        &'a self,
        pattern: &Pattern,
        reverse: bool,
        rarest_label: usize,
        is_edge_label: bool,
        output_vec: &'a mut Vec<usize>,
    ) -> &'a [usize] {
        let sub_pattern = if is_edge_label {
            if reverse {
                self.find_subpattern_after_edge_label(rarest_label, pattern)
            } else {
                self.find_subpattern_before_edge_label(rarest_label, pattern)
            }
        } else if reverse {
            self.find_subpattern_after_node_label(rarest_label, pattern)
        } else {
            self.find_subpattern_before_node_label(rarest_label, pattern)
        };

        // the nodes from which the search is started
        let label_nodes: Box<dyn Iterator<Item = &usize>> = if !is_edge_label {
            Box::new(self.get_candidate_nodes(Some(rarest_label)).iter())
        } else if !reverse {
            Box::new(
                self.graph
                    .get_edges_by_label(rarest_label)
                    .iter()
                    .map(|&edge_id| &self.graph.get_edge_by_id(edge_id).start)
                    .filter(|&&node_id| {
                        self.graph.node_has_label_optional(
                            node_id,
                            if sub_pattern.pattern_fragments.is_empty() {
                                sub_pattern.start_node.0
                            } else {
                                sub_pattern.pattern_fragments.last().unwrap().1.0
                            },
                        )
                    }),
            )
        } else {
            Box::new(
                self.graph
                    .get_edges_by_label(rarest_label)
                    .iter()
                    .map(|&edge_id| &self.graph.get_edge_by_id(edge_id).end)
                    .filter(|&&node_id| {
                        self.graph
                            .node_has_label_optional(node_id, sub_pattern.start_node.0)
                    }),
            )
        };
        let mut search_engine = SearchEngine::new(&self.graph);
        let end_node_label = if !reverse {
            sub_pattern.start_node.0
        } else if sub_pattern.pattern_fragments.last().is_some() {
            sub_pattern.pattern_fragments.last().unwrap().1.0
        } else {
            None
        };

        //println!("Sub-pattern: {:?}", sub_pattern);
        //All the start_points, that are reachable from the nodes with the rarest_label
        for node in label_nodes {
            let start_config = SearchConfig {
                pattern: &sub_pattern,
                single_match: false,
                reverse: !reverse, //Search in the opposite search direction
                algorithm: crate::helpers::search_helpers::SearchAlgorithm::BFS,
                end_node_label: end_node_label,
            };
            let mut result = search_engine.find_nodes(*node, start_config);
            output_vec.append(&mut result);

            if (output_vec.len() > self.graph.get_parameters().0) {
                if reverse && !pattern.pattern_fragments.is_empty() {
                    return self.get_candidate_nodes(pattern.pattern_fragments.last().unwrap().1.0);
                } else {
                    return self.get_candidate_nodes(pattern.start_node.0);
                }
            }
        }
        output_vec.sort_unstable();
        output_vec.dedup();
        output_vec.as_slice()
    }

    //Finds the subpattern before the first occurence of a node label in the pattern
    //If the label is not inside the pattern, the whole pattern is returned
    pub fn find_subpattern_before_node_label(&self, label: usize, pattern: &Pattern) -> Pattern {
        if pattern
            .start_node
            .0
            .is_some_and(|start_label| start_label == label)
        {
            return Pattern {
                start_node: pattern.start_node,
                pattern_fragments: vec![],
            };
        }

        let mut pattern_fragments: Vec<(EdgePattern, Node)> = Vec::new();

        for (edge_pattern, node) in &pattern.pattern_fragments {
            if let EdgePattern::VariableLengthComplex(variable_pattern) = edge_pattern {
                //Check if the label appears somewhere within the complex pattern
                let (steps, repetitions) = *variable_pattern.to_owned();

                //If the pattern could be repeated only once, ignore the optional label
                let end_index = if repetitions.min_count == 1 {
                    steps.len() - 1
                } else {
                    steps.len()
                };

                //Check if and if so at which position the label occurs in the pattern
                let mut contains_label = false;
                let mut label_index = 0;
                for index in 0..end_index {
                    if steps[index]
                        .1
                        .0
                        .is_some_and(|node_label| node_label == label)
                    {
                        contains_label = true;
                        label_index = index;
                        break;
                    }
                }

                //Add the edges inside the complex pattern incluse the node with the label to the subpattern
                if contains_label {
                    for i in 0..(label_index + 1) {
                        let (edge, node) = steps[i];
                        pattern_fragments.push((EdgePattern::Simple(edge), node));
                    }
                    //Stop the loop entirely, as we found a node with the label
                    break;
                }
            }

            if node.0.is_some_and(|node_label| node_label == label) {
                pattern_fragments.push((edge_pattern.clone(), *node));
                break;
            }

            pattern_fragments.push((edge_pattern.clone(), *node));
        }

        Pattern {
            start_node: pattern.start_node,
            pattern_fragments: pattern_fragments,
        }
    }

    //Finds the subpattern after the last occurence of a node label in the pattern
    //If the label is not inside the pattern, the whole pattern is returned
    pub fn find_subpattern_after_node_label(&self, label: usize, pattern: &Pattern) -> Pattern {
        let mut pattern_fragments: VecDeque<(EdgePattern, Node)> = VecDeque::new();
        let mut start_node = pattern.start_node;

        for (edge_pattern, node) in pattern.pattern_fragments.iter().rev() {
            if node.0.is_some_and(|node_label| node_label == label) {
                start_node = *node;
                break;
            }

            if let EdgePattern::VariableLengthComplex(variable_pattern) = edge_pattern {
                //Check if the label appears somewhere within the complex pattern
                let (steps, repetitions) = *variable_pattern.to_owned();
                let num_steps = steps.len();

                if repetitions.min_count != 1
                    && steps[num_steps - 1]
                        .1
                        .0
                        .is_some_and(|node_label| node_label == label)
                {
                    //The last node of the pattern, which is mandatory, has the label, therefore we need to go once through the whole pattern
                    //Push the whole variable length pattern before the node into the pattern_fragments and then the pair (last_edge_of_variable_pattern, node_after_variable_pattern)
                    pattern_fragments
                        .push_front((EdgePattern::Simple(steps[num_steps - 1].0), *node));
                    for index in 0..(num_steps - 1) {
                        pattern_fragments
                            .push_front((EdgePattern::Simple(steps[index].0), steps[index].1));
                    }
                    start_node = Node(Some(label));
                    break;
                }

                //Check if and if so at which position the label occurs in the pattern
                let mut contains_label = false;
                let mut label_index = 0;
                for index in 0..num_steps - 1 {
                    if steps[index]
                        .1
                        .0
                        .is_some_and(|node_label| node_label == label)
                    {
                        contains_label = true;
                        label_index = index;
                        break;
                    }
                }

                //Add the edges inside the complex pattern incluse the node with the label to the subpattern
                if contains_label {
                    for i in (label_index + 1..num_steps - 1).rev() {
                        let (edge, node) = steps[i];
                        pattern_fragments.push_front((EdgePattern::Simple(edge), node));
                    }
                    pattern_fragments
                        .push_front((EdgePattern::Simple(steps[num_steps - 1].0), *node));
                    start_node = Node(Some(label));
                    break;
                }
            }

            pattern_fragments.push_front((edge_pattern.clone(), *node));
        }

        Pattern {
            start_node: start_node,
            pattern_fragments: Vec::from(pattern_fragments),
        }
    }

    //Finds the subpattern before the first occurence of an edge label in the pattern
    //If the label is not inside the pattern, the whole pattern is returned
    pub fn find_subpattern_before_edge_label(&self, label: usize, pattern: &Pattern) -> Pattern {
        let mut pattern_fragments: Vec<(EdgePattern, Node)> = Vec::new();

        for (edge_pattern, node) in &pattern.pattern_fragments {
            match edge_pattern {
                EdgePattern::Simple(simple_edge) => {
                    if simple_edge
                        .0
                        .is_some_and(|simple_edge_label| simple_edge_label == label)
                    {
                        break;
                    }
                }
                EdgePattern::VariableLengthSimple(variable_pattern_simple) => {
                    if (**variable_pattern_simple)
                        .0
                        .0
                        .is_some_and(|simple_edge_label| simple_edge_label == label)
                    {
                        break;
                    }
                }
                EdgePattern::VariableLengthComplex(variable_pattern_complex) => {
                    let steps = &(**variable_pattern_complex).0;

                    //Check if and if so at which position the label occurs in the pattern
                    let mut contains_label = false;
                    let mut label_index = 0;
                    for index in 0..steps.len() {
                        if steps[index]
                            .0
                            .0
                            .is_some_and(|simple_edge_label| simple_edge_label == label)
                        {
                            contains_label = true;
                            label_index = index;
                            break;
                        }
                    }

                    if contains_label {
                        for i in 0..label_index {
                            let (simple_edge, node) = steps[i];
                            pattern_fragments.push((EdgePattern::Simple(simple_edge), node))
                        }
                        break;
                    }
                }
            }
            pattern_fragments.push((edge_pattern.to_owned(), node.to_owned()));
        }

        Pattern {
            start_node: pattern.start_node,
            pattern_fragments: pattern_fragments,
        }
    }

    //Finds the subpattern after the last occurence of an edge label in the pattern
    //If the label is not inside the pattern, the whole pattern is returned
    pub fn find_subpattern_after_edge_label(&self, label: usize, pattern: &Pattern) -> Pattern {
        let mut start_node = pattern.start_node;
        let mut pattern_fragments: VecDeque<(EdgePattern, Node)> = VecDeque::new();

        for (edge_pattern, node) in pattern.pattern_fragments.iter().rev() {
            match edge_pattern {
                EdgePattern::Simple(simple_edge) => {
                    if simple_edge
                        .0
                        .is_some_and(|simple_edge_label| simple_edge_label == label)
                    {
                        start_node = node.to_owned();
                        break;
                    } else {
                        pattern_fragments.push_front((edge_pattern.clone(), *node));
                    }
                }
                EdgePattern::VariableLengthSimple(variable_pattern_simple) => {
                    if (**variable_pattern_simple)
                        .0
                        .0
                        .is_some_and(|simple_edge_label| simple_edge_label == label)
                    {
                        start_node = node.to_owned();
                        break;
                    } else {
                        pattern_fragments.push_front((edge_pattern.clone(), *node));
                    }
                }
                EdgePattern::VariableLengthComplex(variable_pattern_complex) => {
                    let steps = &(**variable_pattern_complex).0;

                    //Check if and if so at which position the label occurs in the pattern
                    let mut contains_label = false;
                    let mut label_index = 0;
                    for index in 0..steps.len() {
                        if steps[index]
                            .0
                            .0
                            .is_some_and(|simple_edge_label| simple_edge_label == label)
                        {
                            contains_label = true;
                            label_index = index;
                        }
                    }

                    if contains_label {
                        if label_index == steps.len() - 1 {
                            start_node = node.to_owned();
                            break;
                        }
                        start_node = steps[label_index].1;

                        pattern_fragments.push_front((
                            EdgePattern::Simple(steps[steps.len() - 1].0),
                            node.to_owned(),
                        ));

                        for i in (label_index + 1..steps.len() - 1).rev() {
                            let (simple_edge, inside_node) = steps[i];
                            pattern_fragments
                                .push_front((EdgePattern::Simple(simple_edge), inside_node))
                        }
                    } else {
                        pattern_fragments.push_front((edge_pattern.clone(), *node));
                    }
                }
            }
        }

        Pattern {
            start_node: start_node,
            pattern_fragments: Vec::from(pattern_fragments),
        }
    }

    // Find rarest node label
    fn find_rarest_node_label(&self, node_labels: Vec<usize>) -> (usize, f32) {
        if node_labels.is_empty() {
            return (0, 1.0);
        }

        let mut rarest_label = node_labels[0];
        let mut rarest_label_frequency = self.graph.get_nodes_by_label(rarest_label).len();
        for label in node_labels {
            let label_frequency = self.graph.get_nodes_by_label(label).len();
            if label_frequency < rarest_label_frequency {
                rarest_label = label;
                rarest_label_frequency = label_frequency
            }
        }
        (
            rarest_label,
            rarest_label_frequency as f32 / self.graph.get_parameters().0 as f32,
        )
    }

    // Find rarest edge label
    fn find_rarest_edge_label(&self, edge_labels: Vec<usize>) -> (usize, f32) {
        if edge_labels.is_empty() {
            return (0, 1.0);
        }

        let mut rarest_label = edge_labels[0];
        let mut rarest_label_frequency = self.graph.get_edges_by_label(rarest_label).len();
        for label in edge_labels {
            let label_frequency = self.graph.get_edges_by_label(label).len();
            if label_frequency < rarest_label_frequency {
                rarest_label = label;
                rarest_label_frequency = label_frequency
            }
        }
        (
            rarest_label,
            rarest_label_frequency as f32 / self.graph.get_parameters().0 as f32,
        )
    }
}
