use colored::Colorize;
use rec_core::clean;

use crate::project::open_project;

pub fn clean_command(args: &[String]) {
    if args.len() != 1 {
        eprintln!(
            "Wrong number of arguments! {} required:\n{} clean",
            "(0)".red(),
            "rec".yellow()
        );
        return;
    }

    let Some((db, project)) = open_project(None) else {
        return;
    };

    match clean(&db, &project) {
        Err(err) => {
            eprintln!("{err}");
            return;
        }
        Ok(report) => {
            println!("{}", "Cleanup report:".bright_green());
            println!(
                "\tRemoved hash entries: {}",
                report.deleted_hash_entries.to_string().cyan()
            );
            let gained_storage = if report.freed_bytes > 1_000_000_000 {
                format!(
                    "{}{}",
                    (report.freed_bytes / 1_000_000_000).to_string().red(),
                    " GB".red()
                )
            } else if report.freed_bytes > 1_000_000 {
                format!(
                    "{}{}",
                    (report.freed_bytes / 1_000_000).to_string().red(),
                    " MB".red()
                )
            } else if report.freed_bytes > 1_000 {
                format!(
                    "{}{}",
                    (report.freed_bytes / 1_000).to_string().red(),
                    " KB".red()
                )
            } else {
                format!("{}{}", report.freed_bytes.to_string().red(), " B".red())
            };
            println!(
                "\tRemoved compressed files: {} ({gained_storage})",
                report.deleted_hash_files.to_string().cyan(),
            );
        }
    }
}
