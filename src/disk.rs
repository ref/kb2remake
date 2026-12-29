//! Files on the disk: the folder that the system has for the data of a program. In a
//! browser `web.rs` stands in for this.

use std::fs;
use std::path::PathBuf;

fn folder() -> PathBuf {
    // Tests keep their games elsewhere.
    if let Some(folder) = std::env::var_os("KB2REMAKE_SAVES") {
        return folder.into();
    }
    data_folder(std::env::consts::OS, |name| std::env::var_os(name).map(PathBuf::from))
}

/// `~/Library/Application Support/kb2remake` on a Mac, `%APPDATA%\kb2remake` on Windows
/// and `~/.local/share/kb2remake` elsewhere. Without any of them, `saves` where the
/// game was started.
fn data_folder(system: &str, variable: impl Fn(&str) -> Option<PathBuf>) -> PathBuf {
    // The standard of the Linux desktops wants a path that is not whole ignored.
    let whole = |name: &str| variable(name).filter(|path| path.has_root());
    let home = |rest: &str| whole("HOME").map(|home| home.join(rest));
    let data = match system {
        "macos" => home("Library/Application Support"),
        "windows" => whole("APPDATA"),
        _ => whole("XDG_DATA_HOME").or_else(|| home(".local/share")),
    };
    data.map_or("saves".into(), |data| data.join("kb2remake"))
}

pub fn write(file: &str, text: &str) -> Result<(), String> {
    fs::create_dir_all(folder()).map_err(|e| e.to_string())?;
    // A crash in the middle must not spoil the old file.
    let draft = folder().join("draft.tmp");
    fs::write(&draft, text).map_err(|e| e.to_string())?;
    fs::rename(&draft, folder().join(file)).map_err(|e| e.to_string())
}

pub fn read(file: &str) -> Result<String, String> {
    fs::read_to_string(folder().join(file)).map_err(|e| e.to_string())
}

pub fn exists(file: &str) -> bool {
    folder().join(file).exists()
}

/// The newest first.
pub fn files() -> Vec<String> {
    let Ok(files) = fs::read_dir(folder()) else { return vec![] };
    let mut names: Vec<_> = files
        .flatten()
        .filter_map(|f| Some((f.metadata().ok()?.modified().ok()?, f.file_name().into_string().ok()?)))
        .collect();
    names.sort();
    names.into_iter().rev().map(|(_, name)| name).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_system_has_its_own_folder() {
        let folder = |system, known: &[(&str, &str)]| {
            data_folder(system, |name| known.iter().find(|k| k.0 == name).map(|k| k.1.into()))
        };
        let home = ("HOME", "/home/anna");
        assert_eq!(folder("macos", &[home]), PathBuf::from("/home/anna/Library/Application Support/kb2remake"));
        assert_eq!(folder("linux", &[home]), PathBuf::from("/home/anna/.local/share/kb2remake"));
        assert_eq!(folder("linux", &[home, ("XDG_DATA_HOME", "/data")]), PathBuf::from("/data/kb2remake"));
        assert_eq!(folder("linux", &[home, ("XDG_DATA_HOME", "")]), folder("linux", &[home]));
        assert_eq!(folder("windows", &[("APPDATA", "/roaming")]), PathBuf::from("/roaming/kb2remake"));
        assert_eq!(folder("windows", &[]), PathBuf::from("saves"));
    }
}
