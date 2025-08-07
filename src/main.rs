use clap::{Parser, Subcommand};
use serde::Serialize;

fn main() {
    if let Err(err) = try_main() {
        send(MessageKind::Error, &format!("{err}"));
    }
}

fn try_main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::try_parse()?;

    match args.command {
        Commands::Compose(compose_args) => match compose_args.command {
            ComposeCommand::Up { service: _ } => {
                send(MessageKind::Debug, "Receive a up command");
                send(MessageKind::SetEnv, "URL=https://awesomecloud.com/db:1234")
            }
            ComposeCommand::Down { service: _ } => {
                send(MessageKind::Debug, "Receive a down command");
            }
            ComposeCommand::Metadata => {
                let log_json = Metadata {
                    description: String::from("Simple docker plugin"),
                    up: CommandMetadata {
                        parameters: Vec::new(),
                    },
                    down: CommandMetadata {
                        parameters: Vec::new(),
                    },
                };
                println!("{}", serde_json::to_string(&log_json)?);
            }
        },
    }

    Ok(())
}

#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Args {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Compose tool CLI
    Compose(ComposeArgs),
}

#[derive(Parser, Debug)]
struct ComposeArgs {
    /// Project name
    #[arg(long)]
    project_name: Option<String>,

    #[command(subcommand)]
    command: ComposeCommand,
}

#[derive(Subcommand, Debug)]
enum ComposeCommand {
    /// Start up services
    Up {
        service: String,
    },
    Down {
        service: String,
    },
    Metadata,
}

#[derive(Serialize)]
struct Metadata {
    description: String,
    up: CommandMetadata,
    down: CommandMetadata,
}

#[derive(Serialize)]
struct CommandMetadata {
    parameters: Vec<Parameter>,
}

#[derive(Serialize)]
struct Parameter {
    name: String,
    description: String,
    required: bool,
    #[serde(rename = "type")]
    ty: String,
}

#[derive(Serialize)]
struct Message {
    #[serde(rename = "type")]
    ty: MessageKind,
    message: String,
}

#[derive(Serialize)]
#[serde(rename_all = "lowercase")]
enum MessageKind {
    Info,
    Error,
    /// Logged to stdout and only if `docker compose --verbose` is used.
    Debug,
    SetEnv,
}

fn send(kind: MessageKind, message: &str) {
    println!(
        "{}",
        serde_json::to_string(&Message {
            ty: kind,
            message: message.into()
        })
        .unwrap()
    )
}
