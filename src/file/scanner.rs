use std::fs;
use std::path::{Path , PathBuf};
use crate::file:verification;
pub fn scan_directory(directory: &Path) -> Result<Vec<PathBuf>, Box<dyn std::error::Error>> {
    let mut video_files = Vec::new();
    let entries = fs::read_dir(directory)?;

    for entry in entries {
        let entry = entry?;
        let path = entry.path();
        
        If verification::validate_video(&path) {
            println!("Found valid video file: {:?}", path);
            file::process_video(&path)?;
        } else {
            println!("Found invalid video file: {:?}", path);
        }
        println!("Found entry: {:?}", path);
        video_files.push(path);
        file::process_video(&path)?;
    }
    Ok(video_files)
}
