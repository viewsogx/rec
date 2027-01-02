use colored::Colorize;
use rec_core::utils::format_timestamp;
use rec_core::{get_local_user, list};

use crate::project::open_project;

pub fn list_command(args: &[String]) {
    if args.len() != 2 {
        eprintln!(
            "Wrong number of arguments! {} required:\n{} list {}",
            "(1)".red(),
            "rec".yellow(),
            "<limit>".cyan()
        );
        return;
    }

    let Ok(limit): Result<u32, _> = args[1].parse() else {
        eprintln!("Limit must be a number.");
        return;
    };
    if limit == 0 {
        eprintln!("Limit must be a positive number.");
        return;
    }
    let Ok(user) = get_local_user() else {
        eprintln!("Please login first: {}", " rec login <alias>".cyan());
        return;
    };
    let Some((db, project)) = open_project(Some(&user)) else {
        return;
    };

    match list(&db, &project, limit) {
        Err(err) => {
            eprintln!("{err}")
        }
        Ok(saves) => {
            if saves.len() == 0 {
                println!(
                    "No saves found for project: {} (BRANCH {})",
                    project.name, project.branch.name
                )
            } else {
                println!(
                    "\nSAVE LOGS - {} - BRANCH {}\nShowing last ({limit}) saves\n",
                    project.name.yellow(),
                    project.branch.name.bright_yellow()
                );
                println!(
                    "{}",
                    format!(
                        "{:<12}  {:<24}  {:<23}  {}",
                        "id", "timestamp", "author", "comment"
                    )
                    .red()
                );
                for save in saves {
                    let timestamp = format_timestamp(save.timestamp);
                    println!(
                        "{:<12}  {:<24}  {:<23}  {}",
                        save.id,
                        timestamp,
                        truncate_string(save.author, 20),
                        truncate_string(save.comment, 30)
                    )
                }
            }
        }
    }
}

fn truncate_string(text: String, max: usize) -> String {
    let chars = text.chars();
    if chars.clone().count() > max {
        return [&chars.take(max).collect::<String>(), "..."].concat();
    } else {
        return text;
    }
}
