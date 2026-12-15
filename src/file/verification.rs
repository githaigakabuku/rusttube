pub fn is_supported_video(path: &std::path::Path) ->  bool{
    let extension = path.extension().and_then(|ext| ext.to_str())
        .map(|ext| ext.to_lowercase());

    match extension {
        Some(ext)  => matches!(
        ext.as_str(),
        "mp4" | "mov" | "webm"
        ),
        None => false,

                    }
    }