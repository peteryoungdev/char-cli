use anyhow::Result;
use colored::Colorize;

use crate::state::AppState;

pub fn execute(state: &mut AppState, tool: &str, insight: Option<&str>, from_interaction: Option<&str>) -> Result<()> {
    if let Some(insight_text) = insight {
        let tool_data = state.get_tool_data_mut(tool)?;
        tool_data.prompt_usuario.add_preferencia(insight_text);
        println!(
            "{} Aprendizado consolidado para '{}': \"{}\"",
            "[LEARN]".bright_green(), tool, insight_text
        );
        println!(
            "  {} Prompt usuario v{} ({} preferencias, {} padroes)",
            "->".bright_yellow(),
            tool_data.prompt_usuario.versao,
            tool_data.prompt_usuario.preferencias.len(),
            tool_data.prompt_usuario.padroes_aprendidos.len(),
        );
    }

    if let Some(interaction_id) = from_interaction {
        let hist_id = format!("{}_historico", tool);
        let descricao_found = {
            if let Some(hist_idx) = state.graph.find_index_by_id(&hist_id) {
                let children = state.graph.children_of(hist_idx);
                children.iter()
                    .find(|c| c.id == interaction_id)
                    .and_then(|uso| {
                        uso.get_data("descricao")
                            .and_then(|v| v.as_str())
                            .map(|s| s.to_string())
                    })
            } else {
                None
            }
        };

        if let Some(descricao) = descricao_found {
            let padrao = format!("Aprendido da interacao {}: {}", interaction_id, descricao);
            let tool_data = state.get_tool_data_mut(tool)?;
            tool_data.prompt_usuario.add_padrao(&padrao);
            println!(
                "{} Padrao extraido da interacao '{}': \"{}\"",
                "[LEARN]".bright_green(), interaction_id, descricao
            );
        } else {
            println!(
                "{} Interacao '{}' nao encontrada no historico de '{}'",
                "[ERRO]".bright_red(), interaction_id, tool
            );
        }
    }

    {
        let tool_data = state.get_tool_data(tool)?;
        let token_est = tool_data.prompt_usuario.token_estimate();
        let max_tokens = 2000;
        if token_est > max_tokens {
            println!(
                "{} Alerta: prompt_usuario de '{}' esta com ~{} tokens (limite: {}). Considere compressao semantica.",
                "[WARN]".bright_yellow(), tool, token_est, max_tokens
            );
        }
    }

    state.save()?;
    Ok(())
}
