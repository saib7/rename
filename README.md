# MP3 File Batch Renamer

A Rust utility for renaming MP3 files in a directory to a sequential numerical format (1.mp3, 2.mp3, 3.mp3, etc.).

## Features

- **Safe Operation**: Preview all rename operations before execution
- **User Confirmation**: Requires explicit user approval before making changes
- **Error Handling**: Robust error handling with detailed feedback
- **Conflict Detection**: Checks for existing files to prevent overwrites
- **Progress Reporting**: Real-time feedback during rename operations
- **Unicode Support**: Handles complex filenames including Bengali/Unicode characters

## Usage

### Prerequisites
- Rust compiler (rustc) and Cargo package manager
- MP3 files in a `Data` directory relative to the script location

### Running the Script

1. **Compile and run using Cargo (recommended):**
   ```bash
   cargo run
   ```

2. **Compile and run manually:**
   ```bash
   rustc file_renamer.rs -o file_renamer
   ./file_renamer
   ```

### Expected Directory Structure
```
rename/
├── Cargo.toml
├── file_renamer.rs
├── README.md
└── Data/
    ├── complex_filename_1.mp3
    ├── complex_filename_2.mp3
    └── ...
```

## How It Works

1. **Discovery**: Scans the `Data` directory for all MP3 files
2. **Sorting**: Alphabetically sorts files for consistent numbering
3. **Preview**: Shows what each file will be renamed to
4. **Confirmation**: Asks for user approval before proceeding
5. **Execution**: Renames files with detailed progress feedback
6. **Summary**: Reports success/failure statistics

## Example Output

```
🎵 MP3 File Batch Renamer
========================
Target Directory: ./Data

📁 Found 89 MP3 files

📋 Preview of rename operations:
--------------------------------------------------------------------------------
  1. 49। হুমায়ূন আহমেদ। রহস্যময় গল্প।Bangla Audio Book।Humayun Ahmed... → 1.mp3
  2. অতিথি। হুমায়ূন আহমেদ। রহস্যময় গল্প।Bangla Audio Book।Humayun Ah... → 2.mp3
  3. অন্তরার বাবা। হুমায়ূন আহমেদ। রহস্যময় গল্প।Bangla Audio Book।Hum... → 3.mp3
  ...
--------------------------------------------------------------------------------

❓ Do you want to proceed with renaming these files? (y/N): y

🔄 Starting rename operations...

✅ 49। হুমায়ূন আহমেদ। রহস্যময় গল্প।Bangla Audio B... → 1.mp3
✅ অতিথি। হুমায়ূন আহমেদ। রহস্যময় গল্প।Bangla Audio... → 2.mp3
...

📊 Operation Summary:
  ✅ Successfully renamed: 89
  📁 Total files processed: 89
🎉 All files have been successfully renamed!
```

## Safety Features

- **Non-destructive Preview**: See all changes before they happen
- **Confirmation Required**: Must explicitly type 'y' or 'yes' to proceed
- **Conflict Prevention**: Won't overwrite existing files
- **Graceful Error Handling**: Continues processing even if some files fail
- **Detailed Logging**: Clear success/failure reporting for each file

## Technical Details

- **Language**: Rust (2021 edition)
- **Dependencies**: Standard library only (no external crates)
- **File Handling**: Uses `std::fs` for safe file operations
- **Unicode Support**: Full UTF-8 support for complex filenames
- **Error Recovery**: Individual file failures don't stop the entire process

## Customization

To modify the behavior, edit these constants in `file_renamer.rs`:

```rust
const TARGET_DIRECTORY: &str = "./Data";  // Change target directory
const FILE_EXTENSION: &str = ".mp3";      // Change file extension filter
```

## License

This is a utility script provided as-is for educational and practical purposes.
