use anyhow::{Result, anyhow};
use clap::{CommandFactory, Parser};
use clap_complete::{Shell, generate};
use colored::*;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// A CLI tool to bulk rename "Gemini" to "Qwen" and vice-versa.
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
struct Cli {
    /// The direction of the rename. Accepts "qwen" or "gemini".
    #[arg(short, long, value_name = "DIRECTION", default_value = "qwen")]
    to: String,

    /// Perform a dry run without actually modifying any files.
    #[arg(long)]
    dry_run: bool,

    /// Custom directories to process. If provided, overrides default directories.
    #[arg(long, value_name = "DIRECTORY", num_args = 1..)]
    dir: Option<Vec<String>>,

    /// Generate completion scripts for the specified shell.
    #[arg(long = "completions", value_name = "SHELL")]
    completions: Option<Shell>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // Handle completions generation
    if let Some(shell) = cli.completions {
        let mut cmd = Cli::command();
        print_completions(shell, &mut cmd);
        return Ok(());
    }

    println!();
    println!("{}", "Qemini Bulk Renamer".bold().cyan());
    println!("======================");
    println!();
    println!("Running with config: {:?}", cli);
    println!();

    if cli.to != "qwen" && cli.to != "gemini" {
        return Err(anyhow!("Invalid direction. Must be 'qwen' or 'gemini'."));
    }

    // Determine target directories based on CLI arguments
    let target_dirs = if let Some(ref dirs) = cli.dir {
        // Use custom directories if provided
        dirs.clone()
    } else {
        // Use default directories
        vec![
            "extensions".to_string(),
            "commands".to_string(),
            "scripts".to_string(),
            "templates".to_string(),
        ]
    };

    for dir in &target_dirs {
        let dir_path = PathBuf::from(dir);
        if !dir_path.exists() {
            println!("Directory '{}' not found, skipping.", dir.yellow());
            continue;
        }

        // We collect the paths first to avoid issues with renaming files while iterating.
        let entries: Vec<_> = WalkDir::new(dir_path)
            .into_iter()
            .filter_map(|e| e.ok())
            .collect();

        for entry in entries {
            if entry.file_type().is_file() {
                process_file(entry.path(), &cli)?;
            }
        }
    }

    if cli.dry_run {
        println!();
        println!("{}", "Dry run complete. No files were modified.".green());
    } else {
        println!();
        println!("{}", "Bulk rename complete.".green());
    }

    Ok(())
}

fn print_completions(shell: Shell, cmd: &mut clap::Command) {
    generate(shell, cmd, cmd.get_name().to_string(), &mut io::stdout());
}

fn process_file(path: &Path, cli: &Cli) -> Result<()> {
    // First, process the content
    let (from_upper, to_upper, from_lower, to_lower, from_all_caps, to_all_caps) =
        if cli.to == "qwen" {
            ("Gemini", "Qwen", "gemini", "qwen", "GEMINI", "QWEN")
        } else {
            ("Qwen", "Gemini", "qwen", "gemini", "QWEN", "GEMINI")
        };

    if let Ok(content) = fs::read_to_string(path)
        && (content.contains(from_upper)
            || content.contains(from_lower)
            || content.contains(from_all_caps))
    {
        let new_content = content
            .replace(from_upper, to_upper)
            .replace(from_lower, to_lower)
            .replace(from_all_caps, to_all_caps);

        if cli.dry_run {
            println!(
                "Would modify content in: {}",
                path.display().to_string().yellow()
            );
        } else {
            fs::write(path, new_content)?;
            println!(
                "Modified content in: {}",
                path.display().to_string().green()
            );
        }
    }

    // Second, process the filename
    let file_name = match path.file_name().and_then(|n| n.to_str()) {
        Some(name) => name,
        None => return Ok(()), // Skip if no filename
    };

    if file_name.contains(from_upper)
        || file_name.contains(from_lower)
        || file_name.contains(from_all_caps)
    {
        let new_file_name = file_name
            .replace(from_upper, to_upper)
            .replace(from_lower, to_lower)
            .replace(from_all_caps, to_all_caps);
        let new_path = path.with_file_name(new_file_name);

        if cli.dry_run {
            println!(
                "Would rename file: {} -> {}",
                path.display().to_string().yellow(),
                new_path.display().to_string().green()
            );
        } else {
            fs::rename(path, &new_path)?;
            println!("Renamed file: {} -> {}", path.display(), new_path.display());
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_string_replacement() {
        // Test Qwen to Gemini
        let content = "This is a Gemini test with gemini and GEMINI";
        let expected = "This is a Qwen test with qwen and QWEN";

        let result = content
            .replace("Gemini", "Qwen")
            .replace("gemini", "qwen")
            .replace("GEMINI", "QWEN");

        assert_eq!(result, expected);

        // Test reverse
        let content = "This is a Qwen test with qwen and QWEN";
        let expected = "This is a Gemini test with gemini and GEMINI";

        let result = content
            .replace("Qwen", "Gemini")
            .replace("qwen", "gemini")
            .replace("QWEN", "GEMINI");

        assert_eq!(result, expected);
    }

    #[test]
    fn test_cli_parsing() {
        use clap::CommandFactory;

        // Test that the CLI can be created and parsed
        let cmd = Cli::command();
        // This test just ensures the command can be created without panicking
        assert!(cmd.get_name() == "qemini");
    }
}
