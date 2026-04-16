use anyhow::Result;
use colored::Colorize;

use crate::prompt::layers::{PromptBase, PromptUsuario};
use crate::state::AppState;

pub fn execute(state: &mut AppState, tool_id: &str, descricao: &str) -> Result<()> {
    state.graph.register_tool(tool_id, descricao)?;

    let base = PromptBase::new(tool_id, descricao);
    let usuario = PromptUsuario::new(tool_id);
    state.tools.insert(tool_id.to_string(), crate::state::ToolData {
        prompt_base: base,
        prompt_usuario: usuario,
    });

    state.save()?;

    println!(
        "{} Ferramenta '{}' registrada com sucesso",
        "[REGISTER]".bright_green(), tool_id
    );
    println!("  {} prompt_base, prompt_usuario, historico, metricas",
        "Subnos criados:".bright_cyan()
    );

    Ok(())
}
