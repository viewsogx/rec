use std::path::Path;

use colored::Colorize;
use rec_core::get_local_user;
use rec_core::save;

use crate::project::open_project;

pub fn save_command(args: &[String]) {
    if args.len() != 2 {
        eprintln!(
            "Wrong number of arguments! {} required:\n{} save {}",
            "(1)".red(),
            "rec".yellow(),
            "<message>".cyan()
        );
        return;
    }

    let Ok(user) = get_local_user() else {
        eprintln!("Please login first: {}", " rec login <alias>".cyan());
        return;
    };
    let Some((mut db, project)) = open_project(Some(&user)) else {
        return;
    };
    let large_files = match save(&mut db, Path::new("."), &args[1], &project, &user, false) {
        Ok(large_files) => large_files,
        Err(error) => {
            eprintln!("{error}");
            return;
        }
    };
    println!("{}", "Project saved.".bright_green());

    if !large_files.is_empty() {
        println!("Couldn't save files over 2GB: ");

        for file in large_files {
            println!("\t{} - {} MB", file.file_name, file.size / 1_000_000)
        }
    }
}
