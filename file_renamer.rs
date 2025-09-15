/*!
 * MP3 File Batch Renamer
 * 
 * This Rust script provides functionality to rename all MP3 files in a specified directory
 * to a sequential numerical format (1.mp3, 2.mp3, 3.mp3, etc.).
 * 
 * Author: Automated script generator
 * Purpose: Simplify complex file names to numerical sequence
 * Target: MP3 audio files in the Data directory
 */

use std::fs;
use std::path::{Path, PathBuf};
use std::io::{self, Write};

/// Configuration constants for the file renaming operation
const TARGET_DIRECTORY: &str = "./Data";
const FILE_EXTENSION: &str = ".mp3";

/**
 * Main application entry point
 * 
 * Orchestrates the entire file renaming process by:
 * 1. Collecting all MP3 files from the target directory
 * 2. Displaying preview of rename operations
 * 3. Requesting user confirmation
 * 4. Executing the rename operations with error handling
 */
fn main() {
    println!("🎵 MP3 File Batch Renamer");
    println!("========================");
    println!("Target Directory: {}", TARGET_DIRECTORY);
    println!();

    // Step 1: Discover and collect all MP3 files
    let mp3_files = match discover_mp3_files(TARGET_DIRECTORY) {
        Ok(files) => files,
        Err(e) => {
            eprintln!("❌ Error reading directory: {}", e);
            std::process::exit(1);
        }
    };

    if mp3_files.is_empty() {
        println!("ℹ️  No MP3 files found in the directory.");
        return;
    }

    println!("📁 Found {} MP3 files", mp3_files.len());
    println!();

    // Step 2: Display preview of rename operations
    display_rename_preview(&mp3_files);

    // Step 3: Get user confirmation before proceeding
    if !get_user_confirmation() {
        println!("❌ Operation cancelled by user.");
        return;
    }

    // Step 4: Execute the rename operations
    execute_rename_operations(&mp3_files);
}

/**
 * Discovers and collects all MP3 files in the specified directory
 * 
 * # Arguments
 * * `directory_path` - Path to the directory to scan for MP3 files
 * 
 * # Returns
 * * `Result<Vec<PathBuf>, io::Error>` - Vector of file paths or error
 * 
 * # Behavior
 * - Only includes files with .mp3 extension (case-insensitive)
 * - Sorts files alphabetically for consistent ordering
 * - Filters out directories and non-file entries
 */
fn discover_mp3_files(directory_path: &str) -> Result<Vec<PathBuf>, io::Error> {
    let dir_path = Path::new(directory_path);
    
    // Verify the directory exists
    if !dir_path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("Directory '{}' does not exist", directory_path)
        ));
    }

    if !dir_path.is_dir() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("'{}' is not a directory", directory_path)
        ));
    }

    let mut mp3_files = Vec::new();

    // Read directory entries and filter for MP3 files
    for entry in fs::read_dir(dir_path)? {
        let entry = entry?;
        let path = entry.path();

        // Only process regular files (not directories or symlinks)
        if path.is_file() {
            if let Some(extension) = path.extension() {
                // Case-insensitive extension matching
                if extension.to_string_lossy().to_lowercase() == "mp3" {
                    mp3_files.push(path);
                }
            }
        }
    }

    // Sort files alphabetically for consistent numbering
    mp3_files.sort();

    Ok(mp3_files)
}

/**
 * Displays a preview of all rename operations that will be performed
 * 
 * # Arguments
 * * `files` - Vector of file paths to be renamed
 * 
 * # Behavior
 * - Shows current filename and proposed new filename
 * - Limits display to first 10 files if more than 10 exist
 * - Uses 1-based indexing for user-friendly numbering
 */
fn display_rename_preview(files: &[PathBuf]) {
    println!("📋 Preview of rename operations:");
    println!("{:-<80}", "");

    let display_limit = if files.len() > 10 { 10 } else { files.len() };

    for (index, file_path) in files.iter().enumerate().take(display_limit) {
        let current_name = file_path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy();
        
        let new_name = format!("{}{}", index + 1, FILE_EXTENSION);
        
        println!("{:3}. {} → {}", 
                 index + 1, 
                 truncate_filename(&current_name, 60), 
                 new_name);
    }

    if files.len() > display_limit {
        println!("     ... and {} more files", files.len() - display_limit);
    }

    println!("{:-<80}", "");
    println!();
}

/**
 * Truncates long filenames for better display formatting
 * 
 * # Arguments
 * * `filename` - The filename to potentially truncate
 * * `max_length` - Maximum allowed length before truncation
 * 
 * # Returns
 * * `String` - The original filename or truncated version with "..."
 * 
 * # Note
 * This function properly handles UTF-8 character boundaries to avoid panics
 * when truncating strings containing Unicode characters (like Bengali text).
 */
fn truncate_filename(filename: &str, max_length: usize) -> String {
    if filename.chars().count() <= max_length {
        filename.to_string()
    } else {
        let truncate_at = max_length.saturating_sub(3);
        let truncated: String = filename.chars().take(truncate_at).collect();
        format!("{}...", truncated)
    }
}

/**
 * Prompts the user for confirmation before proceeding with rename operations
 * 
 * # Returns
 * * `bool` - true if user confirms, false if user cancels
 * 
 * # Behavior
 * - Accepts 'y', 'Y', 'yes', 'YES' as confirmation
 * - Any other input is treated as cancellation
 * - Handles IO errors gracefully
 */
fn get_user_confirmation() -> bool {
    print!("❓ Do you want to proceed with renaming these files? (y/N): ");
    io::stdout().flush().unwrap_or(());

    let mut input = String::new();
    match io::stdin().read_line(&mut input) {
        Ok(_) => {
            let response = input.trim().to_lowercase();
            matches!(response.as_str(), "y" | "yes")
        }
        Err(_) => {
            eprintln!("❌ Error reading user input");
            false
        }
    }
}

/**
 * Executes the actual file rename operations
 * 
 * # Arguments
 * * `files` - Vector of file paths to be renamed
 * 
 * # Behavior
 * - Renames each file to sequential number format (1.mp3, 2.mp3, etc.)
 * - Handles naming conflicts by checking if target name already exists
 * - Provides detailed feedback for each operation (success/failure)
 * - Continues processing even if individual operations fail
 * - Reports final statistics (success/failure counts)
 */
fn execute_rename_operations(files: &[PathBuf]) {
    println!("🔄 Starting rename operations...");
    println!();

    let mut success_count = 0;
    let mut failure_count = 0;

    for (index, file_path) in files.iter().enumerate() {
        let current_name = file_path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy();
        
        let new_filename = format!("{}{}", index + 1, FILE_EXTENSION);
        let new_path = file_path.parent().unwrap().join(&new_filename);

        // Check for potential naming conflicts
        if new_path.exists() && new_path != *file_path {
            eprintln!("⚠️  Skipping {}: Target file '{}' already exists", 
                     truncate_filename(&current_name, 40), new_filename);
            failure_count += 1;
            continue;
        }

        // Skip if the file already has the correct name
        if new_path == *file_path {
            println!("✅ {} (already correctly named)", new_filename);
            success_count += 1;
            continue;
        }

        // Perform the actual rename operation
        match fs::rename(file_path, &new_path) {
            Ok(_) => {
                println!("✅ {} → {}", 
                        truncate_filename(&current_name, 40), 
                        new_filename);
                success_count += 1;
            }
            Err(e) => {
                eprintln!("❌ Failed to rename {}: {}", 
                         truncate_filename(&current_name, 40), e);
                failure_count += 1;
            }
        }
    }

    // Display final operation statistics
    println!();
    println!("📊 Operation Summary:");
    println!("  ✅ Successfully renamed: {}", success_count);
    if failure_count > 0 {
        println!("  ❌ Failed operations: {}", failure_count);
    }
    println!("  📁 Total files processed: {}", files.len());
    
    if failure_count == 0 {
        println!("🎉 All files have been successfully renamed!");
    } else {
        println!("⚠️  Some operations failed. Please check the errors above.");
    }
}
