use colored::Colorize;
use rec_core::list;
use rec_core::utils::format_timestamp;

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

    let Some((db, project)) = open_project() else {
        return;
    };

    match list(&db, &project, limit) {
        Err(err) => {
            eprintln!("{err}")
        }
        Ok(saves) => {
            if saves.len() == 0 {
                println!("No saves found for project: {}", project.name)
            } else {
                println!(
                    "\nSAVE LOGS - {} - showing last {limit} saves\n",
                    project.name.yellow()
                );
                println!(
                    "{}",
                    format!(
                        "{:<10}  {:<24}  {:<6}  {}",
                        "id", "timestamp", "branch", "comment"
                    )
                    .red()
                );
                for save in saves {
                    let timestamp = format_timestamp(save.timestamp);
                    let comment: String = if save.comment.len() > 30 {
                        save.comment.chars().take(30).collect::<String>() + "..."
                    } else {
                        save.comment
                    };
                    println!(
                        "{:<10}  {:<24}  {:<6}  {}",
                        save.id, timestamp, save.branch, comment
                    )
                }
            }
        }
    }
}
