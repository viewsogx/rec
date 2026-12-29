use colored::Colorize;
use rec_core::get_all_branches;
use rec_core::get_local_user;
use rec_core::load;
use rec_core::utils::validate_id;

use crate::project::open_project;

pub fn branch_command(args: &[String]) {
    if args.len() > 2 || args.len() < 1 {
        eprintln!(
            "Wrong number of arguments! {} required:\n{} load {}",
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

    let Some((mut db, project)) = open_project() else {
        return;
    };
    let Ok(user) = get_local_user() else {
        eprintln!("Please login first: {}", " rec login <alias>".cyan());
        return;
    };

    todo!("Branch");
}
