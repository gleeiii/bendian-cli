mod cli;
mod convert;

use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        print!("{}", cli::USAGE);
        return ExitCode::SUCCESS;
    }

    match cli::parse_args(args).and_then(|args| convert::convert(&args.input, args.to)) {
        Ok(output) => {
            println!("{output}");
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("error: {message}");
            eprint!("{}", cli::USAGE);
            ExitCode::from(2)
        }
    }
}
