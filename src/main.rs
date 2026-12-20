use cronex::cron::CronSchedule;
use cronex::datetime::DateTimeUtc;
use std::env;
use std::process::ExitCode;

const VERSION: &str = env!("CARGO_PKG_VERSION");

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        print_help();
        return ExitCode::from(2);
    }

    match args[0].as_str() {
        "-h" | "--help" | "help" => {
            print_help();
            ExitCode::SUCCESS
        }
        "-V" | "--version" | "version" => {
            println!("cronex {}", VERSION);
            ExitCode::SUCCESS
        }
        "explain" => {
            let Some(expr) = args.get(1) else {
                eprintln!("Usage: cronex explain \"<cron-expression>\"");
                return ExitCode::from(2);
            };
            match CronSchedule::parse(expr) {
                Ok(s) => {
                    println!("Expression: {}", s.raw);
                    println!("{}", s.explain());
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("Invalid cron expression: {}", e);
                    ExitCode::from(1)
                }
            }
        }
        "validate" | "check" => {
            let Some(expr) = args.get(1) else {
                eprintln!("Usage: cronex validate \"<cron-expression>\"");
                return ExitCode::from(2);
            };
            match CronSchedule::parse(expr) {
                Ok(_) => {
                    println!("Valid cron expression");
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("Invalid cron expression: {}", e);
                    ExitCode::from(1)
                }
            }
        }
        "next" => {
            let Some(expr) = args.get(1) else {
                eprintln!(
                    "Usage: cronex next \"<cron-expression>\" [--count N] [--from YYYY-MM-DDTHH:MM:SSZ]"
                );
                return ExitCode::from(2);
            };
            let mut count: usize = 5;
            let mut from = None;
            let mut i = 2;
            while i < args.len() {
                match args[i].as_str() {
                    "-n" | "--count" => {
                        i += 1;
                        let Some(v) = args.get(i).and_then(|s| s.parse::<usize>().ok()) else {
                            eprintln!("Invalid integer for --count");
                            return ExitCode::from(2);
                        };
                        count = v.clamp(1, 100);
                    }
                    "--from" => {
                        if from.is_some() {
                            eprintln!("--from may be specified only once");
                            return ExitCode::from(2);
                        }
                        i += 1;
                        let Some(value) = args
                            .get(i)
                            .filter(|s| !matches!(s.as_str(), "--from" | "-n" | "--count"))
                        else {
                            eprintln!("Missing value for --from (expected YYYY-MM-DDTHH:MM:SSZ)");
                            return ExitCode::from(2);
                        };
                        match DateTimeUtc::parse_utc_timestamp(value) {
                            Ok(dt) => from = Some(dt),
                            Err(e) => {
                                eprintln!("Invalid --from timestamp: {e}");
                                return ExitCode::from(2);
                            }
                        }
                    }
                    other => {
                        eprintln!("Unknown option '{}'", other);
                        return ExitCode::from(2);
                    }
                }
                i += 1;
            }
            match CronSchedule::parse(expr) {
                Ok(s) => {
                    let runs = s.next_runs(from.unwrap_or_else(DateTimeUtc::now), count);
                    for (idx, dt) in runs.iter().enumerate() {
                        println!("{:>2}. {}", idx + 1, dt.format_iso());
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("Invalid cron expression: {}", e);
                    ExitCode::from(1)
                }
            }
        }
        other => {
            eprintln!("Unknown command '{}'. Run 'cronex --help'.", other);
            ExitCode::from(2)
        }
    }
}

fn print_help() {
    println!(
        r#"cronex {} — Zero-dependency cron expression validator, explainer, and next-run calculator.

USAGE:
  cronex <COMMAND> "<EXPRESSION>" [OPTIONS]

COMMANDS:
  explain "<EXPR>"            Explain a 5-field cron expression (or @daily/@hourly/...) in English
  next "<EXPR>" [-n COUNT] [--from YYYY-MM-DDTHH:MM:SSZ]
                              Print the next N UTC runs (default: 5), strictly after
                              --from or the current time if omitted
  validate "<EXPR>"           Validate cron syntax (exit 0 if valid, 1 if invalid)"#,
        VERSION
    );
}
