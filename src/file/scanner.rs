use std::fs;
use std::path::Path;

pub fn scan_directory(directory: &Path) -> Result<(), Box<dyn std::error::Error>> {
    
    let entries = fs::read_dir(directory)?;

    for entry in entries {
        let entry = entry?;
        let path = entry.path();

        println!("Found entry: {:?}", path);
        file::process_video(&path)?;
    }
    Ok(())
}
