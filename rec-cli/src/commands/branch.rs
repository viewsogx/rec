use std::io;
use std::io::Write;

use colored::Colorize;
use rec_core::create_branch;
use rec_core::get_all_branches;
use rec_core::get_branch;
use rec_core::get_last_save;
use rec_core::switch_branch;
use rec_core::utils::format_timestamp;

use crate::commands::list::truncate_string;
use crate::project::open_project;

pub fn branch_command(args: &[String]) {
    // rec branch -> list all branches (active one on top)
    // rec branch <branch_name> -> if exists: switch to it, if not: ask to create and switch
    if args.len() > 2 || args.len() < 1 {
        eprintln!(
            "Wrong number of arguments! {} required:\n{} branch {}",
            "(0-1)".red(),
            "rec".yellow(),
            "<branch_name>".cyan()
        );
        return;
    }

    let Some((mut db, project)) = open_project() else {
        return;
    };

    if args.len() == 1 {
        let Ok(mut all_branches) = get_all_branches(&db, &project) else {
            eprintln!("Failed to query branches.");
            return;
        };
        if all_branches.is_empty() {
            println!("No branches found yet.")
        } else {
            println!("\nALL BRANCHES - {}\n", project.name.yellow());
            println!(
                "{}",
                format!(
                    "{:<20}  {:<14}  {:<24}  {:<24}  {}",
                    "NAME", "HEAD", "CREATED", "UPDATED", "ACTIVE",
                )
                .red()
            );
            all_branches.sort_by(|a, b| {
                b.active
                    .cmp(&a.active)
                    .then_with(|| b.updated_at.cmp(&a.updated_at))
            });
            for branch in all_branches {
                let updated_at = format_timestamp(branch.updated_at);
                let created_at = format_timestamp(branch.created_at);

                let active_display = if branch.active {
                    &"active".bright_green().to_string()
                } else {
                    ""
                };

                let head_save_id = match branch.head_save_id {
                    Some(head) => head,
                    None => "NONE".to_string(),
                };

                println!(
                    "{:<20}  {:<14}  {:<24}  {:<24}  {}",
                    truncate_string(branch.name, 20),
                    head_save_id,
                    created_at,
                    updated_at,
                    active_display
                )
            }
        }
        return;
    }

    let mut branch_name: String = args[1].to_string();
    let mut should_create_branch = false;
    let mut head_save_id = String::new();

    // CHECK IF BRANCH EXISTS -> IF NOT: CREATE IT?
    if let Ok(branch) = get_branch(&db, &project, &branch_name) {
        branch_name = branch.name
    } else {
        print!("Branch not found. Create and switch to it? (y/N) ");

        io::stdout().flush().unwrap();
        let mut answer = String::new();
        io::stdin().read_line(&mut answer).unwrap();

        let last_save = get_last_save(&db, &project);
        if last_save.is_ok() {
            head_save_id = last_save.unwrap().id;
        }

        if answer.trim().to_lowercase() == "y" {
            should_create_branch = true;
        } else {
            println!("All branches remain unchanged");
            return;
        }
    }
    let Ok(tx) = db.transaction() else {
        eprintln!("Error: Couldn't prepare local database transaction");
        return;
    };

    if should_create_branch {
        if let Err(err) = create_branch(&tx, &project, Some(&head_save_id), &branch_name) {
            eprintln!("Failed to create branch: {err}");
            return;
        }
        println!("Created new BRANCH {}", branch_name.bright_green())
    }
    if let Err(err) = switch_branch(&tx, &project, &branch_name) {
        eprintln!(
            "Failed to switch from branch {} to {}: {err}",
            project.branch.name.yellow(),
            branch_name.bright_yellow()
        );
        return;
    }
    if let Err(err) = tx.commit() {
        eprintln!("{err}");
    }
    println!("Switched to BRANCH {}", branch_name.yellow())
}
