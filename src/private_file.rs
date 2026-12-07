//! Pattern: RAII guard - a file that exists as long as its value ([`PrivateFile`]).
//! Windows: not ported; [`PrivateFile::write`] says so and writes nothing.

use std::io;
use std::path::Path;

use tempfile::TempPath;

/// A file only its owner can read, to be handed to a program; dropping the value removes it.
///
/// It protects against other users, not against a process of the same user, which can still swap the file while a prompt
/// is open.
#[derive(Debug)]
pub struct PrivateFile(TempPath);

impl PrivateFile {
    /// Writes `bytes` into a new file in `dir`. The folder gets mode 0700 and must not be a link; the file gets mode 0600,
    /// a random name that ends in `.<suffix>`, is created exclusively and has an absolute path.
    ///
    /// # Errors
    /// `io::Error`; nothing of this call stays behind then. `InvalidInput`: `suffix` is not plain letters and digits.
    /// `Unsupported` on Windows.
    #[cfg(unix)]
    pub fn write(dir: &Path, suffix: &str, bytes: &[u8]) -> io::Result<Self> {
        use std::fs;
        use std::io::Write as _;
        use std::os::unix::fs::{DirBuilderExt as _, PermissionsExt as _};

        if suffix.is_empty() || !suffix.bytes().all(|b| b.is_ascii_alphanumeric()) {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "bad-suffix"));
        }
        // Absolute, so the program reads a path and never takes the file for a name.
        let dir = std::path::absolute(dir)?;
        fs::DirBuilder::new()
            .recursive(true)
            .mode(0o700)
            .create(&dir)?;
        if !fs::symlink_metadata(&dir)?.is_dir() {
            return Err(io::Error::other("the folder is a link"));
        }
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o700))?;
        let mut file = tempfile::Builder::new()
            .prefix("handover-")
            .suffix(&format!(".{suffix}"))
            .permissions(fs::Permissions::from_mode(0o600))
            .tempfile_in(&dir)?;
        file.write_all(bytes)?;
        file.flush()?;
        // closes the file; the path still removes it when dropped
        Ok(Self(file.into_temp_path()))
    }

    /// Windows is not ported.
    ///
    /// # Errors
    /// Always `Unsupported`; nothing is written.
    #[cfg(not(unix))]
    pub fn write(_dir: &Path, _suffix: &str, _bytes: &[u8]) -> io::Result<Self> {
        Err(io::Error::new(
            io::ErrorKind::Unsupported,
            "unsupported-on-windows{private-file}",
        ))
    }

    /// Where the file is.
    #[must_use]
    pub fn path(&self) -> &Path {
        &self.0
    }
}
