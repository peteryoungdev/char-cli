use super::layers::{PromptBase, PromptUsuario};

pub struct PromptCompiler;

impl PromptCompiler {
    pub fn compile(base: &PromptBase, usuario: &PromptUsuario) -> String {
        let mut output = String::new();
        output.push_str("<contexto_ferramenta>\n");
        output.push_str(&base.render());
        output.push('\n');
        output.push_str(&usuario.render());
        output.push('\n');
        output.push_str("</contexto_ferramenta>");
        output
    }

    pub fn compile_with_historico(
        base: &PromptBase,
        usuario: &PromptUsuario,
        historico: &[String],
    ) -> String {
        let mut output = Self::compile(base, usuario);
        if !historico.is_empty() {
            output.push_str("\n<historico_recente>\n");
            for (i, h) in historico.iter().rev().take(5).enumerate() {
                output.push_str(&format!("  <execucao recente=\"{}\">{}</execucao>\n", i + 1, h));
            }
            output.push_str("</historico_recente>");
        }
        output
    }

    pub fn estimate_tokens(base: &PromptBase, usuario: &PromptUsuario) -> usize {
        let compiled = Self::compile(base, usuario);
        compiled.len() / 4
    }

    pub fn validate_context_size(base: &PromptBase, usuario: &PromptUsuario, max_tokens: usize) -> bool {
        Self::estimate_tokens(base, usuario) <= max_tokens
    }
}
