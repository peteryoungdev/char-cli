use super::arena::GraphArena;
use super::node::{NodeIndex, NodeKind};

pub fn collect_subtree_ids(arena: &GraphArena, root: NodeIndex) -> Vec<NodeIndex> {
    let mut result = vec![root];
    if let Some(node) = arena.get(root) {
        for &child in &node.children.clone() {
            result.extend(collect_subtree_ids(arena, child));
        }
    }
    result
}

pub fn print_tree(arena: &GraphArena, index: NodeIndex, depth: usize) {
    let indent = "  ".repeat(depth);
    if let Some(node) = arena.get(index) {
        let kind_tag = match node.kind {
            NodeKind::Root => "[ROOT]",
            NodeKind::Tool => "[TOOL]",
            NodeKind::PromptBase => "[BASE]",
            NodeKind::PromptUsuario => "[USER]",
            NodeKind::Historico => "[HIST]",
            NodeKind::Uso => "[USO]",
            NodeKind::Metricas => "[METRICS]",
        };
        println!("{}{} {} ({})", indent, kind_tag, node.label, node.id);
        for &child in &node.children.clone() {
            print_tree(arena, child, depth + 1);
        }
    }
}

pub fn find_tool_prompt_base(arena: &GraphArena, tool_id: &str) -> Option<NodeIndex> {
    let id = format!("{}_prompt_base", tool_id);
    arena.find_index_by_id(&id)
}

pub fn find_tool_prompt_usuario(arena: &GraphArena, tool_id: &str) -> Option<NodeIndex> {
    let id = format!("{}_prompt_usuario", tool_id);
    arena.find_index_by_id(&id)
}

pub fn find_tool_historico(arena: &GraphArena, tool_id: &str) -> Option<NodeIndex> {
    let id = format!("{}_historico", tool_id);
    arena.find_index_by_id(&id)
}

pub fn find_tool_metricas(arena: &GraphArena, tool_id: &str) -> Option<NodeIndex> {
    let id = format!("{}_metricas", tool_id);
    arena.find_index_by_id(&id)
}
