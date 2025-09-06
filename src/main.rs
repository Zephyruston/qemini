use anyhow::{Result, anyhow};
use clap::Parser;
use colored::*;
use std::fs;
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
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    println!();
    println!("{}", "Qemini Bulk Renamer".bold().cyan());
    println!("======================");
    println!();
    println!("Running with config: {:?}", cli);
    println!();

    if cli.to != "qwen" && cli.to != "gemini" {
        return Err(anyhow!("Invalid direction. Must be 'qwen' or 'gemini'."));
    }

    let target_dirs = ["extensions", "commands"];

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
