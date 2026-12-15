//! The install of a bundle in the place of the earlier one.
//!
//! The folder of the app stays the same folder: the install moves its `Contents` out and the
//! staged `Contents` in. The Dock and each other link of macOS find a folder by its identity,
//! not by its name: after an install that renamed the folder, the Dock started the earlier
//! version.
//!
//! Each move is a rename, one step of the file system: the folder holds the old contents
//! or the new ones, never a mix. A copy over the old bundle could stop in the middle.

use std::io;
use std::path::{Path, PathBuf};

use super::bundle::APP;

/// The one folder of a bundle of macOS.
const CONTENTS: &str = "Contents";
/// The earlier contents in the staged bundle, until the new ones are in their place.
const EARLIER: &str = "Earlier";

/// Moves the contents of a staged bundle into the destination folder and gives the path of the
/// app. The staged bundle must be on the same volume, so that each step is a rename. The
/// earlier contents go away after the new ones are in their place; after an error, they are
/// back.
pub fn install(staged: &Path, destination: &Path) -> io::Result<PathBuf> {
    if !staged.join(CONTENTS).is_dir() {
        return Err(io::Error::new(io::ErrorKind::NotFound, format!("no bundle at {}", staged.display())));
    }
    let app = destination.join(APP);
    if !exists(&app)? {
        std::fs::rename(staged, &app)?;
        return Ok(app);
    }
    let (contents, earlier) = (app.join(CONTENTS), staged.join(EARLIER));
    // An install that stopped between its two moves left an app folder with no contents.
    let had_contents = exists(&contents)?;
    if had_contents {
        std::fs::rename(&contents, &earlier)?;
    }
    if let Err(error) = std::fs::rename(staged.join(CONTENTS), &contents) {
        if had_contents {
            std::fs::rename(&earlier, &contents)?;
        }
        return Err(error);
    }
    std::fs::remove_dir_all(staged)?;
    Ok(app)
}

/// True for a path that exists. A link that points to nothing exists too.
fn exists(path: &Path) -> io::Result<bool> {
    match std::fs::symlink_metadata(path) {
        Ok(_) => Ok(true),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(false),
        Err(error) => Err(error),
    }
}
