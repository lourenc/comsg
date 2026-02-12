mod api;
mod diff;
mod prompt;

use clap::Parser;
use std::process;

#[derive(Parser)]
#[command(name = "comsg", about = "Generate commit messages from git diffs using AI")]
struct Cli {
    /// AI provider (auto-detected from available API key if not set)
    #[arg(short, long)]
    provider: Option<String>,

    /// Model override (defaults: gpt-4o for openai, claude-sonnet-4-20250514 for anthropic)
    #[arg(short, long)]
    model: Option<String>,

    /// Number of suggestions
    #[arg(short, long, default_value_t = 1)]
    number: u8,

    /// OpenAI API key
    #[arg(long, env = "OPENAI_API_KEY")]
    openai_api_key: Option<String>,

    /// Anthropic API key
    #[arg(long, env = "ANTHROPIC_API_KEY")]
    anthropic_api_key: Option<String>,
}

fn main() {
    let cli = Cli::parse();

    let provider = cli.provider.unwrap_or_else(|| {
        if cli.openai_api_key.is_some() {
            "openai".to_string()
        } else if cli.anthropic_api_key.is_some() {
            "anthropic".to_string()
        } else {
            eprintln!("error: no API key found (set OPENAI_API_KEY or ANTHROPIC_API_KEY)");
            process::exit(1);
        }
    });

    let (key, model, provider) = match provider.as_str() {
        "openai" => {
            let key = cli.openai_api_key.unwrap_or_else(|| {
                eprintln!("error: OPENAI_API_KEY not set");
                process::exit(1);
            });
            let model = cli.model.unwrap_or_else(|| "gpt-4o".to_string());
            (key, model, "openai")
        }
        "anthropic" => {
            let key = cli.anthropic_api_key.unwrap_or_else(|| {
                eprintln!("error: ANTHROPIC_API_KEY not set");
                process::exit(1);
            });
            let model = cli
                .model
                .unwrap_or_else(|| "claude-sonnet-4-20250514".to_string());
            (key, model, "anthropic")
        }
        other => {
            eprintln!("error: unknown provider '{other}' (use 'openai' or 'anthropic')");
            process::exit(1);
        }
    };

    let raw_diff = diff::get_diff();
    let diff = diff::filter(&raw_diff);
    if diff.trim().is_empty() {
        eprintln!("error: no diff found (stage changes with git add or pipe a diff)");
        process::exit(1);
    }

    let (system, user) = prompt::build(&diff, cli.number);

    let suggestions = match provider {
        "openai" => api::openai::complete(&key, &model, &system, &user, cli.number),
        "anthropic" => api::anthropic::complete(&key, &model, &system, &user, cli.number),
        _ => unreachable!(),
    };

    match suggestions {
        Ok(msgs) => {
            if cli.number == 1 {
                println!("{}", msgs.first().unwrap_or(&String::new()));
            } else {
                for (i, msg) in msgs.iter().enumerate() {
                    println!("{}. {msg}", i + 1);
                }
            }
        }
        Err(e) => {
            eprintln!("error: {e}");
            process::exit(1);
        }
    }
}
