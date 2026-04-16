use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

use crate::graph::arena::GraphArena;
use crate::prompt::layers::{PromptBase, PromptUsuario};

#[derive(Debug, Serialize, Deserialize)]
pub struct ToolData {
    pub prompt_base: PromptBase,
    pub prompt_usuario: PromptUsuario,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct AppState {
    pub graph: GraphArena,
    pub tools: HashMap<String, ToolData>,
    #[serde(skip)]
    data_dir: PathBuf,
}

impl AppState {
    pub fn load_or_create() -> Result<Self> {
        let data_dir = Self::resolve_data_dir()?;
        let graph_path = data_dir.join("graph.json");
        let tools_path = data_dir.join("tools.json");

        let graph = if graph_path.exists() {
            GraphArena::load_from_file(&graph_path)?
        } else {
            GraphArena::new()
        };

        let tools: HashMap<String, ToolData> = if tools_path.exists() {
            let json = std::fs::read_to_string(&tools_path)?;
            serde_json::from_str(&json)?
        } else {
            HashMap::new()
        };

        Ok(Self { graph, tools, data_dir })
    }

    pub fn save(&self) -> Result<()> {
        std::fs::create_dir_all(&self.data_dir)?;

        let graph_path = self.data_dir.join("graph.json");
        self.graph.save_to_file(&graph_path)?;

        let tools_path = self.data_dir.join("tools.json");
        let tools_json = serde_json::to_string_pretty(&self.tools)?;
        std::fs::write(&tools_path, tools_json)?;

        Ok(())
    }

    pub fn get_tool_data(&self, tool_id: &str) -> Result<&ToolData> {
        self.tools.get(tool_id)
            .ok_or_else(|| anyhow!("Ferramenta '{}' nao encontrada. Use 'char register' primeiro.", tool_id))
    }

    pub fn get_tool_data_mut(&mut self, tool_id: &str) -> Result<&mut ToolData> {
        self.tools.get_mut(tool_id)
            .ok_or_else(|| anyhow!("Ferramenta '{}' nao encontrada. Use 'char register' primeiro.", tool_id))
    }

    fn resolve_data_dir() -> Result<PathBuf> {
        let dir = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("char-cli");
        std::fs::create_dir_all(&dir)?;
        Ok(dir)
    }

    pub fn data_dir(&self) -> &PathBuf {
        &self.data_dir
    }
}
