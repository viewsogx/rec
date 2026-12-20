mod auth;
mod commands;
mod help;
mod project;

use commands::{
    branch_command, clean_command, diff_command, init_command, list_command, load_command,
    login_command, merge_command, release_command, revert_command, save_command, status_command,
    sync_command, update_command,
};
use help::{print_all_commands, print_unknown_command};
use std::time::Instant;
use std::{env, process::exit};

#[tokio::main]
async fn main() {
    colored::control::set_override(true);

    #[cfg(windows)]
    colored::control::set_virtual_terminal(true).unwrap();

    let mut args: Vec<String> = env::args().collect();
    let timer = if args.len() > 1 && args[args.len() - 1] == "--time" {
        args.pop();
        Some(Instant::now())
    } else {
        None
    };
    args.remove(0);
    let Some(command) = args.first().map(|command| command.trim()) else {
        print_all_commands();
        exit(0)
    };

    match command {
        "i" | "init" => init_command(&args),
        "s" | "save" => save_command(&args),
        "ld" | "load" => load_command(&args),
        "ls" | "list" => list_command(&args),
        "ss" | "status" => status_command(&args),
        "d" | "diff" => diff_command(&args),
        "gc" | "clean" => clean_command(&args),
        "b" | "branch" => branch_command(&args),
        "m" | "merge" => merge_command(&args),
        "lg" | "login" => login_command(&args).await,
        "sy" | "sync" => sync_command(&args),
        "up" | "update" => update_command(&args),
        "rel" | "release" => release_command(&args),
        "rev" | "revert" => revert_command(&args),
        "h" | "help" | "--help" | "-h" => print_all_commands(),
        _ => print_unknown_command(command),
    }

    if let Some(timer) = timer {
        println!("Command took: {} ms", timer.elapsed().as_millis())
    }
}
