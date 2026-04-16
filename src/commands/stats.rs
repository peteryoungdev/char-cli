use anyhow::Result;
use colored::Colorize;

use crate::state::AppState;

pub fn execute(state: &AppState, tool: &str) -> Result<()> {
    let tool_data = state.get_tool_data(tool)?;

    println!("{}", "=".repeat(60).bright_black());
    println!(
        "{} Estatisticas de: {}",
        "[STATS]".bright_blue(), tool.bright_white().bold()
    );
    println!("{}", "=".repeat(60).bright_black());

    let metrics_id = format!("{}_metricas", tool);
    if let Some(metrics_node) = state.graph.find_by_id(&metrics_id) {
        let total = metrics_node.get_data("total_execucoes")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        let approved = metrics_node.get_data("total_aprovados")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        let rejected = metrics_node.get_data("total_rejeitados")
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        let taxa = metrics_node.get_data("taxa_retrabalho")
            .and_then(|v| v.as_f64())
            .unwrap_or(0.0);
        let ultima = metrics_node.get_data("ultima_execucao")
            .and_then(|v| v.as_str())
            .unwrap_or("nunca");

        println!();
        println!("  {} {}", "Total de execucoes:".bright_white(), total);
        println!("  {} {}", "Aprovados:".bright_green(), approved);
        println!("  {} {}", "Rejeitados:".bright_red(), rejected);

        let taxa_display = if taxa > 20.0 {
            format!("{:.1}% [ALERTA - acima do limiar]", taxa).bright_red().to_string()
        } else if taxa > 10.0 {
            format!("{:.1}% [atencao]", taxa).bright_yellow().to_string()
        } else {
            format!("{:.1}% [saudavel]", taxa).bright_green().to_string()
        };
        println!("  {} {}", "Taxa de retrabalho:".bright_white(), taxa_display);
        println!("  {} {}", "Ultima execucao:".bright_white(), ultima);
    }

    println!();
    println!("  {} v{} ({} preferencias, {} padroes)",
        "Prompt usuario:".bright_cyan(),
        tool_data.prompt_usuario.versao,
        tool_data.prompt_usuario.preferencias.len(),
        tool_data.prompt_usuario.padroes_aprendidos.len(),
    );
    println!("  {} {} regras, {} restricoes",
        "Prompt base:".bright_cyan(),
        tool_data.prompt_base.regras.len(),
        tool_data.prompt_base.restricoes.len(),
    );
    println!("{}", "=".repeat(60).bright_black());

    Ok(())
}
