use colored::Colorize;
use rec_core::get_local_user;
use rec_core::revert;

use crate::project::open_project;

pub fn revert_command(args: &[String]) {
    if args.len() != 1 {
        eprintln!(
            "Wrong number of arguments! {} required:\n{} revert",
            "(0)".red(),
            "rec".yellow(),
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
    match revert(&mut db, &project, &user) {
        Ok(save_id) => {
            println!("Successfully restored save {}.", save_id.bright_green());
        }
        Err(error) => {
            eprintln!("{error}");
        }
    }
}
