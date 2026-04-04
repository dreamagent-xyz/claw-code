use anyhow::Result;
use dialoguer::{theme::ColorfulTheme, Input, Select, Password};
use console::style;

use crate::config::{Config, ApiKeys};

pub fn run_setup_wizard() -> Result<Config> {
    println!("\n{}", style("Welcome to Claw Code Setup!").bold().cyan());
    println!("{}", style("Let's configure your AI providers.").dim());
    println!();

    let providers = vec!["Anthropic Claude", "OpenAI", "Google Gemini", "Ollama (local)", "Groq"];
    let provider_idx = Select::with_theme(&ColorfulTheme::default())
        .with_prompt("Select your default AI provider")
        .items(&providers)
        .default(0)
        .interact()?;

    let provider_name = match provider_idx {
        0 => "anthropic",
        1 => "openai",
        2 => "gemini",
        3 => "ollama",
        4 => "groq",
        _ => "anthropic",
    };

    let mut api_keys = ApiKeys {
        anthropic: None,
        openai: None,
        gemini: None,
        groq: None,
    };

    if provider_idx != 3 {  // Not Ollama
        println!("\n{}", style("Enter your API keys (press Enter to skip):").bold());
        
        if provider_idx == 0 || prompt_yes_no("Configure Anthropic?")? {
            if let Ok(key) = Password::with_theme(&ColorfulTheme::default())
                .with_prompt("Anthropic API Key")
                .allow_empty_password(true)
                .interact()
            {
                if !key.is_empty() {
                    api_keys.anthropic = Some(key);
                }
            }
        }

        if provider_idx == 1 || prompt_yes_no("Configure OpenAI?")? {
            if let Ok(key) = Password::with_theme(&ColorfulTheme::default())
                .with_prompt("OpenAI API Key")
                .allow_empty_password(true)
                .interact()
            {
                if !key.is_empty() {
                    api_keys.openai = Some(key);
                }
            }
        }

        if provider_idx == 2 || prompt_yes_no("Configure Gemini?")? {
            if let Ok(key) = Password::with_theme(&ColorfulTheme::default())
                .with_prompt("Gemini API Key")
                .allow_empty_password(true)
                .interact()
            {
                if !key.is_empty() {
                    api_keys.gemini = Some(key);
                }
            }
        }

        if provider_idx == 4 || prompt_yes_no("Configure Groq?")? {
            if let Ok(key) = Password::with_theme(&ColorfulTheme::default())
                .with_prompt("Groq API Key")
                .allow_empty_password(true)
                .interact()
            {
                if !key.is_empty() {
                    api_keys.groq = Some(key);
                }
            }
        }
    }

    let model = Input::<String>::with_theme(&ColorfulTheme::default())
        .with_prompt("Default model name")
        .default(get_default_model(provider_name))
        .interact_text()?;

    let config = Config {
        default_provider: provider_name.to_string(),
        default_model: model,
        api_keys,
        preferences: Config::default().preferences,
    };

    config.save()?;

    println!("\n{}", style("✓ Configuration saved!").green().bold());
    println!("{}", style("Run 'claw' to start your AI agent.").dim());

    Ok(config)
}

fn prompt_yes_no(prompt: &str) -> Result<bool> {
    let selection = Select::with_theme(&ColorfulTheme::default())
        .with_prompt(prompt)
        .items(&["No", "Yes"])
        .default(0)
        .interact()?;
    Ok(selection == 1)
}

fn get_default_model(provider: &str) -> String {
    match provider {
        "anthropic" => "claude-3-5-sonnet-20241022".to_string(),
        "openai" => "gpt-4o".to_string(),
        "gemini" => "gemini-2.0-flash-exp".to_string(),
        "ollama" => "llama3".to_string(),
        "groq" => "llama-3.1-70b-versatile".to_string(),
        _ => "claude-3-5-sonnet-20241022".to_string(),
    }
}
