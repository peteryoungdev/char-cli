use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub type NodeIndex = usize;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum NodeKind {
    Root,
    Tool,
    PromptBase,
    PromptUsuario,
    Historico,
    Uso,
    Metricas,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GraphNode {
    pub index: NodeIndex,
    pub id: String,
    pub kind: NodeKind,
    pub label: String,
    pub data: HashMap<String, serde_json::Value>,
    pub children: Vec<NodeIndex>,
    pub parent: Option<NodeIndex>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl GraphNode {
    pub fn new(index: NodeIndex, id: String, kind: NodeKind, label: String) -> Self {
        let now = Utc::now();
        Self {
            index,
            id,
            kind,
            label,
            data: HashMap::new(),
            children: Vec::new(),
            parent: None,
            created_at: now,
            updated_at: now,
        }
    }

    pub fn set_data(&mut self, key: &str, value: serde_json::Value) {
        self.data.insert(key.to_string(), value);
        self.updated_at = Utc::now();
    }

    pub fn get_data(&self, key: &str) -> Option<&serde_json::Value> {
        self.data.get(key)
    }

    pub fn add_child(&mut self, child_index: NodeIndex) {
        if !self.children.contains(&child_index) {
            self.children.push(child_index);
        }
    }
}
