use anyhow::Result;
use std::process::Command;

use crate::tool::{Tool, ToolResult};

pub struct ShellTool;

impl Tool for ShellTool {
    fn name(&self) -> &str {
        "shell"
    }

    fn description(&self) -> &str {
        "Execute shell commands"
    }

    fn requires_approval(&self) -> bool {
        true
    }

    fn execute(&self, input: &str) -> Result<ToolResult> {
        let output = if cfg!(target_os = "windows") {
            Command::new("cmd").args(["/C", input]).output()
        } else {
            Command::new("sh").args(["-c", input]).output()
        };

        match output {
            Ok(output) => {
                let stdout = String::from_utf8_lossy(&output.stdout).to_string();
                let stderr = String::from_utf8_lossy(&output.stderr).to_string();
                let combined = format!("{}{}", stdout, stderr);

                Ok(ToolResult {
                    success: output.status.success(),
                    output: combined,
                    error: if output.status.success() {
                        None
                    } else {
                        Some(stderr)
                    },
                })
            }
            Err(e) => Ok(ToolResult {
                success: false,
                output: String::new(),
                error: Some(e.to_string()),
            }),
        }
    }
}
