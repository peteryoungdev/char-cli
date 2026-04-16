use anyhow::{anyhow, Result};
use colored::Colorize;

use crate::prompt::layers::PromptUsuario;
use crate::state::AppState;

pub fn execute(state: &mut AppState, tool: &str, scope: &str) -> Result<()> {
    match scope {
        "usuario" => {
            let tool_data = state.get_tool_data_mut(tool)?;
            let old_version = tool_data.prompt_usuario.versao;
            tool_data.prompt_usuario = PromptUsuario::new(tool);
            println!(
                "{} prompt_usuario de '{}' resetado (v{} -> v1)",
                "[RESET]".bright_yellow(), tool, old_version
            );
        }
        "historico" => {
            let hist_id = format!("{}_historico", tool);
            if let Some(hist_idx) = state.graph.find_index_by_id(&hist_id) {
                if let Some(hist_node) = state.graph.get_mut(hist_idx) {
                    hist_node.children.clear();
                }
                println!(
                    "{} historico de '{}' limpo",
                    "[RESET]".bright_yellow(), tool
                );
            } else {
                return Err(anyhow!("historico nao encontrado para '{}'", tool));
            }
        }
        "metricas" => {
            let metrics_id = format!("{}_metricas", tool);
            if let Some(midx) = state.graph.find_index_by_id(&metrics_id) {
                if let Some(m) = state.graph.get_mut(midx) {
                    m.set_data("taxa_retrabalho", serde_json::json!(0.0));
                    m.set_data("total_execucoes", serde_json::json!(0));
                    m.set_data("total_aprovados", serde_json::json!(0));
                    m.set_data("total_rejeitados", serde_json::json!(0));
                }
                println!(
                    "{} metricas de '{}' resetadas",
                    "[RESET]".bright_yellow(), tool
                );
            }
        }
        "tudo" => {
            execute(state, tool, "usuario")?;
            execute(state, tool, "historico")?;
            execute(state, tool, "metricas")?;
        }
        _ => {
            println!(
                "{} escopo '{}' invalido. Use: usuario, historico, metricas, tudo",
                "[ERRO]".bright_red(), scope
            );
        }
    }

    state.save()?;
    Ok(())
}
