use rustc_hash::FxHashSet;
use std::hash::{Hash, Hasher};

/// Compact representation for visited node sets with three-tier optimization
/// Automatically switches to more memory-efficient representations for very large graphs
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompactVisited {
    Small(u64),                    // For graphs with ≤64 nodes (8 bytes)
    Large(Vec<u64>),              // For graphs with 65-10000 nodes (chunked bitsets)
    VeryLarge(FxHashSet<usize>),  // For graphs with >10000 nodes (O(1) sparse hash set)
}

impl CompactVisited {
    pub fn new(max_nodes: usize) -> Self {
        if max_nodes <= 64 {
            CompactVisited::Small(0)
        } else if max_nodes <= 10_000 {
            let chunks = (max_nodes + 63) / 64; // Round up division
            CompactVisited::Large(vec![0; chunks])
        } else {
            // For very large graphs, use sparse set representation
            CompactVisited::VeryLarge(FxHashSet::default())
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
            CompactVisited::VeryLarge(nodes) => {
                nodes.contains(&node)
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
            CompactVisited::VeryLarge(nodes) => {
                nodes.insert(node);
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

// Custom Hash implementation for CompactVisited
impl Hash for CompactVisited {
    fn hash<H: Hasher>(&self, state: &mut H) {
        match self {
            CompactVisited::Small(bits) => {
                0u8.hash(state); // Discriminant
                bits.hash(state);
            }
            CompactVisited::Large(chunks) => {
                1u8.hash(state);
                chunks.len().hash(state);

                let mut combined_hash: u64 = 0;
                for &chunk in chunks {
                    let mut temp_hasher = rustc_hash::FxHasher::default();
                    chunk.hash(&mut temp_hasher);
                    // Use wrapping_add to avoid overflow and maintain speed
                    combined_hash = combined_hash.wrapping_add(temp_hasher.finish());
                }
                combined_hash.hash(state);
            }
            CompactVisited::VeryLarge(nodes) => {
                2u8.hash(state);
                nodes.len().hash(state);

                let mut combined_hash: u64 = 0;
                for &node in nodes {
                    let mut temp_hasher = rustc_hash::FxHasher::default();
                    node.hash(&mut temp_hasher);
                    combined_hash = combined_hash.wrapping_add(temp_hasher.finish());
                }
                combined_hash.hash(state);
            }
        }
    }
}