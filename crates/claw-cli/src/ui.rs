// UI components and rendering
use colored::Colorize;

pub struct UI;

impl UI {
    pub fn render_header() {
        println!("{}", "CLAW CODE".bold().cyan());
    }

    pub fn render_thinking() {
        println!("{}", "Thinking...".dimmed());
    }

    pub fn render_error(message: &str) {
        println!("{} {}", "✗".red(), message.red());
    }

    pub fn render_success(message: &str) {
        println!("{} {}", "✓".green(), message.green());
    }
}
