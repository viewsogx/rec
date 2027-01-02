use colored::Colorize;
use rec_core::get_local_user;
use rec_core::load;
use rec_core::utils::validate_id;

use crate::project::open_project;

pub fn load_command(args: &[String]) {
    if args.len() != 2 {
        eprintln!(
            "Wrong number of arguments! {} required:\n{} load {}",
            "(1)".red(),
            "rec".yellow(),
            "<save_id>".cyan()
        );
        return;
    }

    let Some((mut db, project)) = open_project(None) else {
        return;
    };
    let Ok(user) = get_local_user() else {
        eprintln!("Please login first: {}", " rec login <alias>".cyan());
        return;
    };
    let save_id = &args[1];

    if validate_id(save_id) {
        if let Err(error) = load(&mut db, save_id, &project, &user, true, true) {
            eprintln!("{error}");
            return;
        }
        println!("Successfully restored save {}.", save_id.bright_green());
    } else {
        eprintln!("Specified save id is not in correct hex format!")
    }
}
