use std::env;
use std::fs;

fn print_info() {
    eprintln!("Usage: minigrep [OPTION] <pattern> <file>");
    eprintln!("Try 'minigrep --help' for more information.");
}

fn print_help() {
    eprintln!(
        r#"Mini grep built in rust

Usage: minigrep [OPTION] <pattern> <file>

Options:
    -i, --ignore-case
        Ignore case sensitive
    -h, --help
        Print this help
        "#
    );
}

struct Config {
    ignore_case: bool,
    query: String,
    file_path: String,
}

impl Config {
    fn new(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 3 {
            return Err("Not enough argument");
        }

        if args.len() == 4 {
            if args[1] != "-i" && args[1] != "--ignore-case" {
                return Err("Invalid argument");
            }
            return Ok(Config {
                ignore_case: true,
                query: args[2].clone(),
                file_path: args[3].clone(),
            });
        }

        return Ok(Config {
            ignore_case: false,
            query: args[1].clone(),
            file_path: args[2].clone(),
        });
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() == 1 || (args.len() == 2 && (args[1] == "-h" || args[1] == "--help")) {
        print_help();
        std::process::exit(1);
    }

    let config = Config::new(&args).unwrap_or_else(|err| {
        eprintln!("{}", err);
        print_info();
        std::process::exit(1);
    });

    let contents = fs::read_to_string(&config.file_path).unwrap_or_else(|e| {
        eprintln!("minigrep: cannot read {}: {}", config.file_path, e);
        std::process::exit(2);
    });

    for (i, line) in contents.lines().enumerate() {
        let hay = if config.ignore_case {
            line.to_lowercase()
        } else {
            line.to_string()
        };
        let needle = if config.ignore_case {
            config.query.to_lowercase()
        } else {
            config.query.to_string()
        };

        if hay.contains(&needle) {
            println!("{}: {}", i + 1, line);
        }
    }
}
