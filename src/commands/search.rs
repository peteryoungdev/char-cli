use anyhow::Result;
use colored::Colorize;

use crate::state::AppState;

pub fn execute(state: &AppState, query: Option<&str>, categoria: Option<&str>) -> Result<()> {
    let tools = crate::seed::all_tools();

    let filtered: Vec<_> = tools.iter().filter(|t| {
        let matches_query = query.map_or(true, |q| {
            let q_lower = q.to_lowercase();
            t.id.to_lowercase().contains(&q_lower)
                || t.descricao.to_lowercase().contains(&q_lower)
                || t.deps.to_lowercase().contains(&q_lower)
        });

        let matches_cat = categoria.map_or(true, |c| {
            t.categoria == c
        });

        matches_query && matches_cat
    }).collect();

    if filtered.is_empty() {
        println!("{} Nenhuma ferramenta encontrada.", "[BUSCA]".bright_yellow());
        return Ok(());
    }

    println!("{}", "=".repeat(80).bright_black());
    println!(
        "{} {} resultados{}{}",
        "[BUSCA]".bright_cyan(),
        filtered.len().to_string().bright_white(),
        query.map_or(String::new(), |q| format!(" para \"{}\"", q.bright_yellow())),
        categoria.map_or(String::new(), |c| format!(" em [{}]", c.bright_magenta())),
    );
    println!("{}", "=".repeat(80).bright_black());

    let cat_labels: std::collections::HashMap<&str, &str> = [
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
    ].into_iter().collect();

    for (i, tool) in filtered.iter().enumerate() {
        let registered = state.graph.find_index_by_id(tool.id).is_some();
        let status = if registered {
            "ativo".bright_green()
        } else {
            "nao registrado".bright_black()
        };
        let cat_label = cat_labels.get(tool.categoria).unwrap_or(&tool.categoria);

        println!(
            "  #{:<3} {} [{}] [{}]",
            (i + 1).to_string().bright_black(),
            tool.id.bright_white().bold(),
            cat_label.bright_blue(),
            status,
        );
        println!(
            "       {} | deps: {}",
            tool.descricao.bright_black(),
            tool.deps.bright_black(),
        );
    }

    println!("{}", "=".repeat(80).bright_black());
    Ok(())
}
