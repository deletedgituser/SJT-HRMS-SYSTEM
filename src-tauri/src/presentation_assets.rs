pub struct PresentationAsset {
    pub path: &'static str,
    pub mime: &'static str,
    pub bytes: &'static [u8],
}

pub const SIMULATION_EXERCISE: &str = "SIMULATION_EXERCISE";
pub const SIMULATION_COMPLETE: &str = "SIMULATION_COMPLETE";

pub fn get(kind: &str) -> Option<&'static PresentationAsset> {
    match kind {
        SIMULATION_EXERCISE => Some(&PresentationAsset {
            path: "builtin/simulation-exercise",
            mime: "video/mp4",
            bytes: include_bytes!("media/assets/simulation-exercise.mp4"),
        }),
        SIMULATION_COMPLETE => Some(&PresentationAsset {
            path: "builtin/simulation-complete",
            mime: "video/mp4",
            bytes: include_bytes!("media/assets/simulation-complete.mp4"),
        }),
        _ => None,
    }
}

pub fn from_path(path: &str) -> Option<&'static PresentationAsset> {
    [SIMULATION_EXERCISE, SIMULATION_COMPLETE]
        .into_iter()
        .filter_map(get)
        .find(|asset| asset.path == path)
}

pub fn url(kind: &str) -> Option<String> {
    let asset = get(kind)?;
    #[cfg(target_os = "windows")]
    {
        Some(format!("http://sjt-media.localhost/{}", asset.path))
    }
    #[cfg(not(target_os = "windows"))]
    {
        Some(format!("sjt-media://localhost/{}", asset.path))
    }
}
