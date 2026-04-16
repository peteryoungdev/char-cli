use anyhow::Result;
use colored::Colorize;

use crate::prompt::compiler::PromptCompiler;
use crate::state::AppState;

pub fn execute(state: &AppState, tool: &str) -> Result<()> {
    let tool_data = state.get_tool_data(tool)?;

    println!("{}", "=".repeat(72).bright_black());
    println!(
        "{} Prompt compilado para: {}",
        "[PROMPT]".bright_magenta(), tool.bright_white().bold()
    );
    println!("{}", "=".repeat(72).bright_black());
    println!();

    let compiled = PromptCompiler::compile(&tool_data.prompt_base, &tool_data.prompt_usuario);
    println!("{}", compiled);
    println!();

    let tokens = PromptCompiler::estimate_tokens(&tool_data.prompt_base, &tool_data.prompt_usuario);
    println!("{}", "-".repeat(72).bright_black());
    println!(
        "  {} ~{} tokens | prompt_base: {} regras | prompt_usuario: v{} ({} prefs)",
        "Estimativa:".bright_yellow(),
        tokens,
        tool_data.prompt_base.regras.len(),
        tool_data.prompt_usuario.versao,
        tool_data.prompt_usuario.preferencias.len(),
    );
    println!("{}", "=".repeat(72).bright_black());

    Ok(())
}
