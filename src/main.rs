use anyhow::{anyhow, Result};
use clap::{Parser, Subcommand, ValueEnum};
use reqwest::Client;
use serde_json::Value;

#[derive(Parser)]
#[command(name = "rust-sentry-events-analyzer")]
#[command(about = "Query Sentry issues, events, and Discover", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
    #[arg(long)]
    token: Option<String>,
    #[arg(long, value_enum, default_value_t = Format::Text)]
    format: Format,
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, ValueEnum)]
enum Format { Text, Json }

#[derive(Subcommand)]
enum Commands {
    Issues { #[arg(long)] org: String, #[arg(long)] project: String, #[arg(long)] query: Option<String>, #[arg(long, default_value_t=false)] json: bool },
    Events { #[arg(long)] org: String, #[arg(long)] project: String, #[arg(long)] query: Option<String>, #[arg(long, default_value_t=false)] json: bool },
    Discover { #[arg(long)] org: String, #[arg(long)] query: String, #[arg(long, default_value_t=false)] json: bool },
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let token = cli.token.or_else(|| std::env::var("SENTRY_TOKEN").ok()).ok_or_else(|| anyhow!("token required via --token or SENTRY_TOKEN"))?;
    let client = Client::builder().build()?;
    match cli.command {
        Commands::Issues { org, project, query, json } => {
            let jsonl = matches!(cli.format, Format::Json) || json;
            issues(&client, &token, &org, &project, query.as_deref(), jsonl).await?
        }
        Commands::Events { org, project, query, json } => {
            let jsonl = matches!(cli.format, Format::Json) || json;
            events(&client, &token, &org, &project, query.as_deref(), jsonl).await?
        }
        Commands::Discover { org, query, json } => {
            let jsonl = matches!(cli.format, Format::Json) || json;
            discover(&client, &token, &org, &query, jsonl).await?
        }
    }
    Ok(())
}

async fn issues(client: &Client, token: &str, org: &str, project: &str, query: Option<&str>, jsonl: bool) -> Result<()> {
    let mut url = format!("https://sentry.io/api/0/projects/{}/{}/issues/", org, project);
    if let Some(q) = query { url.push_str(&format!("?query={}", urlencoding::encode(q))); }
    let mut next: Option<String> = None;
    loop {
        let mut req = client.get(&url).bearer_auth(token);
        if let Some(n) = next.take() { req = req.header("Link", n); }
        let res = req.send().await?;
        let val: Value = res.json().await?;
        if let Some(arr) = val.as_array() { for it in arr { if jsonl { println!("{}", it); } else { let id = it.get("id").and_then(|x| x.as_str()).unwrap_or(""); let t = it.get("title").and_then(|x| x.as_str()).unwrap_or(""); println!("{}\t{}", id, t); } } }
        break;
    }
    Ok(())
}

async fn events(client: &Client, token: &str, org: &str, project: &str, query: Option<&str>, jsonl: bool) -> Result<()> {
    let mut url = format!("https://sentry.io/api/0/projects/{}/{}/events/", org, project);
    if let Some(q) = query { url.push_str(&format!("?query={}", urlencoding::encode(q))); }
    let res = client.get(&url).bearer_auth(token).send().await?;
    let val: Value = res.json().await?;
    if let Some(arr) = val.as_array() { for it in arr { if jsonl { println!("{}", it); } else { let id = it.get("eventID").and_then(|x| x.as_str()).unwrap_or(""); let m = it.get("message").and_then(|x| x.as_str()).unwrap_or(""); println!("{}\t{}", id, m.replace('\n',' ')); } } }
    Ok(())
}

async fn discover(client: &Client, token: &str, org: &str, query: &str, jsonl: bool) -> Result<()> {
    let url = format!("https://sentry.io/api/0/organizations/{}/events/?query={}", org, urlencoding::encode(query));
    let res = client.get(&url).bearer_auth(token).send().await?;
    let val: Value = res.json().await?;
    if jsonl { println!("{}", val); } else { println!("{}", val); }
    Ok(())
}
