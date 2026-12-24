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

    let Some((db, project)) = open_project() else {
        return;
    };

    match clean(&db, &project) {
        Err(err) => {
            eprintln!("{err}");
            return;
        }
        Ok((deleted_hash_entries, deleted_hash_files)) => {
            println!("{}", "Cleanup report:".bright_green());
            println!(
                "\tRemoved hash entries: {}",
                deleted_hash_entries.to_string().cyan()
            );
            println!(
                "\tRemoved compressed files: {}",
                deleted_hash_files.to_string().cyan()
            )
        }
    }
}
