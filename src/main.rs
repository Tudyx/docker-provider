use std::net::Ipv4Addr;

use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use xshell::{Shell, cmd};

fn main() {
    if let Err(err) = try_main() {
        send(MessageKind::Error, format!("{err}"));
    }
}

fn try_main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::try_parse()?;
    let sh = Shell::new()?;

    match args.command {
        Commands::Compose(compose_args) => match compose_args.command {
            ComposeCommand::Up { service: _ } => {
                send(
                    MessageKind::Debug,
                    format!("project name {:?}", compose_args.project_name),
                );
                send(MessageKind::Debug, "Receive a up command");
                // TODO: get it from parameter
                let network = "docker-provider_network-b";
                let router = "docker-provider-my-router-1";

                let service = cmd!(sh, "docker container inspect {router}").read()?;

                let mut service: Vec<Value> = serde_json::from_str(&service)?;

                let network_info = service
                    .first_mut()
                    .ok_or("container info must be an array")?
                    .pointer_mut(&format!("/NetworkSettings/Networks/{network}"))
                    .ok_or_else(|| format!("not network {network} found for service {router}"))?;
                // dbg!(&network_info);
                // let Network {
                //     gateway,
                //     ip_addr,
                //     ip_prefix_len,
                // } = serde_json::from_value(network_info.take())?;
                // dbg!(network_info);

                // TODO get the interface name that correspond to the network, I can do something like ip --json a

                // let ip_infos = cmd!(sh, "docker exec {router} ip --json a").read()?;
                // let ip_infos: Vec<Value> = serde_json::from_str(&ip_infos)?;
                // ip_infos.iter().find(|ip_info| ip_info.pointer(""))

                // dbg!(ip_infos);

                // cmd!(
                //     sh,
                //     "docker exec {router} ip addr del {ip_addr}/{ip_prefix_len} dev "
                // )
                // .quiet()
                // .run()?;

                // cmd!(
                //     sh,
                //     "docker exec {router} ip addr add {gateway}/{ip_prefix_len} dev "
                // )
                // .quiet()
                // .run()?;

                // What I've todo
                // ip addr del $switch_gateway/16 dev veth4
                // ip addr add $switch_gateway/16 dev veth4

                // xshell
                send(MessageKind::SetEnv, "URL=https://awesomecloud.com/db:1234");
                // let sh = xshell::Shell::new()?;
                // xshell::cmd!(
                //     sh,
                //     "docker network create test_nat --driver bridge -o com.docker.network.bridge.inhibit_ipv4=true -o com.docker.network.bridge.name=br0"
                // ).quiet().read()?;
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
    /// Reports status updates to the user. Compose will render message as the service state in the progress UI.
    Info,
    /// Let's the user know something went wrong with details about the error. Compose will render the message as the reason for the service failure.
    Error,
    /// Those messages could help debugging the provider, but are not rendered to the user by default. They are rendered when Compose is started with --verbose flag.
    Debug,
    /// Let's the plugin tell Compose how dependent services can access the created resource. See this [link] for further details.
    ///
    /// [link]: https://github.com/docker/compose/blob/f36ee00f71bef801f240b9f82b4117d36b3a2b48/docs/extension.md#connection-to-a-service-managed-by-a-provider
    SetEnv,
}

#[derive(Deserialize, Debug)]
struct Network {
    #[serde(rename = "Gateway")]
    gateway: String,
    #[serde(rename = "IPAddress")]
    ip_addr: String,
    #[serde(rename = "IPPrefixLen")]
    ip_prefix_len: String,
}

fn send(kind: MessageKind, message: impl Into<String>) {
    println!(
        "{}",
        serde_json::to_string(&Message {
            ty: kind,
            message: message.into()
        })
        .unwrap()
    )
}
