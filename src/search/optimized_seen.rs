/// Compact representation for visited node sets
/// For graphs with ≤64 nodes, use u64 as a bitset
/// For larger graphs, use a custom compact representation
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum CompactVisited {
    Small(u64),           // For graphs with ≤64 nodes
    Large(Vec<u64>),      // For larger graphs, chunked into u64s
}

impl CompactVisited {
    pub fn new(max_nodes: usize) -> Self {
        if max_nodes <= 64 {
            CompactVisited::Small(0)
        } else {
            let chunks = (max_nodes + 63) / 64; // Round up division
            CompactVisited::Large(vec![0; chunks])
        }
    }

    /// Check if a node is visited
    pub fn contains(&self, node: usize) -> bool {
        match self {
            CompactVisited::Small(bits) => {
                if node < 64 {
                    (*bits & (1 << node)) != 0
                } else {
                    false
                }
            }
            CompactVisited::Large(chunks) => {
                let chunk_idx = node / 64;
                if chunk_idx < chunks.len() {
                    let bit_idx = node % 64;
                    (chunks[chunk_idx] & (1 << bit_idx)) != 0
                } else {
                    false
                }
            }
        }
    }

    /// Set a node as visited
    pub fn set(&mut self, node: usize) {
        match self {
            CompactVisited::Small(bits) => {
                if node < 64 {
                    *bits |= 1 << node;
                }
            }
            CompactVisited::Large(chunks) => {
                let chunk_idx = node / 64;
                if chunk_idx >= chunks.len() {
                    chunks.resize(chunk_idx + 1, 0);
                }
                let bit_idx = node % 64;
                chunks[chunk_idx] |= 1 << bit_idx;
            }
        }
    }

    /// Insert a node as visited (alias for set for compatibility)
    pub fn insert(&mut self, node: usize) {
        self.set(node);
    }

    /// Create a copy with an additional node set
    pub fn with_node_set(&self, node: usize) -> Self {
        let mut result = self.clone();
        result.set(node);
        result
    }
}