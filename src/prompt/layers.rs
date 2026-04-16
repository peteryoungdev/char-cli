use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptBase {
    pub tool_id: String,
    pub descricao: String,
    pub parametros: Vec<ParametroDescricao>,
    pub regras: Vec<String>,
    pub restricoes: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParametroDescricao {
    pub nome: String,
    pub tipo: String,
    pub obrigatorio: bool,
    pub descricao: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptUsuario {
    pub tool_id: String,
    pub versao: u32,
    pub preferencias: Vec<String>,
    pub padroes_aprendidos: Vec<String>,
    pub contexto_negocio: Option<String>,
    pub nome_usuario: Option<String>,
}

impl PromptBase {
    pub fn new(tool_id: &str, descricao: &str) -> Self {
        Self {
            tool_id: tool_id.to_string(),
            descricao: descricao.to_string(),
            parametros: Vec::new(),
            regras: Vec::new(),
            restricoes: Vec::new(),
        }
    }

    pub fn add_regra(&mut self, regra: &str) {
        self.regras.push(regra.to_string());
    }

    pub fn add_restricao(&mut self, restricao: &str) {
        self.restricoes.push(restricao.to_string());
    }

    pub fn add_parametro(&mut self, nome: &str, tipo: &str, obrigatorio: bool, descricao: &str) {
        self.parametros.push(ParametroDescricao {
            nome: nome.to_string(),
            tipo: tipo.to_string(),
            obrigatorio,
            descricao: descricao.to_string(),
        });
    }

    pub fn render(&self) -> String {
        let mut output = String::new();
        output.push_str(&format!("<prompt_base tool=\"{}\">\n", self.tool_id));
        output.push_str(&format!("  <descricao>{}</descricao>\n", self.descricao));

        if !self.parametros.is_empty() {
            output.push_str("  <parametros>\n");
            for p in &self.parametros {
                output.push_str(&format!(
                    "    <param nome=\"{}\" tipo=\"{}\" obrigatorio=\"{}\">{}</param>\n",
                    p.nome, p.tipo, p.obrigatorio, p.descricao
                ));
            }
            output.push_str("  </parametros>\n");
        }

        if !self.regras.is_empty() {
            output.push_str("  <regras>\n");
            for r in &self.regras {
                output.push_str(&format!("    <regra>{}</regra>\n", r));
            }
            output.push_str("  </regras>\n");
        }

        if !self.restricoes.is_empty() {
            output.push_str("  <restricoes>\n");
            for r in &self.restricoes {
                output.push_str(&format!("    <restricao>{}</restricao>\n", r));
            }
            output.push_str("  </restricoes>\n");
        }

        output.push_str("</prompt_base>");
        output
    }
}

impl PromptUsuario {
    pub fn new(tool_id: &str) -> Self {
        Self {
            tool_id: tool_id.to_string(),
            versao: 1,
            preferencias: Vec::new(),
            padroes_aprendidos: Vec::new(),
            contexto_negocio: None,
            nome_usuario: None,
        }
    }

    pub fn add_preferencia(&mut self, pref: &str) {
        if !self.preferencias.contains(&pref.to_string()) {
            self.preferencias.push(pref.to_string());
            self.versao += 1;
        }
    }

    pub fn add_padrao(&mut self, padrao: &str) {
        if !self.padroes_aprendidos.contains(&padrao.to_string()) {
            self.padroes_aprendidos.push(padrao.to_string());
            self.versao += 1;
        }
    }

    pub fn set_contexto(&mut self, contexto: &str) {
        self.contexto_negocio = Some(contexto.to_string());
        self.versao += 1;
    }

    pub fn set_nome(&mut self, nome: &str) {
        self.nome_usuario = Some(nome.to_string());
    }

    pub fn remove_preferencia(&mut self, index: usize) -> Option<String> {
        if index < self.preferencias.len() {
            self.versao += 1;
            Some(self.preferencias.remove(index))
        } else {
            None
        }
    }

    pub fn render(&self) -> String {
        let mut output = String::new();
        output.push_str(&format!(
            "<prompt_usuario tool=\"{}\" versao=\"{}\">\n",
            self.tool_id, self.versao
        ));

        if let Some(nome) = &self.nome_usuario {
            output.push_str(&format!("  <usuario>{}</usuario>\n", nome));
        }

        if let Some(ctx) = &self.contexto_negocio {
            output.push_str(&format!("  <contexto_negocio>{}</contexto_negocio>\n", ctx));
        }

        if !self.preferencias.is_empty() {
            output.push_str("  <preferencias_aprendidas>\n");
            for (i, p) in self.preferencias.iter().enumerate() {
                output.push_str(&format!("    <pref id=\"{}\">{}</pref>\n", i + 1, p));
            }
            output.push_str("  </preferencias_aprendidas>\n");
        }

        if !self.padroes_aprendidos.is_empty() {
            output.push_str("  <padroes_comportamentais>\n");
            for pa in &self.padroes_aprendidos {
                output.push_str(&format!("    <padrao>{}</padrao>\n", pa));
            }
            output.push_str("  </padroes_comportamentais>\n");
        }

        output.push_str("</prompt_usuario>");
        output
    }

    pub fn token_estimate(&self) -> usize {
        let rendered = self.render();
        rendered.len() / 4
    }
}
