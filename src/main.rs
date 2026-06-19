mod client;
mod config;
mod models;
mod session;

use colored::Colorize;
use rustyline::{DefaultEditor, error::ReadlineError};
use client::GeminiClient;
use config::Config;
use session::Session;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cfg = Config::from_env()?;
    let client = GeminiClient::new(cfg.api_key.clone(), cfg.model.clone());
    let mut session = Session::new(&cfg.system_prompt);

    println!("{}", "━━━ Gemini Chat ━━━".cyan().bold());
    println!("{}", "Type 'exit' to quit, 'reset' to clear history.\n".dimmed());

    let mut rl = DefaultEditor::new()?;

    loop {
        let readline = rl.readline(&"You: ".green().bold().to_string());
        match readline {
            Ok(line) => {
                let input = line.trim().to_string();
                if input.is_empty() { continue; }

                rl.add_history_entry(&input)?;

                match input.as_str() {
                    "exit" | "quit" => {
                        println!("{}", "Goodbye!".yellow());
                        break;
                    }
                    "reset" => {
                        session = Session::new(&cfg.system_prompt);
                        println!("{}", "[Session cleared]".dimmed());
                        continue;
                    }
                    _ => {}
                }

                session.push_user(&input);
                session.trim_to(20); // keep last 20 turns

                print!("{}", "Gemini: ".purple().bold());

                match client.chat(&session).await {
                    Ok(reply) => {
                        println!("{reply}");
                        session.push_model(&reply);
                    }
                    Err(e) => {
                        eprintln!("{} {e}", "Error:".red().bold());
                        // Pop the failed user message to keep history clean
                        session.history.pop();
                    }
                }
            }
            Err(ReadlineError::Interrupted | ReadlineError::Eof) => {
                println!("{}", "Goodbye!".yellow());
                break;
            }
            Err(e) => {
                eprintln!("Readline error: {e}");
                break;
            }
        }
    }

    Ok(())
}