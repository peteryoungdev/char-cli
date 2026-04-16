mod commands;
mod graph;
mod prompt;
mod seed;
mod state;

use clap::{Parser, Subcommand};
use colored::Colorize;

use state::AppState;

#[derive(Parser)]
#[command(
    name = "char",
    about = "CHAR CLI - Cognitive Hyper-Adaptive Runtime",
    long_about = "Sistema CLI com prompts evolutivos, grafo de memoria local e autoaperfeicoamento continuo baseado na arquitetura GT-Memory.",
    version
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,

    #[arg(long, short, global = true, action = clap::ArgAction::Count)]
    verbose: u8,
}

#[derive(Subcommand)]
enum Commands {
    /// Registrar nova ferramenta no grafo de memoria
    Register {
        #[arg(long)]
        tool: String,
        #[arg(long)]
        descricao: String,
    },

    /// Importar todos os 200 geradores do catalogo
    Import,

    /// Buscar ferramentas por nome, descricao ou dependencia
    Search {
        #[arg(long)]
        query: Option<String>,
        #[arg(long)]
        categoria: Option<String>,
    },

    /// Configurar propriedades de uma ferramenta (intervencao humana explicita)
    Configure {
        #[arg(long)]
        tool: String,
        #[arg(long)]
        key: String,
        #[arg(long)]
        value: String,
    },

    /// Consolidar aprendizado no prompt_usuario
    Learn {
        #[arg(long)]
        tool: String,
        #[arg(long)]
        insight: Option<String>,
        #[arg(long)]
        from_interaction: Option<String>,
    },

    /// Exibir o prompt compilado (prompt_base + prompt_usuario)
    Prompt {
        #[arg(long)]
        tool: String,
    },

    /// Resetar componentes de uma ferramenta (usuario, historico, metricas, tudo)
    Reset {
        #[arg(long)]
        tool: String,
        #[arg(long, default_value = "usuario")]
        scope: String,
    },

    /// Exibir estatisticas e metricas de uma ferramenta
    Stats {
        #[arg(long)]
        tool: String,
    },

    /// Listar todas as ferramentas registradas
    List,

    /// Listar categorias disponiveis
    Categorias,

    /// Exibir o grafo-arvore completo
    Tree,

    /// Registrar uma execucao de ferramenta
    Record {
        #[arg(long)]
        tool: String,
        #[arg(long)]
        descricao: String,
        #[arg(long, action = clap::ArgAction::Set)]
        aprovado: bool,
    },
}

fn main() {
    let cli = Cli::parse();

    if cli.verbose > 0 {
        let filter = match cli.verbose {
            1 => "char_cli=info",
            2 => "char_cli=debug",
            _ => "char_cli=trace",
        };
        tracing_subscriber::fmt()
            .with_env_filter(filter)
            .init();
    }

    let mut state = match AppState::load_or_create() {
        Ok(s) => s,
        Err(e) => {
            eprintln!("{} Falha ao carregar estado: {}", "[ERRO]".bright_red(), e);
            std::process::exit(1);
        }
    };

    let result = match cli.command {
        Commands::Register { tool, descricao } => {
            commands::register::execute(&mut state, &tool, &descricao)
        }
        Commands::Import => {
            commands::import::execute(&mut state)
        }
        Commands::Search { query, categoria } => {
            commands::search::execute(&state, query.as_deref(), categoria.as_deref())
        }
        Commands::Configure { tool, key, value } => {
            commands::configure::execute(&mut state, &tool, &key, &value)
        }
        Commands::Learn { tool, insight, from_interaction } => {
            commands::learn::execute(
                &mut state,
                &tool,
                insight.as_deref(),
                from_interaction.as_deref(),
            )
        }
        Commands::Prompt { tool } => {
            commands::prompt::execute(&state, &tool)
        }
        Commands::Reset { tool, scope } => {
            commands::reset::execute(&mut state, &tool, &scope)
        }
        Commands::Stats { tool } => {
            commands::stats::execute(&state, &tool)
        }
        Commands::List => {
            execute_list(&state)
        }
        Commands::Categorias => {
            execute_categorias()
        }
        Commands::Tree => {
            execute_tree(&state)
        }
        Commands::Record { tool, descricao, aprovado } => {
            execute_record(&mut state, &tool, &descricao, aprovado)
        }
    };

    if let Err(e) = result {
        eprintln!("{} {}", "[ERRO]".bright_red(), e);
        std::process::exit(1);
    }
}

fn execute_list(state: &AppState) -> anyhow::Result<()> {
    let tools = state.graph.get_tools();

    if tools.is_empty() {
        println!("{} Nenhuma ferramenta registrada. Use 'char import' para carregar o catalogo.", "[INFO]".bright_cyan());
        return Ok(());
    }

    println!("{}", "=".repeat(60).bright_black());
    println!("{} Ferramentas Registradas", "[CHAR]".bright_cyan());
    println!("{}", "=".repeat(60).bright_black());

    for tool in &tools {
        let has_data = state.tools.contains_key(&tool.id);
        let status = if has_data { "ativo".bright_green() } else { "sem dados".bright_yellow() };
        println!("  {} {} [{}]", "->".bright_cyan(), tool.label.bright_white(), status);
    }

    println!("{}", "=".repeat(60).bright_black());
    println!("  Total: {} ferramentas", tools.len());
    Ok(())
}

fn execute_categorias() -> anyhow::Result<()> {
    let labels = [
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

    println!("{}", "=".repeat(50).bright_black());
    println!("{} Categorias Disponiveis", "[CHAR]".bright_cyan());
    println!("{}", "=".repeat(50).bright_black());

    for (key, label) in &labels {
        println!("  {} {} (--categoria \"{}\")", "->".bright_cyan(), label.bright_white(), key);
    }

    println!("{}", "=".repeat(50).bright_black());
    println!("  Uso: char search --categoria \"planilhas_dados\"");
    println!("  Uso: char search --query \"pdf\" --categoria \"financeiro_legal\"");
    Ok(())
}

fn execute_tree(state: &AppState) -> anyhow::Result<()> {
    println!("{}", "=".repeat(50).bright_black());
    println!("{} Grafo-Arvore de Memoria", "[CHAR]".bright_cyan());
    println!("{}", "=".repeat(50).bright_black());

    if let Some(root) = state.graph.root_index() {
        graph::traversal::print_tree(&state.graph, root, 0);
    }

    println!("{}", "=".repeat(50).bright_black());
    println!("  Total: {} nos", state.graph.node_count());
    Ok(())
}

fn execute_record(state: &mut AppState, tool: &str, descricao: &str, aprovado: bool) -> anyhow::Result<()> {
    let _ = state.get_tool_data(tool)?;
    state.graph.record_usage(tool, descricao, aprovado)?;
    state.save()?;

    let status = if aprovado {
        "aprovado".bright_green()
    } else {
        "rejeitado".bright_red()
    };

    println!(
        "{} Execucao registrada para '{}': {} [{}]",
        "[RECORD]".bright_blue(), tool, descricao, status
    );
    Ok(())
}
