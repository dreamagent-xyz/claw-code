use anyhow::Result;
use crate::tool::{Tool, ToolResult};

pub struct CodeExecTool;

impl Tool for CodeExecTool {
    fn name(&self) -> &str {
        "code_exec"
    }

    fn description(&self) -> &str {
        "Execute code in sandboxed environment"
    }

    fn requires_approval(&self) -> bool {
        true
    }

    fn execute(&self, input: &str) -> Result<ToolResult> {
        Ok(ToolResult {
            success: true,
            output: format!("Code execution for '{}' not yet implemented", input),
            error: None,
        })
    }
}
