/// MCP (Model Context Protocol) utilities shared across emitters.
use crate::domain::ToolPolicy;

/// Render a list of tool policies as an MCP-compatible JSON snippet.
pub fn render_mcp_tools(tools: &[ToolPolicy]) -> String {
    let mut lines = vec!["\"tools\": [".to_string()];
    for (i, tool) in tools.iter().enumerate() {
        let comma = if i < tools.len() - 1 { "," } else { "" };
        lines.push(format!(
            "  {{ \"name\": \"{}\", \"permission\": \"{:?}\", \"audit\": {} }}{comma}",
            tool.tool_name, tool.permission_level, tool.audit_required
        ));
    }
    lines.push("]".to_string());
    lines.join("\n")
}

/// Format tool policies as a human-readable permission matrix.
pub fn format_permission_matrix(tools: &[ToolPolicy]) -> String {
    let mut output = String::new();
    output.push_str("| Tool | Allowed | Permission | Audit Required |\n");
    output.push_str("|------|---------|------------|----------------|\n");
    for tool in tools {
        output.push_str(&format!(
            "| {} | {} | {:?} | {} |\n",
            tool.tool_name,
            if tool.allowed { "Yes" } else { "No" },
            tool.permission_level,
            if tool.audit_required { "Yes" } else { "No" }
        ));
    }
    output
}

/// Validate that tool policies conform to safe defaults.
/// Returns a list of warnings (empty if all policies are safe).
pub fn validate_safe_defaults(tools: &[ToolPolicy]) -> Vec<String> {
    let mut warnings = Vec::new();
    for tool in tools {
        let name_lower = tool.tool_name.to_lowercase();
        let is_shell = name_lower == "shell" || name_lower == "bash" || name_lower == "exec";
        let is_network = name_lower == "network"
            || name_lower == "http"
            || name_lower == "fetch"
            || name_lower == "request";
        let is_write =
            name_lower == "write" || name_lower == "file_write" || name_lower == "delete";

        if is_shell && tool.allowed && !tool.human_approval_required {
            warnings.push(format!(
                "Tool '{}' (shell-like) is allowed without human approval — recommend requiring approval",
                tool.tool_name
            ));
        }
        if is_network && tool.allowed && !tool.human_approval_required {
            warnings.push(format!(
                "Tool '{}' (network) is allowed without human approval — recommend requiring approval",
                tool.tool_name
            ));
        }
        if is_write && tool.allowed && !tool.audit_required {
            warnings.push(format!(
                "Tool '{}' (write) is allowed without audit — recommend enabling audit",
                tool.tool_name
            ));
        }
    }
    warnings
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{EntityId, PermissionLevel};

    fn make_tool(name: &str, allowed: bool, approval: bool, audit: bool) -> ToolPolicy {
        ToolPolicy {
            id: EntityId::new(),
            tool_name: name.to_string(),
            tool_kind: "utility".to_string(),
            allowed,
            permission_level: PermissionLevel::Write,
            scope: "test scope".to_string(),
            human_approval_required: approval,
            audit_required: audit,
            network_access: false,
            filesystem_access: true,
            rationale: "test".to_string(),
            denial_message: "denied".to_string(),
        }
    }

    #[test]
    fn test_validate_safe_defaults_warns_on_unrestricted_shell() {
        let tools = vec![make_tool("shell", true, false, false)];
        let w = validate_safe_defaults(&tools);
        assert_eq!(w.len(), 1);
        assert!(w[0].contains("shell"));
    }

    #[test]
    fn test_validate_safe_defaults_passes_for_restricted_shell() {
        let tools = vec![make_tool("shell", true, true, true)];
        let w = validate_safe_defaults(&tools);
        assert!(w.is_empty());
    }

    #[test]
    fn test_validate_safe_defaults_warns_on_write_no_audit() {
        let tools = vec![make_tool("write", true, false, false)];
        let w = validate_safe_defaults(&tools);
        assert_eq!(w.len(), 1);
        assert!(w[0].contains("write"));
    }
}
