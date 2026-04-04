mod repl;
mod commands;
mod ui;

use anyhow::Result;
use clap::{Parser, Subcommand};
use tracing_subscriber;

use claw_config::{Config, run_setup_wizard};
use repl::Repl;

#[derive(Parser)]
#[command(name = "claw")]
#[command(author = "Claw Code Contributors")]
#[command(version = "1.0.0")]
#[command(about = "AI-powered CLI agent - 1000x better than the rest", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,

    /// Enable verbose logging
    #[arg(short, long)]
    verbose: bool,

    /// Specify a different config file
    #[arg(short, long)]
    config: Option<String>,
}

#[derive(Subcommand)]
enum Commands {
    /// Run the interactive REPL
    Chat {
        /// Initial message to send
        #[arg(short, long)]
        message: Option<String>,
    },
    /// Run setup wizard
    Setup,
    /// Show current configuration
    Config,
    /// List available models
    Models,
    /// Execute a single command and exit
    Run {
        /// The command to execute
        prompt: String,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();

    // Initialize logging
    if cli.verbose {
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::DEBUG)
            .init();
    } else {
        tracing_subscriber::fmt()
            .with_max_level(tracing::Level::WARN)
            .init();
    }

    // Load or create config
    let mut config = Config::load().unwrap_or_else(|_| Config::default());
    config.load_with_env();

    // Check if any API keys are configured
    let has_keys = config.api_keys.anthropic.is_some()
        || config.api_keys.openai.is_some()
        || config.api_keys.gemini.is_some()
        || config.api_keys.groq.is_some();

    if !has_keys && cli.command.is_none() {
        println!("No API keys configured. Running setup wizard...");
        config = run_setup_wizard()?;
    }

    match cli.command {
        Some(Commands::Setup) => {
            run_setup_wizard()?;
        }
        Some(Commands::Config) => {
            println!("Current configuration:");
            println!("Provider: {}", config.default_provider);
            println!("Model: {}", config.default_model);
            println!("API Keys configured:");
            if config.api_keys.anthropic.is_some() {
                println!("  - Anthropic: ✓");
            }
            if config.api_keys.openai.is_some() {
                println!("  - OpenAI: ✓");
            }
            if config.api_keys.gemini.is_some() {
                println!("  - Gemini: ✓");
            }
            if config.api_keys.groq.is_some() {
                println!("  - Groq: ✓");
            }
        }
        Some(Commands::Models) => {
            println!("Available models:");
            println!("\nAnthropic Claude:");
            println!("  - claude-3-5-sonnet-20241022");
            println!("  - claude-3-opus-20240229");
            println!("  - claude-3-haiku-20240307");
            println!("\nOpenAI:");
            println!("  - gpt-4o");
            println!("  - gpt-4-turbo");
            println!("  - gpt-3.5-turbo");
            println!("\nGoogle Gemini:");
            println!("  - gemini-2.0-flash-exp");
            println!("  - gemini-pro");
            println!("\nOllama (local):");
            println!("  - llama3");
            println!("  - mistral");
            println!("  - codellama");
            println!("\nGroq:");
            println!("  - llama-3.1-70b-versatile");
            println!("  - mixtral-8x7b-32768");
        }
        Some(Commands::Run { prompt }) => {
            let mut repl = Repl::new(config)?;
            repl.execute_once(&prompt).await?;
        }
        Some(Commands::Chat { message }) => {
            let mut repl = Repl::new(config)?;
            if let Some(msg) = message {
                repl.execute_once(&msg).await?;
            } else {
                repl.run().await?;
            }
        }
        None => {
            let mut repl = Repl::new(config)?;
            repl.run().await?;
        }
    }

    Ok(())
}
