use std::{
    env,
    io::{self, Read},
    process::{Command, ExitCode},
};

const HELP: &str = "TreePort · Windows checkout checks for Git
Usage: treeport [--rev REF | --stdin0 | --demo] [--max-path N] [--json]

Default    Inspect the entire Git index, including staged changes
--rev REF  Inspect a Git tree without checking it out
--stdin0   Read NUL-separated paths from standard input
--demo     Try four sample paths without Git
--max-path N  Limit relative paths to N UTF-16 units
--json     Emit a machine-readable report
Exit: 0 clean, 1 findings, 2 usage or input error";

fn run() -> Result<ExitCode, String> {
    let mut args = env::args().skip(1);
    let (mut mode, mut rev, mut limit, mut json) = ("", String::new(), None, false);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "-h" | "--help" => {
                println!("{HELP}");
                return Ok(ExitCode::SUCCESS);
            }
            "-V" | "--version" => {
                println!("treeport {}", env!("CARGO_PKG_VERSION"));
                return Ok(ExitCode::SUCCESS);
            }
            "--json" => json = true,
            "--max-path" => {
                limit = Some(
                    args.next()
                        .and_then(|s| s.parse::<usize>().ok())
                        .filter(|&n| n > 0)
                        .ok_or("expected a positive path limit")?,
                )
            }
            "--demo" | "--stdin0" | "--rev" => {
                if !mode.is_empty() {
                    return Err("choose only one input mode".into());
                }
                mode = match arg.as_str() {
                    "--demo" => "demo",
                    "--stdin0" => "stdin",
                    _ => {
                        rev = args
                            .next()
                            .filter(|s| !s.is_empty() && !s.starts_with('-'))
                            .ok_or("expected a Git revision")?;
                        "rev"
                    }
                };
            }
            _ => return Err(format!("unknown option {arg:?}, try --help")),
        }
    }
    let data = match mode {
        "demo" => b"README.md\0src/App.rs\0src/app.rs\0docs/AUX.txt\0".to_vec(),
        "stdin" => {
            let mut b = Vec::new();
            io::stdin().read_to_end(&mut b).map_err(|e| e.to_string())?;
            if !b.is_empty() && !b.ends_with(&[0]) {
                return Err("expected NUL-terminated input".into());
            }
            b
        }
        _ => {
            let mut git = Command::new("git");
            if mode == "rev" {
                git.args(["ls-tree", "-rz", "--name-only", "--full-tree", &rev, "--"]);
            } else {
                git.args(["ls-files", "--cached", "--full-name", "-z", "--", ":/"]);
            }
            let out = git.output().map_err(|e| format!("cannot start Git: {e}"))?;
            if !out.status.success() {
                return Err(String::from_utf8_lossy(&out.stderr).trim().into());
            }
            out.stdout
        }
    };
    let report = treeport::scan(&data, limit);
    let issues = report["issues"].as_array().unwrap();
    if json {
        println!("{report}")
    } else {
        for finding in issues {
            let other = finding
                .get("other")
                .map(|p| format!(" <> {p}"))
                .unwrap_or_default();
            println!(
                "[{}] {}{other}\n  {}",
                finding["rule"].as_str().unwrap(),
                finding["path"],
                finding["hint"].as_str().unwrap()
            );
        }
        println!(
            "TreePort | {} paths | {} findings",
            report["paths"],
            issues.len()
        );
    }
    Ok(ExitCode::from(u8::from(!issues.is_empty())))
}
fn main() -> ExitCode {
    run().unwrap_or_else(|e| {
        eprintln!("treeport: {e}");
        ExitCode::from(2)
    })
}
