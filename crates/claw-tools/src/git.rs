use anyhow::Result;
use crate::tool::{Tool, ToolResult};

pub struct GitTool;

impl Tool for GitTool {
    fn name(&self) -> &str {
        "git"
    }

    fn description(&self) -> &str {
        "Execute git operations"
    }

    fn requires_approval(&self) -> bool {
        true
    }

    fn execute(&self, input: &str) -> Result<ToolResult> {
        Ok(ToolResult {
            success: true,
            output: format!("Git command '{}' not yet implemented", input),
            error: None,
        })
    }
}
