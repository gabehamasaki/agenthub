use std::path::Path;

use super::process::windowless;

/// Runs `godot --version`, which is how the app knows the path is a working Godot.
pub fn godot_version(executable: &Path) -> Result<String, String> {
    let output = windowless(executable)
        .arg("--version")
        .output()
        .map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(format!("`--version` exited with {}", output.status));
    }
    let version = String::from_utf8_lossy(&output.stdout).trim().to_owned();
    if version.is_empty() {
        return Err("`--version` printed nothing".into());
    }
    Ok(version)
}
