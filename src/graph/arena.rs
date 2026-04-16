use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;

use super::node::{GraphNode, NodeIndex, NodeKind};

#[derive(Debug, Serialize, Deserialize)]
pub struct GraphArena {
    nodes: Vec<GraphNode>,
    id_to_index: HashMap<String, NodeIndex>,
    root_index: Option<NodeIndex>,
}

impl GraphArena {
    pub fn new() -> Self {
        let mut arena = Self {
            nodes: Vec::new(),
            id_to_index: HashMap::new(),
            root_index: None,
        };
        let root_idx = arena.create_node("ferramentas".to_string(), NodeKind::Root, "Ferramentas".to_string());
        arena.root_index = Some(root_idx);
        arena
    }

    pub fn create_node(&mut self, id: String, kind: NodeKind, label: String) -> NodeIndex {
        let index = self.nodes.len();
        let node = GraphNode::new(index, id.clone(), kind, label);
        self.nodes.push(node);
        self.id_to_index.insert(id, index);
        index
    }

    pub fn add_child(&mut self, parent: NodeIndex, child: NodeIndex) -> Result<()> {
        if parent >= self.nodes.len() || child >= self.nodes.len() {
            return Err(anyhow!("indice de no invalido"));
        }
        self.nodes[parent].add_child(child);
        self.nodes[child].parent = Some(parent);
        Ok(())
    }

    pub fn get(&self, index: NodeIndex) -> Option<&GraphNode> {
        self.nodes.get(index)
    }

    pub fn get_mut(&mut self, index: NodeIndex) -> Option<&mut GraphNode> {
        self.nodes.get_mut(index)
    }

    pub fn find_by_id(&self, id: &str) -> Option<&GraphNode> {
        self.id_to_index.get(id).and_then(|&idx| self.nodes.get(idx))
    }

    pub fn find_index_by_id(&self, id: &str) -> Option<NodeIndex> {
        self.id_to_index.get(id).copied()
    }

    pub fn root_index(&self) -> Option<NodeIndex> {
        self.root_index
    }

    pub fn node_count(&self) -> usize {
        self.nodes.len()
    }

    pub fn children_of(&self, index: NodeIndex) -> Vec<&GraphNode> {
        self.nodes.get(index)
            .map(|n| n.children.iter().filter_map(|&c| self.nodes.get(c)).collect())
            .unwrap_or_default()
    }

    pub fn find_children_by_kind(&self, parent: NodeIndex, kind: &NodeKind) -> Vec<&GraphNode> {
        self.children_of(parent)
            .into_iter()
            .filter(|n| &n.kind == kind)
            .collect()
    }

    pub fn register_tool(&mut self, tool_id: &str, tool_label: &str) -> Result<NodeIndex> {
        if self.find_index_by_id(tool_id).is_some() {
            return Err(anyhow!("ferramenta '{}' ja existe", tool_id));
        }

        let root = self.root_index.ok_or_else(|| anyhow!("grafo sem raiz"))?;
        let tool_idx = self.create_node(tool_id.to_string(), NodeKind::Tool, tool_label.to_string());
        self.add_child(root, tool_idx)?;

        let base_id = format!("{}_prompt_base", tool_id);
        let base_idx = self.create_node(base_id, NodeKind::PromptBase, "Prompt Base".to_string());
        self.add_child(tool_idx, base_idx)?;

        let user_id = format!("{}_prompt_usuario", tool_id);
        let user_idx = self.create_node(user_id, NodeKind::PromptUsuario, "Prompt Usuario".to_string());
        self.add_child(tool_idx, user_idx)?;

        let hist_id = format!("{}_historico", tool_id);
        let hist_idx = self.create_node(hist_id, NodeKind::Historico, "Historico".to_string());
        self.add_child(tool_idx, hist_idx)?;

        let metrics_id = format!("{}_metricas", tool_id);
        let metrics_idx = self.create_node(metrics_id, NodeKind::Metricas, "Metricas".to_string());
        self.add_child(tool_idx, metrics_idx)?;

        if let Some(m) = self.get_mut(metrics_idx) {
            m.set_data("taxa_retrabalho", serde_json::json!(0.0));
            m.set_data("total_execucoes", serde_json::json!(0));
            m.set_data("total_aprovados", serde_json::json!(0));
            m.set_data("total_rejeitados", serde_json::json!(0));
        }

        Ok(tool_idx)
    }

    pub fn record_usage(&mut self, tool_id: &str, descricao: &str, aprovado: bool) -> Result<NodeIndex> {
        let hist_id = format!("{}_historico", tool_id);
        let hist_idx = self.find_index_by_id(&hist_id)
            .ok_or_else(|| anyhow!("historico nao encontrado para '{}'", tool_id))?;

        let count = self.children_of(hist_idx).len();
        let uso_id = format!("{}_uso_{:03}", tool_id, count + 1);
        let uso_idx = self.create_node(uso_id, NodeKind::Uso, descricao.to_string());
        self.add_child(hist_idx, uso_idx)?;

        if let Some(uso) = self.get_mut(uso_idx) {
            uso.set_data("descricao", serde_json::json!(descricao));
            uso.set_data("aprovado", serde_json::json!(aprovado));
        }

        let metrics_id = format!("{}_metricas", tool_id);
        if let Some(midx) = self.find_index_by_id(&metrics_id) {
            if let Some(m) = self.get_mut(midx) {
                let total: u64 = m.get_data("total_execucoes")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0) + 1;
                let rejected: u64 = m.get_data("total_rejeitados")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0) + if !aprovado { 1 } else { 0 };
                let approved: u64 = m.get_data("total_aprovados")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(0) + if aprovado { 1 } else { 0 };

                let taxa = if total > 0 { (rejected as f64 / total as f64) * 100.0 } else { 0.0 };

                m.set_data("total_execucoes", serde_json::json!(total));
                m.set_data("total_aprovados", serde_json::json!(approved));
                m.set_data("total_rejeitados", serde_json::json!(rejected));
                m.set_data("taxa_retrabalho", serde_json::json!(taxa));
                m.set_data("ultima_execucao", serde_json::json!(chrono::Utc::now().to_rfc3339()));
            }
        }

        Ok(uso_idx)
    }

    pub fn save_to_file(&self, path: &Path) -> Result<()> {
        let json = serde_json::to_string_pretty(self)?;
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, json)?;
        Ok(())
    }

    pub fn load_from_file(path: &Path) -> Result<Self> {
        let json = std::fs::read_to_string(path)?;
        let arena: Self = serde_json::from_str(&json)?;
        Ok(arena)
    }

    pub fn get_tools(&self) -> Vec<&GraphNode> {
        self.root_index
            .map(|r| self.find_children_by_kind(r, &NodeKind::Tool))
            .unwrap_or_default()
    }
}

impl Default for GraphArena {
    fn default() -> Self {
        Self::new()
    }
}
