/// enum representing input commands
#[derive(Debug)]
pub enum Command {
    /// (number of nodes, number of edges)
    SetParams(usize, usize),
    /// (id, value, node labels)
    AddNode(usize, String, Vec<String>),
    /// (source node id, target node id, edge label)
    AddEdge(usize, usize, String),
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
/// 
/// nodes\[n] is the nth node, edge_pattern\[m] the edge pattern between the mth and the (m+1)th node
/// 
/// nodes is always one element longer than edge_patterns
#[derive(Debug)]
pub struct Pattern {
    pub nodes: Vec<Node>,
    pub edge_patterns: Vec<EdgePattern>,
}

/// represents a node with an optional label
#[derive(Debug)]
pub struct Node(pub Option<String>);

/// represents an edge with an optional label
#[derive(Debug)]
pub struct SimpleEdge(pub Option<String>);

/// represents an edge pattern between nodes
#[derive(Debug)]
pub enum EdgePattern {
    /// just a simple edge
    Simple(SimpleEdge),
    /// a pattern of variable length that just contains a simple edge
    VariableLengthSimple(SimpleEdge, Repitions),
    /// a pattern of variable length that contains a complex pattern
    /// 
    /// Vec\<Node>\[n] is the node following the nth edge
    /// 
    /// Vec\<SimpleEdge> and Vec\<Node> always have the same length
    VariableLengthComplex(Vec<SimpleEdge>, Vec<Node>, Repitions),
}

/// the number of times an edge pattern can be repeated
/// 
/// if max_count is zero, then the amount of possible repititions is not bounded from above
#[derive(Debug)]
pub struct Repitions {
    pub min_count: u32,
    pub max_count: u32,
}

impl Repitions {
    /// whether the amount of possible repitions is bounded from above
    pub fn is_upper_bounded(&self) -> bool {
        self.max_count != 0
    }
}
