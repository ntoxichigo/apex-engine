use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::cmp::Ordering;

pub type NodeId = String;

// Grow-only Counter (G-Counter)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GCounter {
    counts: HashMap<NodeId, u64>,
}

impl GCounter {
    pub fn new() -> Self {
        Self {
            counts: HashMap::new(),
        }
    }
    
    pub fn increment(&mut self, node_id: &NodeId, amount: u64) {
        *self.counts.entry(node_id.clone()).or_insert(0) += amount;
    }
    
    pub fn value(&self) -> u64 {
        self.counts.values().sum()
    }
    
    pub fn merge(&mut self, other: &GCounter) {
        for (node, &count) in &other.counts {
            let current = self.counts.entry(node.clone()).or_insert(0);
            *current = (*current).max(count);
        }
    }
}

// Positive-Negative Counter (PN-Counter)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PNCounter {
    positive: GCounter,
    negative: GCounter,
}

impl PNCounter {
    pub fn new() -> Self {
        Self {
            positive: GCounter::new(),
            negative: GCounter::new(),
        }
    }
    
    pub fn increment(&mut self, node_id: &NodeId, amount: u64) {
        self.positive.increment(node_id, amount);
    }
    
    pub fn decrement(&mut self, node_id: &NodeId, amount: u64) {
        self.negative.increment(node_id, amount);
    }
    
    pub fn value(&self) -> i64 {
        self.positive.value() as i64 - self.negative.value() as i64
    }
    
    pub fn merge(&mut self, other: &PNCounter) {
        self.positive.merge(&other.positive);
        self.negative.merge(&other.negative);
    }
}

// Last-Write-Wins Register (LWW-Register)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LWWRegister<T: Clone> {
    value: T,
    timestamp: u64,
    node_id: NodeId,
}

impl<T: Clone> LWWRegister<T> {
    pub fn new(initial_value: T, node_id: NodeId) -> Self {
        Self {
            value: initial_value,
            timestamp: 0,
            node_id,
        }
    }
    
    pub fn set(&mut self, value: T, timestamp: u64) {
        if timestamp > self.timestamp {
            self.value = value;
            self.timestamp = timestamp;
        } else if timestamp == self.timestamp {
            // Tie-break by node_id
            // (deterministic ordering)
        }
    }
    
    pub fn get(&self) -> &T {
        &self.value
    }
    
    pub fn merge(&mut self, other: &LWWRegister<T>) {
        match self.timestamp.cmp(&other.timestamp) {
            Ordering::Less => {
                self.value = other.value.clone();
                self.timestamp = other.timestamp;
                self.node_id = other.node_id.clone();
            },
            Ordering::Equal => {
                // Tie-break by node_id (lexicographic)
                if other.node_id < self.node_id {
                    self.value = other.value.clone();
                    self.node_id = other.node_id.clone();
                }
            },
            Ordering::Greater => {
                // Keep current value
            },
        }
    }
}

// Observed-Remove Set (OR-Set)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ORSet<T: Clone + Eq + std::hash::Hash> {
    elements: HashMap<T, HashSet<(NodeId, u64)>>, // element -> set of (node, unique_id)
}

impl<T: Clone + Eq + std::hash::Hash> ORSet<T> {
    pub fn new() -> Self {
        Self {
            elements: HashMap::new(),
        }
    }
    
    pub fn add(&mut self, element: T, node_id: NodeId, unique_id: u64) {
        self.elements
            .entry(element)
            .or_insert_with(HashSet::new)
            .insert((node_id, unique_id));
    }
    
    pub fn remove(&mut self, element: &T) {
        self.elements.remove(element);
    }
    
    pub fn contains(&self, element: &T) -> bool {
        self.elements.contains_key(element)
    }
    
    pub fn elements(&self) -> Vec<T> {
        self.elements.keys().cloned().collect()
    }
    
    pub fn merge(&mut self, other: &ORSet<T>) {
        for (element, tags) in &other.elements {
            self.elements
                .entry(element.clone())
                .or_insert_with(HashSet::new)
                .extend(tags.clone());
        }
    }
}

// Generic CRDT value wrapper
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum CRDTValue {
    GCounter(GCounter),
    PNCounter(PNCounter),
    LWWRegisterF64(LWWRegister<f64>),
    LWWRegisterString(LWWRegister<String>),
}

impl CRDTValue {
    pub fn merge(&mut self, other: &CRDTValue) {
        match (self, other) {
            (CRDTValue::GCounter(a), CRDTValue::GCounter(b)) => a.merge(b),
            (CRDTValue::PNCounter(a), CRDTValue::PNCounter(b)) => a.merge(b),
            (CRDTValue::LWWRegisterF64(a), CRDTValue::LWWRegisterF64(b)) => a.merge(b),
            (CRDTValue::LWWRegisterString(a), CRDTValue::LWWRegisterString(b)) => a.merge(b),
            _ => {
                // Type mismatch - should not happen in correct usage
            }
        }
    }
}

impl Default for GCounter {
    fn default() -> Self {
        Self::new()
    }
}

impl Default for PNCounter {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Clone + Eq + std::hash::Hash> Default for ORSet<T> {
    fn default() -> Self {
        Self::new()
    }
}
