use colored::Colorize;
use rec_core::get_all_branches;
use rec_core::get_branch;
use rec_core::get_local_user;
use rec_core::switch_branch;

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
        let Ok(all_branches) = get_all_branches(&db, &project) else {
            eprintln!("Failed to query branches.");
            return;
        };
        if all_branches.is_empty() {
            println!("No branches found yet.")
        } else {
            for branch in all_branches {
                let active_display = if branch.active {
                    &"active".bright_green().to_string()
                } else {
                    "inactive"
                };
                println!("{} {}", branch.name, active_display)
            }
        }
        return;
    }

    let Ok(user) = get_local_user() else {
        eprintln!("Please login first: {}", " rec login <alias>".cyan());
        return;
    };

    let branch_name = &args[1];

    // CHECK IF BRANCH EXISTS -> IF NOT: CREATE IT?
    let Ok(branch) = get_branch(&db, &project, branch_name) else {
        // TODO
        println!("Branch not found. Create and switch to it? (y/N)");
        return;
    };
    if let Err(err) = switch_branch(&mut db, &project, &branch) {
        eprintln!(
            "Failed to switch from branch {} to {}",
            project.branch.yellow(),
            branch.name.bright_yellow()
        )
    }
}
