use anyhow::Result;
use std::fs;
use std::path::Path;

use crate::tool::{Tool, ToolResult};

pub struct FileReadTool;

impl Tool for FileReadTool {
    fn name(&self) -> &str {
        "file_read"
    }

    fn description(&self) -> &str {
        "Read contents of a file"
    }

    fn requires_approval(&self) -> bool {
        false
    }

    fn execute(&self, input: &str) -> Result<ToolResult> {
        match fs::read_to_string(input) {
            Ok(content) => Ok(ToolResult {
                success: true,
                output: content,
                error: None,
            }),
            Err(e) => Ok(ToolResult {
                success: false,
                output: String::new(),
                error: Some(e.to_string()),
            }),
        }
    }
}

pub struct FileWriteTool;

impl Tool for FileWriteTool {
    fn name(&self) -> &str {
        "file_write"
    }

    fn description(&self) -> &str {
        "Write content to a file"
    }

    fn requires_approval(&self) -> bool {
        true
    }

    fn execute(&self, input: &str) -> Result<ToolResult> {
        let parts: Vec<&str> = input.splitn(2, '|').collect();
        if parts.len() != 2 {
            return Ok(ToolResult {
                success: false,
                output: String::new(),
                error: Some("Invalid input format. Expected: path|content".to_string()),
            });
        }

        match fs::write(parts[0], parts[1]) {
            Ok(_) => Ok(ToolResult {
                success: true,
                output: format!("Successfully wrote to {}", parts[0]),
                error: None,
            }),
            Err(e) => Ok(ToolResult {
                success: false,
                output: String::new(),
                error: Some(e.to_string()),
            }),
        }
    }
}

pub struct FileEditTool;

impl Tool for FileEditTool {
    fn name(&self) -> &str {
        "file_edit"
    }

    fn description(&self) -> &str {
        "Edit a file with diff display"
    }

    fn requires_approval(&self) -> bool {
        true
    }

    fn execute(&self, input: &str) -> Result<ToolResult> {
        // Simplified implementation
        Ok(ToolResult {
            success: true,
            output: "File edit would happen here".to_string(),
            error: None,
        })
    }
}
