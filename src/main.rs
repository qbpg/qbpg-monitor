mod collectors;
mod config;
mod diagnostics;
mod history;
mod integrations;
mod process_control;
mod ui;
mod welcome;

use std::{error::Error, fs, io, thread, time::Duration};

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "qbpg",
    version,
    about = "qbpg OS — Linux terminal system monitor"
)]
struct Args {
    #[command(subcommand)]
    command: Option<Command>,
    #[arg(long)]
    update: bool,
    #[arg(long)]
    dashboard: bool,
    #[arg(long, value_parser = ["en", "fr"])]
    lang: Option<String>,
    #[arg(long)]
    theme: Option<String>,
    #[arg(long, value_name = "MILLISECONDS")]
    refresh: Option<u64>,
    #[arg(long)]
    no_mouse: bool,
    #[arg(long)]
    no_color: bool,
    #[arg(long, conflicts_with_all = ["doctor", "config", "reset_config"])]
    json: bool,
    #[arg(long, conflicts_with_all = ["config", "reset_config"])]
    doctor: bool,
    #[arg(long, conflicts_with = "reset_config")]
    config: bool,
    #[arg(long)]
    reset_config: bool,
}

#[derive(Subcommand)]
enum Command {
    /// Download and install the newest compatible GitHub release.
    Update,
}

fn run(args: Args) -> Result<(), Box<dyn Error>> {
    if args.update || matches!(args.command, Some(Command::Update)) {
        let status = std::process::Command::new("python3")
            .arg("-c")
            .arg(include_str!("../packaging/update.py"))
            .arg(env!("CARGO_PKG_VERSION"))
            .arg(std::env::current_exe()?)
            .arg(args.lang.as_deref().unwrap_or("en"))
            .status()
            .map_err(|error| format!("Update requires Python 3: {error}"))?;
        if !status.success() {
            return Err("update failed; check the message above".into());
        }
        return Ok(());
    }
    let welcome = !args.dashboard
        && args.lang.is_none()
        && std::env::args_os().next().is_some_and(|path| {
            std::path::Path::new(&path)
                .file_name()
                .is_some_and(|name| name == "qbpg" || name == "QBPG")
        });
    if args.reset_config {
        match fs::remove_file(config::path()?) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error.into()),
        }
        return Ok(());
    }

    let mut config = config::Config::load()?;
    if let Some(lang) = args.lang {
        config.lang = lang;
    }
    if let Some(theme) = args.theme {
        config.theme = theme;
    }
    if let Some(refresh) = args.refresh {
        config.refresh = refresh;
    }
    config.mouse &= !args.no_mouse;
    config.color &= !args.no_color;
    config.validate()?;
    if args.config {
        println!("{}", config::path()?.display());
    } else if args.doctor {
        println!("{}", serde_json::to_string_pretty(&collectors::doctor())?);
    } else if args.json {
        let mut sampler = collectors::Sampler::default();
        sampler.sample();
        thread::sleep(Duration::from_millis(config.refresh));
        println!("{}", serde_json::to_string_pretty(&sampler.sample())?);
    } else {
        ui::run(config, welcome)?;
    }
    Ok(())
}

fn main() -> std::process::ExitCode {
    let arguments = std::env::args_os().map(|arg| {
        if arg == "-update" {
            "--update".into()
        } else {
            arg
        }
    });
    match run(Args::parse_from(arguments)) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("qbpg-monitor: {}", collectors::clean(&error.to_string()));
            std::process::ExitCode::FAILURE
        }
    }
}
