mod check;
mod config;
mod generate;
mod highlight;
mod markdown;
mod pages;

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();
    let command = args.get(1).map(String::as_str).unwrap_or("generate");
    let current_dir = || env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let result = match command {
        "generate" => {
            let root = args.get(2).map(PathBuf::from).unwrap_or_else(current_dir);
            generate::generate(&root)
        }
        "css" => {
            let root = args.get(2).map(PathBuf::from).unwrap_or_else(current_dir);
            generate::generate_css(&root)
        }
        "pages" => pages::build(
            &current_dir(),
            args.get(2).map(String::as_str).unwrap_or("/website"),
        ),
        "check" => {
            let url = args
                .get(2)
                .cloned()
                .unwrap_or_else(|| "http://127.0.0.1:3000".to_string());
            let root = args.get(3).map(PathBuf::from).unwrap_or_else(current_dir);
            check::run(&root, &url)
        }
        _ => {
            eprintln!("Usage: sitegen <generate|css|check|pages> [root or URL]");
            return ExitCode::from(2);
        }
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
