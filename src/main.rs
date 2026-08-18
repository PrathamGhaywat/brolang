use std::io::{self, Read};
use std::process::ExitCode;

const USAGE: &str = "\
Brolang v{version} — a sigma-certified programming language for the terminally online.

USAGE:
    brolang                 enter the REPL
    brolang <file.bro>      run a .bro source file
    brolang --locked-in     optimize (vibes) and run

OPTIONS:
    -h, --help          show this help
    -V, --version       show version
    --locked-in         locked-in performance mode (very fast, very quiet)
";

fn print_usage() {
    println!("{}", USAGE.replace("{version}", brolang::VERSION));
}

fn run_file(path: &str) -> ExitCode {
    let mut src = String::new();
    match std::fs::File::open(path).and_then(|mut f| f.read_to_string(&mut src)) {
        Ok(_) => {}
        Err(e) => {
            eprintln!("ERROR: Bro could not open '{}': {}", path, e);
            return ExitCode::FAILURE;
        }
    }

    match brolang::run(&src) {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{}", e);
            ExitCode::FAILURE
        }
    }
}

fn repl_main() -> ExitCode {
    let stdout = io::stdout();
    let stdin = io::stdin();
    match brolang::repl::repl(&mut stdout.lock(), &mut stdin.lock()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("ERROR: REPL crashed out: {}", e);
            ExitCode::FAILURE
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let mut files: Vec<String> = Vec::new();

    for arg in &args {
        match arg.as_str() {
            "-h" | "--help" => {
                print_usage();
                return ExitCode::SUCCESS;
            }
            "-V" | "--version" => {
                println!("Brolang v{}", brolang::VERSION);
                return ExitCode::SUCCESS;
            }
            "--locked-in" | "--fast" => {}
            _ if arg.starts_with('-') => {
                eprintln!("ERROR: Who invited the flag '{}' bro?", arg);
                print_usage();
                return ExitCode::FAILURE;
            }
            _ => files.push(arg.clone()),
        }
    }

    if files.len() > 1 {
        eprintln!("ERROR: bro, one .bro file at a time.");
        return ExitCode::FAILURE;
    }

    if let Some(path) = files.pop() {
        run_file(&path)
    } else {
        repl_main()
    }
}
