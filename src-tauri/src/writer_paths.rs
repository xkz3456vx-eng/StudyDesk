use std::io;
use std::path::{Path, PathBuf};

pub const ABSENT: &str = "Moteur Writer intégré introuvable. Vérifiez le paquet StudyDesk.";

pub fn program(exe: &Path) -> io::Result<PathBuf> {
    #[cfg(target_os = "macos")]
    if let Some(contents) = exe.parent().and_then(Path::parent)
        && contents.ends_with("Contents")
    {
        return Ok(contents.join("Helpers/LibreOffice.app/Contents/MacOS"));
    }
    // Seulement pour le développement hors paquet.
    if cfg!(debug_assertions)
        && let Some(path) = std::env::var_os("STUDYDESK_OFFICE_DIR").map(PathBuf::from)
        && path.is_absolute()
    {
        return Ok(path);
    }
    exe.parent()
        .map(|p| p.join("libreoffice/program"))
        .ok_or_else(|| io::Error::other(ABSENT))
}

pub fn library(program: &Path) -> io::Result<PathBuf> {
    let folders = [program.to_path_buf(), program.join("../Frameworks")];
    for folder in folders {
        for name in ["sofficeapp", "mergedlo"] {
            let path = folder.join(
                std::env::consts::DLL_PREFIX.to_owned() + name + std::env::consts::DLL_SUFFIX,
            );
            if path.is_file() && (name == "mergedlo" || path.metadata()?.len() > 1000) {
                return Ok(path);
            }
        }
    }
    Err(io::Error::other(ABSENT))
}
