use anyhow::Result;
use colored::Colorize;

use crate::state::AppState;

pub fn execute(state: &mut AppState, tool: &str, key: &str, value: &str) -> Result<()> {
    let tool_data = state.get_tool_data_mut(tool)?;

    match key {
        "prompt_base" => {
            tool_data.prompt_base.descricao = value.to_string();
            println!("{} prompt_base de '{}' atualizado", "[CONFIGURE]".bright_cyan(), tool);
        }
        "add_regra" => {
            tool_data.prompt_base.add_regra(value);
            println!("{} regra adicionada a '{}'", "[CONFIGURE]".bright_cyan(), tool);
        }
        "add_restricao" => {
            tool_data.prompt_base.add_restricao(value);
            println!("{} restricao adicionada a '{}'", "[CONFIGURE]".bright_cyan(), tool);
        }
        "contexto" => {
            tool_data.prompt_usuario.set_contexto(value);
            println!("{} contexto de negocio atualizado para '{}'", "[CONFIGURE]".bright_cyan(), tool);
        }
        "nome_usuario" => {
            tool_data.prompt_usuario.set_nome(value);
            println!("{} nome do usuario definido para '{}'", "[CONFIGURE]".bright_cyan(), tool);
        }
        _ => {
            println!("{} chave '{}' desconhecida. Use: prompt_base, add_regra, add_restricao, contexto, nome_usuario",
                "[ERRO]".bright_red(), key
            );
        }
    }

    state.save()?;
    Ok(())
}
