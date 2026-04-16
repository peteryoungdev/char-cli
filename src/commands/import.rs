use anyhow::Result;
use colored::Colorize;
use indicatif::{ProgressBar, ProgressStyle};

use crate::prompt::layers::{PromptBase, PromptUsuario};
use crate::seed;
use crate::state::{AppState, ToolData};

pub fn execute(state: &mut AppState) -> Result<()> {
    let tools = seed::all_tools();
    let total = tools.len();

    let pb = ProgressBar::new(total as u64);
    pb.set_style(
        ProgressStyle::with_template(
            "{spinner:.cyan} [{bar:40.cyan/blue}] {pos}/{len} {msg}"
        )
        .unwrap()
        .progress_chars(">> ")
    );

    let mut registered = 0u32;
    let mut skipped = 0u32;

    for tool in &tools {
        pb.set_message(tool.id.to_string());

        if state.graph.find_index_by_id(tool.id).is_some() {
            skipped += 1;
            pb.inc(1);
            continue;
        }

        state.graph.register_tool(tool.id, tool.descricao)?;

        let mut base = PromptBase::new(tool.id, tool.descricao);
        for regra in tool.regras {
            base.add_regra(regra);
        }
        base.add_restricao(&format!("Dependencias: {}", tool.deps));

        let mut usuario = PromptUsuario::new(tool.id);
        usuario.add_padrao(&format!("Categoria: {}", tool.categoria));

        state.tools.insert(tool.id.to_string(), ToolData {
            prompt_base: base,
            prompt_usuario: usuario,
        });

        let metrics_id = format!("{}_metricas", tool.id);
        if let Some(midx) = state.graph.find_index_by_id(&metrics_id) {
            if let Some(m) = state.graph.get_mut(midx) {
                m.set_data("categoria", serde_json::json!(tool.categoria));
                m.set_data("deps", serde_json::json!(tool.deps));
            }
        }

        registered += 1;
        pb.inc(1);
    }

    pb.finish_and_clear();

    println!(
        "{} Importacao concluida: {} registradas, {} ja existiam (total: {})",
        "[IMPORT]".bright_green(),
        registered.to_string().bright_white(),
        skipped.to_string().bright_yellow(),
        total.to_string().bright_cyan(),
    );

    state.save()?;

    let mut cat_counts: std::collections::HashMap<&str, u32> = std::collections::HashMap::new();
    for tool in &tools {
        *cat_counts.entry(tool.categoria).or_insert(0) += 1;
    }

    println!();
    println!("{}", "  Ferramentas por categoria:".bright_cyan());
    let cat_labels = [
        ("planilhas_dados", "Planilhas & Dados"),
        ("documentos", "Documentos"),
        ("pdf", "PDF"),
        ("visual_imagem", "Visual & Imagem"),
        ("web_interface", "Web & Interface"),
        ("codigo_dev", "Codigo & Dev"),
        ("financeiro_legal", "Financeiro & Legal"),
        ("audio_midia", "Audio & Midia"),
        ("ia_dados_cientificos", "IA & Dados Cientificos"),
        ("games_arte", "Games & Arte"),
    ];

    for (key, label) in &cat_labels {
        let count = cat_counts.get(key).unwrap_or(&0);
        println!("    {} {} ({})", "->".bright_cyan(), label, count.to_string().bright_white());
    }

    Ok(())
}
