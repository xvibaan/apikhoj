use apikhoj::{categories, parse_readme, search, to_json};
use std::process::ExitCode;

const USAGE: &str = "Usage: apikhoj <README.md> <count|categories|list|search TERM|json>";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("--help") | Some("-h") => {
            println!("{USAGE}");
            return ExitCode::SUCCESS;
        }
        Some("--version") | Some("-V") => {
            println!("apikhoj {}", env!("CARGO_PKG_VERSION"));
            return ExitCode::SUCCESS;
        }
        _ => {}
    }
    if args.len() < 3 {
        eprintln!("{USAGE}");
        return ExitCode::from(2);
    }
    let command = args[2].as_str();
    let extra = &args[3..];
    match command {
        "count" | "categories" | "list" | "json" if !extra.is_empty() => {
            eprintln!("{command} ke saath extra argument nahi chalta\n{USAGE}");
            return ExitCode::from(2);
        }
        "search" if extra.is_empty() => {
            eprintln!("search ke liye TERM zaroori hai\n{USAGE}");
            return ExitCode::from(2);
        }
        "count" | "categories" | "list" | "json" | "search" => {}
        other => {
            eprintln!("unknown command: {other}\n{USAGE}");
            return ExitCode::from(2);
        }
    }
    let text = match std::fs::read_to_string(&args[1]) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("file nahi khuli: {e}");
            return ExitCode::from(1);
        }
    };
    let entries = parse_readme(&text);
    match command {
        "count" => println!("{}", entries.len()),
        "categories" => {
            for (c, n) in categories(&entries) {
                println!("{c}: {n}");
            }
        }
        "list" => {
            for e in &entries {
                println!("[{}] {} — {} ({})", e.category, e.name, e.description, e.url);
            }
        }
        "search" => {
            // Saare shabd jod kar phrase khojo, dusra shabd ignore nahi.
            let term = extra.join(" ");
            for e in search(&entries, &term) {
                println!("[{}] {} — {}", e.category, e.name, e.description);
            }
        }
        "json" => println!("{}", to_json(&entries)),
        _ => unreachable!(),
    }
    ExitCode::SUCCESS
}
