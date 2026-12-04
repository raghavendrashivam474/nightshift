//! `ns-cli` — the NIGHTSHIFT command-line interface.
//!
//! NS-00 scope: product identity only (name, version, help, development
//! status). Product commands (discovery, theme, workspace, …) arrive in
//! later milestones and must not be stubbed here.
//!
//! Argument parsing is intentionally dependency-free (`std::env::args`).
//! A CLI framework (e.g. `clap`) will be justified and introduced when the
//! first real subcommands land — see ADR-003.

use std::env;
use std::process::ExitCode;

const APP_NAME: &str = "NIGHTSHIFT";
const TAGLINE: &str = "Engineering the Workstation";
const MOTTO: &str = "Your environment. Your engineering.";
const STATUS: &str = "Development build";
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// What the CLI was asked to do.
#[derive(Debug, PartialEq, Eq)]
enum Action {
    /// No arguments — show the identity banner.
    Banner,
    /// `-h` / `--help`.
    Help,
    /// `-V` / `--version`.
    Version,
    /// Anything else (single flag, or joined remainder for the error message).
    Unknown(String),
}

/// Decide what to do from the argument list (program name already excluded).
fn decide(args: &[String]) -> Action {
    match args {
        [] => Action::Banner,
        [single] if single == "-h" || single == "--help" => Action::Help,
        [single] if single == "-V" || single == "--version" => Action::Version,
        [single] => Action::Unknown(single.clone()),
        _ => Action::Unknown(args.join(" ")),
    }
}

/// Identity banner shown when no arguments are given.
fn banner() -> String {
    format!(
        "{APP_NAME}\n{TAGLINE}\n\n{MOTTO}\n\nVersion: {VERSION}\nStatus: {STATUS}\n\nUSAGE:\n    nightshift [COMMAND]\n\nRun `nightshift --help` for usage.\n"
    )
}

/// Help text for `-h` / `--help` (also shown after unknown-argument errors).
fn help_text() -> String {
    format!(
        "{APP_NAME} — {TAGLINE}\n\n{MOTTO}\n\nVersion: {VERSION}\nStatus: {STATUS} (NS-00 foundation; product commands arrive in later milestones)\n\nUSAGE:\n    nightshift [COMMAND]\n\nCOMMANDS:\n    (none yet — foundation build)\n\nOPTIONS:\n    -h, --help       Show help\n    -V, --version    Show version\n"
    )
}

/// One-line version string for `-V` / `--version`.
fn version_text() -> String {
    format!("{APP_NAME} {VERSION} ({STATUS})\n")
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match decide(&args) {
        Action::Banner => {
            let out = banner();
            print!("{out}");
            ExitCode::SUCCESS
        }
        Action::Help => {
            let out = help_text();
            print!("{out}");
            ExitCode::SUCCESS
        }
        Action::Version => {
            let out = version_text();
            print!("{out}");
            ExitCode::SUCCESS
        }
        Action::Unknown(input) => {
            eprintln!("error: unrecognized arguments: {input}");
            eprintln!();
            let out = help_text();
            eprint!("{out}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| String::from(*s)).collect()
    }

    #[test]
    fn no_args_shows_banner() {
        assert_eq!(decide(&args(&[])), Action::Banner);
    }

    #[test]
    fn help_flags_show_help() {
        assert_eq!(decide(&args(&["--help"])), Action::Help);
        assert_eq!(decide(&args(&["-h"])), Action::Help);
    }

    #[test]
    fn version_flags_show_version() {
        assert_eq!(decide(&args(&["--version"])), Action::Version);
        assert_eq!(decide(&args(&["-V"])), Action::Version);
    }

    #[test]
    fn unknown_single_arg_is_reported() {
        assert_eq!(
            decide(&args(&["--theme"])),
            Action::Unknown("--theme".to_string())
        );
    }

    #[test]
    fn multiple_args_are_reported_together() {
        assert_eq!(
            decide(&args(&["--help", "extra"])),
            Action::Unknown("--help extra".to_string())
        );
    }

    #[test]
    fn banner_contains_identity_and_status() {
        let text = banner();
        assert!(text.contains(APP_NAME), "banner:\n{text}");
        assert!(text.contains(TAGLINE), "banner:\n{text}");
        assert!(text.contains(VERSION), "banner:\n{text}");
        assert!(text.contains(STATUS), "banner:\n{text}");
        assert!(text.contains("nightshift"), "banner:\n{text}");
    }

    #[test]
    fn help_contains_usage_and_options() {
        let text = help_text();
        assert!(text.contains("USAGE:"), "help:\n{text}");
        assert!(text.contains("nightshift [COMMAND]"), "help:\n{text}");
        assert!(text.contains("--help"), "help:\n{text}");
        assert!(text.contains("--version"), "help:\n{text}");
    }

    #[test]
    fn version_contains_name_and_version() {
        let text = version_text();
        assert!(text.contains(APP_NAME), "version:\n{text}");
        assert!(text.contains(VERSION), "version:\n{text}");
    }
}
