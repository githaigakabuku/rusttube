pub mod metadata;
pub mod verification;

use std::path::Path;

pub fn process_video(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    if verification::validate_video(path) {
        println!("Valid video file: {:?}", path);
        metadata::inspect_file_metadata(path.to_str().unwrap())?;
    } else {
        println!("Invalid video file: {:?}", path);
    }
    Ok(())
}
