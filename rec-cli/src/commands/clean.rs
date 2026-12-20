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
    if let Err(error) = clean(&db, &project) {
        eprintln!("{error}");
        return;
    }
    println!("{}", "Cleanup successful".bright_green());
}
