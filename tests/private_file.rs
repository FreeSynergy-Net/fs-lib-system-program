//! The private file: modes, name, no link followed, gone after drop.
#![cfg(unix)]

use std::fs;
use std::os::unix::fs::{PermissionsExt as _, symlink};

use fs_lib_system_program::PrivateFile;

fn mode(path: &std::path::Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

#[test]
fn only_the_owner_reads_it_and_it_goes_with_the_value() {
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().join("a/files");
    let one = PrivateFile::write(&dir, "bin", b"bytes").unwrap();
    let two = PrivateFile::write(&dir, "bin", b"other").unwrap();
    let path = one.path().to_owned();
    assert!(path.is_absolute() && path.starts_with(&dir));
    assert_eq!(path.extension().unwrap(), "bin");
    assert_ne!(path, two.path());
    assert_eq!(fs::read(&path).unwrap(), b"bytes");
    assert_eq!((mode(&dir), mode(&path)), (0o700, 0o600));
    drop((one, two));
    assert!(!path.exists());
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 0);
}

#[test]
fn an_open_folder_is_closed_and_a_linked_one_refused() {
    let tmp = tempfile::tempdir().unwrap();
    let open = tmp.path().join("open");
    fs::create_dir(&open).unwrap();
    fs::set_permissions(&open, fs::Permissions::from_mode(0o777)).unwrap();
    let file = PrivateFile::write(&open, "bin", b"x").unwrap();
    assert_eq!(mode(&open), 0o700);
    drop(file);
    let planted = tmp.path().join("planted");
    symlink(&open, &planted).unwrap();
    assert!(PrivateFile::write(&planted, "bin", b"x").is_err());
    assert_eq!(fs::read_dir(&open).unwrap().count(), 0);
}

#[test]
fn a_suffix_never_becomes_a_path_and_a_failure_leaves_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    for bad in ["", "a/b", "../x", "a.b"] {
        assert!(PrivateFile::write(tmp.path(), bad, b"x").is_err());
    }
    let taken = tmp.path().join("taken");
    fs::write(&taken, "a file, no folder").unwrap();
    assert!(PrivateFile::write(&taken, "bin", b"x").is_err());
    assert_eq!(fs::read_dir(tmp.path()).unwrap().count(), 1);
}
