use std::io::{self, IsTerminal, Read};
use std::process;

const FILTERED_FILES: &[&str] = &[
    "Cargo.lock",
    "package-lock.json",
    "yarn.lock",
    "pnpm-lock.yaml",
    "bun.lockb",
    "Gemfile.lock",
    "poetry.lock",
    "composer.lock",
    "go.sum",
];

pub fn get_diff() -> String {
    if !io::stdin().is_terminal() {
        let mut buf = String::new();
        if let Err(e) = io::stdin().read_to_string(&mut buf) {
            eprintln!("error: failed to read stdin: {e}");
            process::exit(1);
        }
        if !buf.trim().is_empty() {
            return buf;
        }
        // stdin was not a terminal but had no data — fall through to git
    }

    let output = match process::Command::new("git")
        .args(["diff", "--staged"])
        .output()
    {
        Ok(o) => o,
        Err(e) => {
            eprintln!("error: failed to run git diff --staged: {e}");
            process::exit(1);
        }
    };

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        eprintln!("error: git diff --staged failed: {stderr}");
        process::exit(1);
    }

    String::from_utf8_lossy(&output.stdout).into_owned()
}

/// Filter out known noisy files from a unified diff.
/// Returns the filtered diff with summary lines for omitted files.
pub fn filter(raw: &str) -> String {
    let mut filtered = String::new();
    let mut omitted: Vec<&str> = Vec::new();

    // Split into per-file sections on "diff --git" boundaries
    let mut sections = Vec::new();
    let mut current = String::new();
    for line in raw.lines() {
        if line.starts_with("diff --git ") {
            if !current.is_empty() {
                sections.push(current);
                current = String::new();
            }
        }
        current.push_str(line);
        current.push('\n');
    }
    if !current.is_empty() {
        sections.push(current);
    }

    for section in &sections {
        let filename = section
            .lines()
            .next()
            .and_then(|l| l.strip_prefix("diff --git a/"))
            .and_then(|l| l.split(" b/").next());

        let should_filter = filename.is_some_and(|name| {
            FILTERED_FILES
                .iter()
                .any(|f| name == *f || name.ends_with(&format!("/{f}")))
        });

        if should_filter {
            omitted.push(filename.unwrap());
        } else {
            filtered.push_str(section);
        }
    }

    for name in &omitted {
        filtered.push_str(&format!("[{name} changes omitted]\n"));
    }

    filtered
}
