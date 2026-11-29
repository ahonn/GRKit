//! The camera snapshot (a phone record): each saved camera's last list of Looks and of
//! recipes, as the camera sent them, so the Film Looks and Recipes tabs show
//! them while no camera is connected. A connection replaces them whole; they
//! are read-only.
//!
//! `<root>/<camera>/looks.json` and `recipes.json` hold the answers of
//! `GET /v1/looks` and `GET /v1/recipes` (parsed again with
//! `parse_looks` and `parse_recipes`), and `saved` the time of the last one
//! in seconds since 1970.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::Result;

use super::write_atomic;

/// What a snapshot keeps of a camera.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Looks,
    Recipes,
}

/// The directory of the snapshots under the app's data directory.
pub const DIR: &str = "snapshots-v1";

/// What the phone last read of one camera.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Saved {
    pub looks: Option<Vec<u8>>,
    pub recipes: Option<Vec<u8>>,
    /// Seconds since 1970 of the last answer.
    pub saved: Option<u64>,
}

pub fn root(data_dir: &Path) -> PathBuf {
    data_dir.join(DIR)
}

/// The directory of a camera: its peripheral ID, with only letters, digits,
/// and dashes. A directory that names the camera in another case (an ID
/// saved before IDs were upper case) is renamed to it.
fn camera_dir(root: &Path, camera: &str) -> PathBuf {
    let name: String = camera
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let dir = root.join(&name);
    if !dir.exists()
        && let Ok(entries) = fs::read_dir(root)
        && let Some(other) = entries.flatten().find(|entry| {
            entry
                .file_name()
                .to_string_lossy()
                .eq_ignore_ascii_case(&name)
        })
    {
        let _ = fs::rename(other.path(), &dir);
    }
    dir
}

fn file(kind: Kind) -> &'static str {
    match kind {
        Kind::Looks => "looks.json",
        Kind::Recipes => "recipes.json",
    }
}

/// Save the answer `body` of `kind` for `camera`.
pub fn write(root: &Path, camera: &str, kind: Kind, body: &[u8], now: u64) -> Result<()> {
    let dir = camera_dir(root, camera);
    write_atomic(&dir.join(file(kind)), body)?;
    fs::write(dir.join("saved"), now.to_string())?;
    Ok(())
}

/// What the phone has of `camera`.
pub fn read(root: &Path, camera: &str) -> Saved {
    let dir = camera_dir(root, camera);
    Saved {
        looks: fs::read(dir.join(file(Kind::Looks))).ok(),
        recipes: fs::read(dir.join(file(Kind::Recipes))).ok(),
        saved: fs::read_to_string(dir.join("saved"))
            .ok()
            .and_then(|text| text.trim().parse().ok()),
    }
}

/// Forget `camera`'s snapshot.
pub fn remove(root: &Path, camera: &str) {
    let _ = fs::remove_dir_all(camera_dir(root, camera));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_snapshot_is_replaced_and_removed() {
        let root = std::env::temp_dir().join(format!("grkit-snapshot-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let camera = "AB:CD/../x";
        assert_eq!(read(&root, camera), Saved::default());
        write(&root, camera, Kind::Looks, b"[1]", 5).unwrap();
        write(&root, camera, Kind::Looks, b"[2]", 6).unwrap();
        let saved = read(&root, camera);
        assert_eq!(
            (saved.looks.as_deref(), saved.saved),
            (Some(&b"[2]"[..]), Some(6))
        );
        assert!(camera_dir(&root, camera).starts_with(&root));
        remove(&root, camera);
        assert_eq!(read(&root, camera), Saved::default());
        // A directory in another case is the same camera's.
        write(&root, "ab-cd", Kind::Looks, b"[3]", 7).unwrap();
        assert_eq!(read(&root, "AB-CD").looks.as_deref(), Some(&b"[3]"[..]));
        assert!(root.join("AB-CD").exists());
        let _ = fs::remove_dir_all(&root);
    }
}
