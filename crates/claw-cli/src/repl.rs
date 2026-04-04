use anyhow::Result;
use colored::Colorize;
use std::io::{self, Write};

use claw_config::Config;
use claw_core::{SessionManager, Memory};
use claw_providers::{create_provider, ProviderType, ChatRequest, Message, MessageRole};
use claw_tools::{ToolRegistry, Tool};
use claw_tools::file::{FileReadTool, FileWriteTool, FileEditTool};
use claw_tools::shell::ShellTool;
use claw_tools::web::WebSearchTool;
use claw_tools::git::GitTool;
use claw_tools::code::CodeExecTool;

pub struct Repl {
    config: Config,
    session_manager: SessionManager,
    memory: Memory,
    tool_registry: ToolRegistry,
}

impl Repl {
    pub fn new(config: Config) -> Result<Self> {
        let mut tool_registry = ToolRegistry::new();
        tool_registry.register(Box::new(FileReadTool));
        tool_registry.register(Box::new(FileWriteTool));
        tool_registry.register(Box::new(FileEditTool));
        tool_registry.register(Box::new(ShellTool));
        tool_registry.register(Box::new(WebSearchTool));
        tool_registry.register(Box::new(GitTool));
        tool_registry.register(Box::new(CodeExecTool));

        Ok(Self {
            config,
            session_manager: SessionManager::new(),
            memory: Memory::new(),
            tool_registry,
        })
    }

    pub async fn run(&mut self) -> Result<()> {
        self.print_welcome();
        self.session_manager.start_session();

        loop {
            print!("\n{} ", "▶".cyan().bold());
            io::stdout().flush()?;

            let mut input = String::new();
            io::stdin().read_line(&mut input)?;
            let input = input.trim();

            if input.is_empty() {
                continue;
            }

            if input.starts_with('/') {
                if self.handle_command(input).await? {
                    break;
                }
                continue;
            }

            self.execute_once(input).await?;
        }

        Ok(())
    }

    pub async fn execute_once(&mut self, prompt: &str) -> Result<()> {
        let provider_type = match self.config.default_provider.as_str() {
            "anthropic" => ProviderType::Anthropic,
            "openai" => ProviderType::OpenAI,
            "gemini" => ProviderType::Gemini,
            "ollama" => ProviderType::Ollama,
            "groq" => ProviderType::Groq,
            _ => ProviderType::Anthropic,
        };

        let api_key = match provider_type {
            ProviderType::Anthropic => self.config.api_keys.anthropic.clone().unwrap_or_default(),
            ProviderType::OpenAI => self.config.api_keys.openai.clone().unwrap_or_default(),
            ProviderType::Gemini => self.config.api_keys.gemini.clone().unwrap_or_default(),
            ProviderType::Groq => self.config.api_keys.groq.clone().unwrap_or_default(),
            ProviderType::Ollama => String::new(),
        };

        if api_key.is_empty() && !matches!(provider_type, ProviderType::Ollama) {
            println!("{}", "Error: No API key configured for selected provider".red());
            return Ok(());
        }

        let provider = create_provider(provider_type, api_key);

        let messages = vec![Message {
            role: MessageRole::User,
            content: prompt.to_string(),
        }];

        let request = ChatRequest {
            model: self.config.default_model.clone(),
            messages,
            temperature: Some(0.7),
            max_tokens: Some(4096),
            stream: false,
        };

        println!("\n{}", "Thinking...".dimmed());

        match provider.chat(request).await {
            Ok(response) => {
                println!("\n{}", response.content);
                if let Some(usage) = response.usage {
                    println!(
                        "\n{} {} in, {} out",
                        "ℹ".blue(),
                        usage.input_tokens.to_string().dimmed(),
                        usage.output_tokens.to_string().dimmed()
                    );
                }
            }
            Err(e) => {
                println!("{} {}", "✗".red(), format!("Error: {}", e).red());
            }
        }

        Ok(())
    }

    async fn handle_command(&mut self, command: &str) -> Result<bool> {
        let parts: Vec<&str> = command.split_whitespace().collect();
        if parts.is_empty() {
            return Ok(false);
        }

        match parts[0] {
            "/exit" | "/quit" | "/q" => {
                println!("Goodbye!");
                return Ok(true);
            }
            "/clear" => {
                print!("\x1B[2J\x1B[1;1H");
                io::stdout().flush()?;
            }
            "/help" => {
                self.print_help();
            }
            "/tools" => {
                println!("\nAvailable tools:");
                for tool in self.tool_registry.list_tools() {
                    println!("  - {}", tool);
                }
            }
            "/memory" => {
                println!("\nMemory facts:");
                for (key, value) in self.memory.list_facts() {
                    println!("  {} = {}", key.cyan(), value);
                }
            }
            "/model" => {
                if parts.len() > 1 {
                    self.config.default_model = parts[1].to_string();
                    println!("Model set to: {}", parts[1]);
                } else {
                    println!("Current model: {}", self.config.default_model);
                }
            }
            "/provider" => {
                if parts.len() > 1 {
                    self.config.default_provider = parts[1].to_string();
                    println!("Provider set to: {}", parts[1]);
                } else {
                    println!("Current provider: {}", self.config.default_provider);
                }
            }
            _ => {
                println!("Unknown command: {}", parts[0]);
                println!("Type /help for available commands");
            }
        }

        Ok(false)
    }

    fn print_welcome(&self) {
        println!("{}", "=".repeat(60).cyan());
        println!(
            "{}",
            "  CLAW CODE - AI Agent CLI".bold().cyan()
        );
        println!(
            "{}",
            "  1000x Better, Faster, Easier".dimmed()
        );
        println!("{}", "=".repeat(60).cyan());
        println!(
            "\nProvider: {} | Model: {}",
            self.config.default_provider.green(),
            self.config.default_model.green()
        );
        println!("Type /help for commands | /exit to quit\n");
    }

    fn print_help(&self) {
        println!("\nAvailable commands:");
        println!("  /help              - Show this help message");
        println!("  /exit, /quit, /q   - Exit the REPL");
        println!("  /clear             - Clear the screen");
        println!("  /tools             - List available tools");
        println!("  /memory            - Show memory facts");
        println!("  /model [name]      - View or change model");
        println!("  /provider [name]   - View or change provider");
        println!("\nJust type your message to chat with the AI!");
    }
}
