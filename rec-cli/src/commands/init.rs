use colored::Colorize;
use rec_core::init;
use std::path::Path;

pub fn init_command(args: &[String]) {
    if args.len() > 1 {
        eprintln!(
            "Wrong number of arguments! {} required:\n{} init",
            "(0)".red(),
            "rec".yellow()
        );
        return;
    }

    if Path::new("rec.toml").exists() {
        println!(
            "{} {}",
            "rec project".yellow(),
            "already initialized".bright_blue()
        );
        return;
    }

    if let Err(err) = init() {
        eprintln!("Failed to initialize project:\n{}", err.to_string());
        return;
    }
    println!("{}", "Successfully initialized project.".bright_green());
}
