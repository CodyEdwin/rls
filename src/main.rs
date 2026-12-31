use std::process;

use rls::cli::{parse, Command};

fn main() {
    let args: Vec<String> = std::env::args_os()
        .skip(1)
        .map(|a| a.to_string_lossy().into_owned())
        .collect();

    match parse(args) {
        Command::Help => {
            print!("{}", rls::cli::HELP);
        }
        Command::Version => {
            println!("{}", rls::cli::version_line());
        }
        Command::Run { options, paths } => {
            process::exit(rls::list::run(&options, &paths));
        }
    }
}
