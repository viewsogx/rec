use colored::Colorize;
use rec_core::status;

use crate::project::open_project;

pub fn status_command(args: &[String]) {
    if args.len() > 1 {
        eprintln!(
            "Wrong number of arguments! {} required:\n{} status",
            "(0)".red(),
            "rec".yellow()
        );
        return;
    }

    let Some((db, project)) = open_project(None) else {
        return;
    };

    match status(&db, &project) {
        Err(err) => {
            eprintln!("Failed to query status of project.\n{err}");
            return;
        }
        Ok(unsaved_files) => {
            if unsaved_files.len() == 0 {
                println!("{}", "0 unsaved files".cyan());
            } else {
                println!(
                    "Showing project status: {}",
                    format!("{} unsaved files", unsaved_files.len()).yellow()
                );
                for file in unsaved_files {
                    if file.created && file.changed_lines.is_empty() {
                        println!("\t{:<10}\t{:?}", "+Created".green(), file.file_name,);
                        continue;
                    } else if !file.created && file.changed_lines.is_empty() {
                        println!("\t{:<10}\t{:?}", "-Deleted".red(), file.file_name,);
                        continue;
                    }
                    let added_lines = file
                        .changed_lines
                        .iter()
                        .fold(0, |added, x| if x.added { added + 1 } else { added });
                    let removed_lines = file
                        .changed_lines
                        .iter()
                        .fold(0, |removed, x| if !x.added { removed + 1 } else { removed });
                    println!(
                        "\t{}/{:<10}\t{}",
                        format!("+{}", added_lines).green(),
                        format!("-{}", removed_lines).red(),
                        file.file_name,
                    )
                }
            }
        }
    }
}
