use crate::crdt::{CRDTValue, GCounter, PNCounter, LWWRegister};
use crate::sync::{StateSync, SyncMessage};
use dashmap::DashMap;
use std::sync::Arc;
use serde::{Deserialize, Serialize};

pub type NodeId = String;

#[derive(Clone)]
pub struct DistributedState {
    node_id: NodeId,
    state: Arc<DashMap<String, CRDTValue>>,
    sync: Arc<tokio::sync::Mutex<StateSync>>,
}

impl DistributedState {
    pub fn new(node_id: NodeId) -> Self {
        Self {
            node_id: node_id.clone(),
            state: Arc::new(DashMap::new()),
            sync: Arc::new(tokio::sync::Mutex::new(StateSync::new(node_id))),
        }
    }
    
    pub async fn add_peer(&self, peer_id: NodeId) {
        let mut sync = self.sync.lock().await;
        sync.add_peer(peer_id);
    }
    
    pub async fn increment_counter(&self, key: &str, amount: u64) {
        let mut value = self.state.entry(key.to_string())
            .or_insert_with(|| CRDTValue::GCounter(GCounter::new()));
        
        if let CRDTValue::GCounter(counter) = value.value_mut() {
            counter.increment(&self.node_id, amount);
        }
        
        // Broadcast update
        let mut updates = std::collections::HashMap::new();
        updates.insert(key.to_string(), value.value().clone());
        
        let mut sync = self.sync.lock().await;
        let _ = sync.broadcast(updates);
    }
    
    pub async fn increment_pn_counter(&self, key: &str, amount: i64) {
        let mut value = self.state.entry(key.to_string())
            .or_insert_with(|| CRDTValue::PNCounter(PNCounter::new()));
        
        if let CRDTValue::PNCounter(counter) = value.value_mut() {
            if amount >= 0 {
                counter.increment(&self.node_id, amount as u64);
            } else {
                counter.decrement(&self.node_id, (-amount) as u64);
            }
        }
        
        // Broadcast update
        let mut updates = std::collections::HashMap::new();
        updates.insert(key.to_string(), value.value().clone());
        
        let mut sync = self.sync.lock().await;
        let _ = sync.broadcast(updates);
    }
    
    pub async fn set_register(&self, key: &str, value: f64, timestamp: u64) {
        let mut entry = self.state.entry(key.to_string())
            .or_insert_with(|| CRDTValue::LWWRegisterF64(
                LWWRegister::new(0.0, self.node_id.clone())
            ));
        
        if let CRDTValue::LWWRegisterF64(register) = entry.value_mut() {
            register.set(value, timestamp);
        }
        
        // Broadcast update
        let mut updates = std::collections::HashMap::new();
        updates.insert(key.to_string(), entry.value().clone());
        
        let mut sync = self.sync.lock().await;
        let _ = sync.broadcast(updates);
    }
    
    pub fn get_counter(&self, key: &str) -> Option<u64> {
        self.state.get(key).and_then(|entry| {
            if let CRDTValue::GCounter(counter) = entry.value() {
                Some(counter.value())
            } else {
                None
            }
        })
    }
    
    pub fn get_pn_counter(&self, key: &str) -> Option<i64> {
        self.state.get(key).and_then(|entry| {
            if let CRDTValue::PNCounter(counter) = entry.value() {
                Some(counter.value())
            } else {
                None
            }
        })
    }
    
    pub fn get_register(&self, key: &str) -> Option<f64> {
        self.state.get(key).and_then(|entry| {
            if let CRDTValue::LWWRegisterF64(register) = entry.value() {
                Some(*register.get())
            } else {
                None
            }
        })
    }
    
    pub async fn apply_sync_message(&self, message: SyncMessage) {
        // Advance clock
        let mut sync = self.sync.lock().await;
        sync.advance_clock(message.timestamp);
        drop(sync);
        
        // Merge updates
        for (key, remote_value) in message.updates {
            let mut entry = self.state.entry(key)
                .or_insert(remote_value.clone());
            
            entry.value_mut().merge(&remote_value);
        }
    }
    
    pub async fn sync_with_peers(&self) -> Result<(), String> {
        let mut sync = self.sync.lock().await;
        
        // Receive all pending messages
        while let Ok(message) = sync.try_receive_updates() {
            drop(sync);
            self.apply_sync_message(message).await;
            sync = self.sync.lock().await;
        }
        
        Ok(())
    }
    
    pub fn get_all_keys(&self) -> Vec<String> {
        self.state.iter().map(|entry| entry.key().clone()).collect()
    }
    
    pub fn get_node_id(&self) -> &NodeId {
        &self.node_id
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StateSnapshot {
    pub timestamp: u64,
    pub node_id: NodeId,
    pub entries: std::collections::HashMap<String, CRDTValue>,
}

impl StateSnapshot {
    pub fn from_state(state: &DistributedState, timestamp: u64) -> Self {
        let entries = state.state.iter()
            .map(|entry| (entry.key().clone(), entry.value().clone()))
            .collect();
        
        Self {
            timestamp,
            node_id: state.node_id.clone(),
            entries,
        }
    }
}
