//! Built-in calibrations for known panoramic cameras, plus the bundled AI model.

use std::path::PathBuf;

/// `(file name, calibration JSON)` in the order the UI buttons use.
const CAMERAS: [(&str, &str); 3] = [
    (
        "Reolink Duo 2.json",
        include_str!("../camaras/reolink-duo2.json"),
    ),
    (
        "Reolink Duo 3.json",
        include_str!("../camaras/reolink-duo3.json"),
    ),
    ("GoPro Max.json", include_str!("../camaras/gopro-max.json")),
];

/// UI index of the GoPro Max, used after preparing its video.
pub(crate) const GOPRO_MAX: i32 = 2;

/// Write a fresh copy of a built-in calibration to the user data folder and return its path.
///
/// Rewritten on every selection so a corner edit saved for one venue never leaks into the next.
pub(crate) fn install(index: usize) -> Result<PathBuf, String> {
    let (name, json) = CAMERAS.get(index).ok_or("Cámara desconocida")?;
    let dirs = directories::ProjectDirs::from("", "", "reco")
        .ok_or("No hay carpeta de datos del usuario")?;
    let folder = dirs.data_local_dir().join("cameras");
    std::fs::create_dir_all(&folder).map_err(|e| format!("No se pudo crear {folder:?}: {e}"))?;
    let path = folder.join(name);
    std::fs::write(&path, json).map_err(|e| format!("No se pudo escribir {path:?}: {e}"))?;
    Ok(path)
}

/// The AI model shipped with the installer, if this build has one.
pub(crate) fn bundled_model() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let folder = exe.parent()?;
    ["models/yolo26n.onnx", "../Resources/models/yolo26n.onnx"]
        .iter()
        .map(|relative| folder.join(relative))
        .find_map(|path| path.is_file().then(|| path.canonicalize().unwrap_or(path)))
        .map(strip_verbatim)
}

/// Windows canonical paths start with `\\?\`, which some native loaders reject.
fn strip_verbatim(path: PathBuf) -> PathBuf {
    match path.to_str().and_then(|text| text.strip_prefix(r"\\?\")) {
        Some(plain) if !plain.starts_with("UNC") => PathBuf::from(plain),
        _ => path,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn built_in_cameras_are_valid_single_panoramas() {
        for (name, json) in CAMERAS {
            let folder = tempfile::tempdir().unwrap();
            let path = folder.path().join(name);
            std::fs::write(&path, json).unwrap();
            let cal = reco_core::calibration::Calibration::from_file(&path).unwrap();
            assert_eq!(cal.projection.camera_count(), 1, "{name}");
        }
    }
}
