use moviehash::{Error, MovieHash};
use std::fmt::Display;
use std::{env, io, process};

fn main() {
    let maybe_arg = env::args().nth(1);

    match maybe_arg {
        Some(arg) => match arg.as_str() {
            "-h" | "--help" => print_help(),
            path => match MovieHash::from_path(path) {
                Ok(hash) => println!("{hash}"),
                Err(err) => match err {
                    Error::Io(io::ErrorKind::NotFound) => {
                        print_error_and_exit("file does not exist")
                    }
                    Error::Io(err) => print_error_and_exit(err),
                    _ => print_error_and_exit(err),
                },
            },
        },
        None => print_help(),
    }
}

fn print_error_and_exit(m: impl Display) {
    eprintln!("error: {}", m);
    process::exit(1)
}

fn print_help() {
    print!("Usage: moviehash <path>\n\nOptions:\n  -h, --help  Print help")
}
