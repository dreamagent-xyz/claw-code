use anyhow::Result;
use std::process::Command;

pub struct Sandbox;

impl Sandbox {
    pub fn new() -> Self {
        Self
    }

    pub fn execute_python(&self, code: &str) -> Result<String> {
        let output = Command::new("python3")
            .arg("-c")
            .arg(code)
            .output()?;

        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }

    pub fn execute_javascript(&self, code: &str) -> Result<String> {
        let output = Command::new("node")
            .arg("-e")
            .arg(code)
            .output()?;

        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }
}

impl Default for Sandbox {
    fn default() -> Self {
        Self::new()
    }
}
