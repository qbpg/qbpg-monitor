#![cfg(target_os = "linux")]

mod collectors;
mod config;
mod diagnostics;
mod history;
mod integrations;
mod process_control;
mod ui;

use std::{error::Error, fs, io, thread, time::Duration};

use clap::Parser;

#[derive(Parser)]
#[command(version, about)]
struct Args {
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

fn run(args: Args) -> Result<(), Box<dyn Error>> {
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
        ui::run(config)?;
    }
    Ok(())
}

fn main() -> std::process::ExitCode {
    match run(Args::parse()) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("qbpg-monitor: {}", collectors::clean(&error.to_string()));
            std::process::ExitCode::FAILURE
        }
    }
}
