use crate::crdt::CRDTValue;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use tokio::sync::mpsc;

pub type NodeId = String;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncMessage {
    pub sender: NodeId,
    pub timestamp: u64,
    pub updates: HashMap<String, CRDTValue>,
}

pub struct StateSync {
    node_id: NodeId,
    peers: Vec<NodeId>,
    message_tx: mpsc::UnboundedSender<SyncMessage>,
    message_rx: mpsc::UnboundedReceiver<SyncMessage>,
    clock: u64,
}

impl StateSync {
    pub fn new(node_id: NodeId) -> Self {
        let (tx, rx) = mpsc::unbounded_channel();
        
        Self {
            node_id,
            peers: Vec::new(),
            message_tx: tx,
            message_rx: rx,
            clock: 0,
        }
    }
    
    pub fn add_peer(&mut self, peer_id: NodeId) {
        if !self.peers.contains(&peer_id) {
            self.peers.push(peer_id);
        }
    }
    
    pub fn remove_peer(&mut self, peer_id: &NodeId) {
        self.peers.retain(|p| p != peer_id);
    }
    
    pub fn broadcast(&mut self, updates: HashMap<String, CRDTValue>) -> Result<(), String> {
        self.clock += 1;
        
        let message = SyncMessage {
            sender: self.node_id.clone(),
            timestamp: self.clock,
            updates,
        };
        
        self.message_tx.send(message)
            .map_err(|e| format!("Broadcast failed: {}", e))
    }
    
    pub async fn receive_updates(&mut self) -> Option<SyncMessage> {
        self.message_rx.recv().await
    }
    
    pub fn try_receive_updates(&mut self) -> Result<SyncMessage, tokio::sync::mpsc::error::TryRecvError> {
        self.message_rx.try_recv()
    }
    
    pub fn get_node_id(&self) -> &NodeId {
        &self.node_id
    }
    
    pub fn get_peers(&self) -> &[NodeId] {
        &self.peers
    }
    
    pub fn get_clock(&self) -> u64 {
        self.clock
    }
    
    pub fn advance_clock(&mut self, remote_clock: u64) {
        self.clock = self.clock.max(remote_clock) + 1;
    }
}

#[derive(Debug, Clone)]
pub struct SyncStats {
    pub messages_sent: u64,
    pub messages_received: u64,
    pub bytes_sent: u64,
    pub bytes_received: u64,
    pub conflicts_resolved: u64,
}

impl SyncStats {
    pub fn new() -> Self {
        Self {
            messages_sent: 0,
            messages_received: 0,
            bytes_sent: 0,
            bytes_received: 0,
            conflicts_resolved: 0,
        }
    }
}

impl Default for SyncStats {
    fn default() -> Self {
        Self::new()
    }
}
