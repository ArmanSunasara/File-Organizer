# File Organizer (Rust)

A simple Rust command-line program that organizes files inside a folder by extension.

## What It Does

The program scans a target folder and moves files into category subfolders:

- `Images`: `jpg`, `png`
- `Documents`: `pdf`, `docx`, `txt`
- `Videos`: `mp4`, `mkv`
- `Others`: everything else

## Project Structure

```text
.
├── Cargo.toml
├── README.md
└── src
	└── main.rs
```
## Setup

1. Open `src/main.rs`.
2. Update the folder path in `main()`:

```rust
let folder_path = "Path/to/your/folder";
```

Replace it with an absolute path, for example:

```rust
let folder_path = "/home/your-user/Downloads";
```

## Run

From the project root:

```bash
cargo run
```

## Example Output

```text
Moved: "photo1.jpg"
Moved: "notes.txt"
Moved: "movie.mp4"
```

## Notes

- The program creates category folders automatically if they do not exist.
- Existing files with the same name in destination folders may cause rename errors.
- The current implementation only checks file extensions and does not inspect file content.

## Extend File Categories

You can add more extensions by editing the `match extension` block in `src/main.rs`.

Example:

```rust
let target_folder = match extension {
	"jpg" | "png" | "jpeg" | "gif" => "Images",
	"pdf" | "docx" | "txt" | "md" => "Documents",
	"mp4" | "mkv" | "mov" => "Videos",
	_ => "Others",
};
```
