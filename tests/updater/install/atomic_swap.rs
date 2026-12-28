use crate::updates::apply_binary_update;
use crate::updates::cleanup_old_binary_at;

use std::fs;
use tempfile::TempDir;

#[test]
fn applies_update_and_keeps_previous_binary_as_backup() {
    let dir = TempDir::new().unwrap();
    let target = dir.path().join("rustpad-plus-plus.exe");
    fs::write(&target, b"old-binary").unwrap();

    let backup = apply_binary_update(&target, b"new-binary").unwrap();

    assert_eq!(backup, dir.path().join("rustpad-plus-plus.exe.old"));
    assert_eq!(fs::read(&target).unwrap(), b"new-binary");
    assert_eq!(fs::read(&backup).unwrap(), b"old-binary");

    cleanup_old_binary_at(&target);
    assert!(!backup.exists());
    assert_eq!(fs::read(&target).unwrap(), b"new-binary");
}

#[test]
fn creates_missing_target_and_replaces_stale_backup_on_next_update() {
    let dir = TempDir::new().unwrap();
    let target = dir.path().join("rustpad-plus-plus");

    let backup = apply_binary_update(&target, b"v1").unwrap();
    assert_eq!(backup, dir.path().join("rustpad-plus-plus.old"));
    assert_eq!(fs::read(&target).unwrap(), b"v1");
    assert!(!backup.exists());

    fs::write(&backup, b"stale").unwrap();
    let backup = apply_binary_update(&target, b"v2").unwrap();
    assert_eq!(fs::read(&target).unwrap(), b"v2");
    assert_eq!(fs::read(&backup).unwrap(), b"v1");
}
