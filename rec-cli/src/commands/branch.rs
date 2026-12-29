use colored::Colorize;
use rec_core::get_all_branches;
use rec_core::get_branch;
use rec_core::get_local_user;

use crate::project::open_project;

pub fn branch_command(args: &[String]) {
    if args.len() > 2 || args.len() < 1 {
        eprintln!(
            "Wrong number of arguments! {} required:\n{} branch {}",
            "(0-1)".red(),
            "rec".yellow(),
            "<branch_name>".cyan()
        );
        return;
    }

    if args.len() == 1 {
        for branch in get_all_branches() {
            println!("{}", branch.name)
        }
        return;
    }

    let Some((db, project)) = open_project() else {
        return;
    };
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
}
