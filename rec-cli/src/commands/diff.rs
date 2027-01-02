use colored::Colorize;
use rec_core::diff;
use std::path::Path;

use crate::project::open_project;

pub fn diff_command(args: &[String]) {
    if args.len() != 2 {
        eprintln!(
            "Wrong number of arguments! {} required:\n{} diff {}",
            "(1)".red(),
            "rec".yellow(),
            "<file_name>".cyan()
        );
        return;
    }

    let file_name = &args[1];
    let Some((db, project)) = open_project(None) else {
        return;
    };
    let normalized = file_name.replace('\\', "/");

    let path = if Path::new(file_name).is_relative() && !normalized.starts_with("./") {
        format!("./{normalized}")
    } else {
        normalized
    };

    match diff(&db, &project, Path::new(&path)) {
        Ok(changes) => {
            if changes.is_empty() {
                println!("No changes.");
                return;
            }
            for change in changes {
                let sign = if change.added {
                    "+".bright_green()
                } else {
                    "-".red()
                };
                let content = if change.added {
                    change.content.bright_green()
                } else {
                    change.content.red()
                };
                println!("{sign}{}: {content}", change.line_number);
            }
        }
        Err(err) => {
            eprintln!("{}\n{err}", "Error while querying diff:".red());
        }
    }
}
