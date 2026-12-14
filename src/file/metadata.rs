use std::fs;
use std::path::Path;

pub fn inspect_file_metadata(file_path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let path = Path::new(file_path);
    let metadata = fs::metadata(path)?;

    println!("File: {}", file_path);
    println!("Is file: {}", metadata.is_file());
    println!("filename: {:?}", path.file_name().unwrap_or_default());

    println!("Is directory: {}", metadata.is_dir());
    println!("Size: {} bytes", metadata.len());
    println!("Permissions: {:?}", metadata.permissions());
    println!("Created: {:?}", metadata.created()?);
    println!("Modified: {:?}", metadata.modified()?);
    println!("Accessed: {:?}", metadata.accessed()?);

    Ok(())
}
