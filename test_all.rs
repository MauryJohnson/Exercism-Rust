//! Run the original Exercism tests in each Rust exercise.
//!
//! From the repository root:
//!   rustc --edition=2021 test_all.rs -o test_all
//!   ./test_all
//!
//! On Windows PowerShell:
//!   rustc --edition=2021 test_all.rs -o test_all.exe
//!   .\test_all.exe
//!
//! Optional flags: --track-total N, --all-features, --verbose.

use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::{self, Command},
    time::Instant,
};

#[derive(Default, Debug, PartialEq, Eq)]
struct TestCounts {
    passed: usize,
    failed: usize,
    ignored: usize,
}

impl TestCounts {
    fn add(&mut self, other: &Self) {
        self.passed += other.passed;
        self.failed += other.failed;
        self.ignored += other.ignored;
    }
}

// Cargo can run multiple test binaries for one exercise. Sum their libtest
// result lines instead of counting individual test names or the final line.
fn parse_results(stdout: &str) -> TestCounts {
    let mut counts = TestCounts::default();

    for line in stdout.lines() {
        let Some(summary) = line.trim().strip_prefix("test result: ") else {
            continue;
        };

        for part in summary.split(';') {
            // The first field starts with "ok. " or "FAILED. ".
            let mut words = part.split_whitespace().rev();
            let label = words.next();
            let number = words.next().and_then(|s| s.parse::<usize>().ok());

            if let (Some(label), Some(n)) = (label, number) {
                match label {
                    "passed" => counts.passed += n,
                    "failed" => counts.failed += n,
                    "ignored" => counts.ignored += n,
                    _ => {}
                }
            }
        }
    }

    counts
}

fn discover_exercises(root: &Path) -> io::Result<Vec<PathBuf>> {
    let mut exercises = Vec::new();

    for entry in fs::read_dir(root)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }

        let path = entry.path();
        if path.join("Cargo.toml").is_file()
            || path.join(".exercism").is_dir()
            || path.join("tests").is_dir()
        {
            exercises.push(path);
        }
    }

    // Stable order so results are predictable from run to run.
    exercises.sort();
    Ok(exercises)
}

fn progress_bar(done: usize, total: usize) -> String {
    let width = 30;
    let filled = if total == 0 { 0 } else { done * width / total };
    let percent = if total == 0 {
        0.0
    } else {
        100.0 * done as f64 / total as f64
    };

    format!(
        "[{}{}] {}/{} ({:.1}%)",
        "=".repeat(filled),
        "-".repeat(width - filled),
        done,
        total,
        percent
    )
}

#[derive(Default)]
struct Options {
    track_total: Option<usize>,
    all_features: bool,
    verbose: bool,
}

fn usage() {
    println!(
        "Usage: test_all [--track-total N] [--all-features] [--verbose]\n\
         Run from the Exercism-Rust repository root.\n\
         --track-total N   Also report progress against N total track exercises.\n\
         --all-features    Enable optional Cargo features in every exercise.\n\
         --verbose         Print full Cargo output, including successful runs.\n\
         --help            Show this help."
    );
}

fn parse_options() -> Result<Option<Options>, String> {
    let mut options = Options::default();
    let mut args = env::args().skip(1);

    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => return Ok(None),
            "--all-features" => options.all_features = true,
            "--verbose" | "-v" => options.verbose = true,
            "--track-total" => {
                let value = args
                    .next()
                    .ok_or("--track-total requires a positive integer")?;
                let n = value.parse::<usize>()
                    .map_err(|_| "--track-total requires a positive integer")?;
                if n == 0 {
                    return Err("--track-total must be greater than zero".into());
                }
                options.track_total = Some(n);
            }
            _ => return Err(format!("Unknown argument: {arg}")),
        }
    }
    Ok(Some(options))
}

fn run(options: Options) -> Result<bool, String> {
    let exercises = discover_exercises(Path::new("rust"))
        .map_err(|e| format!("Could not read rust/: {e}. Run from the repository root."))?;
    let total = exercises.len();

    if total == 0 {
        return Err("No exercise projects found under rust/.".into());
    }

    if let Some(track_total) = options.track_total {
        if track_total < total {
            return Err(format!(
                "Track total ({track_total}) cannot be smaller than the {total} local exercises."
            ));
        }
    }

    // Report missing Cargo once rather than failing every exercise.
    match Command::new("cargo").arg("--version").output() {
        Ok(output) if output.status.success() => {}
        Ok(_) => return Err("Cargo is installed but could not start.".into()),
        Err(e) => return Err(format!("Could not start Cargo: {e}. Install Rust and Cargo first.")),
    }

    println!("EXERCISM RUST — TEST PROGRESS");
    println!("Found {total} exercise projects.\n");

    let start = Instant::now();
    let mut completed = 0;
    let mut totals = TestCounts::default();
    let mut incomplete = Vec::new();

    for (index, path) in exercises.iter().enumerate() {
        let name = path.file_name()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.display().to_string());

        print!("[{:>2}/{total}] Testing {name:<23} ... ", index + 1);
        io::stdout().flush().map_err(|e| e.to_string())?;
        let exercise_start = Instant::now();

        // Run each project's own Cargo.toml and tests/*.rs. Keep ignored
        // tests enabled so partial Exercism solutions cannot appear complete.
        let mut command = Command::new("cargo");
        command.current_dir(path)
            .env("CARGO_TERM_COLOR", "never")
            .arg("test")
            .arg("--tests")
            .arg("--no-fail-fast");

        if options.all_features {
            command.arg("--all-features");
        }
        command.args(["--", "--include-ignored"]);

        let result = command.output();
        let (status, counts, stdout, stderr) = match result {
            Ok(output) => {
                let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
                let stderr = String::from_utf8_lossy(&output.stderr).into_owned();
                let counts = parse_results(&stdout);

                let status = if !output.status.success() {
                    if counts.failed > 0 { "FAIL" } else { "ERROR" }
                } else if counts.failed > 0 || counts.ignored > 0 {
                    "INCOMPLETE"
                } else if counts.passed == 0 {
                    "NO TESTS"
                } else {
                    "PASS"
                };

                (status, counts, stdout, stderr)
            }
            Err(e) => ("ERROR", TestCounts::default(), String::new(), e.to_string()),
        };

        totals.add(&counts);
        if status == "PASS" {
            completed += 1;
        } else {
            incomplete.push(name.clone());
        }

        println!(
            "{status:<10} {:>3} passed | {:>3} failed | {:>3} ignored | {:.2}s",
            counts.passed, counts.failed, counts.ignored,
            exercise_start.elapsed().as_secs_f64()
        );
        println!("       Checked:   {}", progress_bar(index + 1, total));
        println!("       Completed: {}\n", progress_bar(completed, total));

        if status != "PASS" || options.verbose {
            if !stdout.trim().is_empty() {
                println!("--- {name}: test output ---\n{}", stdout.trim_end());
            }
            if !stderr.trim().is_empty() {
                println!("--- {name}: Cargo diagnostics ---\n{}", stderr.trim_end());
            }
            println!();
        }
    }

    println!("==================== SUMMARY ====================");
    println!("Local exercises: {}", progress_bar(completed, total));

    if let Some(track_total) = options.track_total {
        println!("All Exercises:   {}", progress_bar(completed, track_total));
        println!("Exercises not present locally: {}", track_total - total);
    } else {
        println!("All Exercises:   Not configured (set TRACK_TOTAL in CI or use --track-total N)");
    }

    println!("Completed exercises:   {completed}");
    println!("Incomplete exercises:  {}", incomplete.len());
    println!("Individual tests:      {} passed, {} failed, {} ignored",
        totals.passed, totals.failed, totals.ignored);
    println!("Total elapsed time:    {:.2}s", start.elapsed().as_secs_f64());

    if !incomplete.is_empty() {
        println!("Needs attention:       {}", incomplete.join(", "));
    }

    Ok(completed == total)
}

fn main() {
    match parse_options() {
        Ok(None) => usage(),
        Ok(Some(options)) => match run(options) {
            Ok(true) => {}
            Ok(false) => process::exit(1),
            Err(e) => {
                eprintln!("Error: {e}");
                process::exit(2);
            }
        },
        Err(e) => {
            eprintln!("Error: {e}");
            usage();
            process::exit(2);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_multiple_test_binaries() {
        let output = "running 0 tests\n\
            test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out\n\
            running 10 tests\n\
            test result: FAILED. 8 passed; 1 failed; 1 ignored; 0 measured; 0 filtered out\n\
            test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out";
        assert_eq!(
            parse_results(output),
            TestCounts { passed: 11, failed: 1, ignored: 1 }
        );
    }

    #[test]
    fn handles_compilation_failure_without_test_results() {
        assert_eq!(parse_results(""), TestCounts::default());
    }

    #[test]
    fn displays_progress() {
        assert!(progress_bar(5, 20).ends_with("5/20 (25.0%)"));
        assert!(progress_bar(0, 0).ends_with("0/0 (0.0%)"));
    }
}

