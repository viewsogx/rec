use colored::Colorize;

pub fn print_all_commands() {
    println!(
        "{}",
        "\n\n----------- rec - HELP -----------\n".on_bright_black()
    );
    for command in ALL_COMMANDS {
        println!(
            "\t{}\t{}\t- {}",
            command.name.yellow(),
            command.short.bright_yellow(),
            command.description
        )
    }
    println!("")
}

pub fn print_unknown_command(command: &str) {
    eprintln!("Unknown command: {}", command.yellow());
    let mut suggested = String::from("");
    for cmd in ALL_COMMANDS {
        if cmd.name.contains(command) {
            suggested.push_str("\n");
            suggested.push_str(&cmd.name);
        }
    }
    if !suggested.is_empty() {
        println!("Suggested existing commands: {}", suggested.cyan())
    }
}

pub struct Command {
    pub name: &'static str,
    pub short: &'static str,
    pub description: &'static str,
}

pub const ALL_COMMANDS: &[Command] = &[
    Command {
        name: "init",
        short: "i",
        description: "Initializes a rec project in the current working directory",
    },
    Command {
        name: "status",
        short: "ss",
        description: "Displays the current repository status and modified files",
    },
    Command {
        name: "save",
        short: "s",
        description: "Saves the current changes as a new commit",
    },
    Command {
        name: "list",
        short: "ls",
        description: "Displays the commit history of the repository",
    },
    Command {
        name: "diff",
        short: "d",
        description: "Shows the differences between working files and saved changes",
    },
    Command {
        name: "branch",
        short: "b",
        description: "Lists, creates, or switches between repository branches",
    },
    Command {
        name: "load",
        short: "ld",
        description: "Restores the working directory to a previously saved commit",
    },
    Command {
        name: "merge",
        short: "m",
        description: "Merges changes from another branch into the current branch",
    },
    Command {
        name: "login",
        short: "lg",
        description: "Authenticates the user with the remote repository service (username OR email). Use --local flag to only set local credential",
    },
    Command {
        name: "sync",
        short: "sy",
        description: "Clones a remote repository or pulls the latest changes into the local repository",
    },
    Command {
        name: "help",
        short: "h",
        description: "Prints the help screen",
    },
    Command {
        name: "update",
        short: "up",
        description: "Checks for updates for the rec CLI",
    },
    Command {
        name: "release",
        short: "rel",
        description: "Creates and pushes a release to a specified remote",
    },
    Command {
        name: "clean",
        short: "gc",
        description: "Runs the garbage collector and cleans up orphaned file saves",
    },
    Command {
        name: "revert",
        short: "rev",
        description: "Revert changes to the last save",
    },
];
