use std::path::PathBuf;

/// Where Riwaq keeps its settings and the pictures people add.
/// `RIWAQ_HOME` overrides it, for tests and portable installs.
pub fn home() -> PathBuf {
    if let Some(p) = std::env::var_os("RIWAQ_HOME") {
        return p.into();
    }
    let var = |k: &str| std::env::var_os(k).map(PathBuf::from);
    #[cfg(target_os = "windows")]
    // not "Riwaq": that is where the installer puts the program itself
    let base = var("LOCALAPPDATA").map(|p| p.join("io.github.mirza-n-islam.riwaq"));
    #[cfg(target_os = "macos")]
    let base = var("HOME").map(|p| p.join("Library/Application Support/Riwaq"));
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let base = var("XDG_DATA_HOME")
        .or_else(|| var("HOME").map(|p| p.join(".local/share")))
        .map(|p| p.join("riwaq"));
    base.unwrap_or_else(|| std::env::temp_dir().join("riwaq"))
}

pub fn state_file() -> PathBuf {
    home().join("state.json")
}
pub fn status_file() -> PathBuf {
    home().join("status.json")
}
/// The last weather, only there when the weather widget has been on.
pub fn weather_file() -> PathBuf {
    home().join("weather.json")
}
/// How far the dhikr counter is. Apart from the settings, because the window and the service both count.
pub fn dhikr_file() -> PathBuf {
    home().join("dhikr.json")
}
/// Pictures the person added themselves. They never leave this folder.
pub fn own_dir() -> PathBuf {
    home().join("own")
}
/// Composed wallpapers that were handed to the operating system.
pub fn screen_dir() -> PathBuf {
    home().join("screen")
}
