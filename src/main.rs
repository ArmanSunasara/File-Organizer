use std::fs;
use std::path::Path;

fn main() {
    let folder_path = "Path/to/your/folder"; // yaha apna folder path daalo

    let entries = fs::read_dir(folder_path).expect("Folder read nahi hua");

    for entry in entries {
        let entry = entry.unwrap();
        let path = entry.path();

        if path.is_file() {
            let extension = path.extension()
                .and_then(|ext| ext.to_str())
                .unwrap_or("");

            let target_folder = match extension {
                "jpg" | "png" => "Images",
                "pdf" | "docx" | "txt" => "Documents",
                "mp4" | "mkv" => "Videos",
                _ => "Others",
            };

            let new_dir = format!("{}/{}", folder_path, target_folder);
            fs::create_dir_all(&new_dir).unwrap();

            let file_name = path.file_name().unwrap();
            let new_path = Path::new(&new_dir).join(file_name);

            fs::rename(&path, &new_path).unwrap();

            println!("Moved: {:?}", file_name);
        }
    }
}