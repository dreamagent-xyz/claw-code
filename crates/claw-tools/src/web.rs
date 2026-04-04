use anyhow::Result;
use crate::tool::{Tool, ToolResult};

pub struct WebSearchTool;

impl Tool for WebSearchTool {
    fn name(&self) -> &str {
        "web_search"
    }

    fn description(&self) -> &str {
        "Search the web for information"
    }

    fn requires_approval(&self) -> bool {
        false
    }

    fn execute(&self, input: &str) -> Result<ToolResult> {
        Ok(ToolResult {
            success: true,
            output: format!("Web search for '{}' not yet implemented", input),
            error: None,
        })
    }
}
