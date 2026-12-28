use crate::updates::UpdateError;
use crate::updates::extract_binary_from_archive;

use crate::tests::updater::common::make_zip_bytes;

#[test]
fn extracts_nested_binary_by_basename_from_zip() {
    let archive = make_zip_bytes(&[
        ("rustpad-plus-plus-0.9.0/README.md", b"readme"),
        ("rustpad-plus-plus-0.9.0/bin/rustpad-plus-plus.exe", b"binary"),
    ]);

    let extracted = extract_binary_from_archive(
        &archive,
        "rustpad-plus-plus-0.9.0-windows-x86_64.zip",
        "rustpad-plus-plus.exe",
    )
    .unwrap();

    assert_eq!(extracted, b"binary");
}

#[test]
fn binary_matching_is_case_insensitive_in_zip() {
    let archive = make_zip_bytes(&[("RUSTPAD-PLUS-PLUS.EXE", b"binary")]);

    let extracted = extract_binary_from_archive(&archive, "release.zip", "rustpad-plus-plus.exe").unwrap();

    assert_eq!(extracted, b"binary");
}

#[test]
fn missing_or_unsupported_zip_archives_report_archive_errors() {
    let archive = make_zip_bytes(&[("README.md", b"readme")]);

    match extract_binary_from_archive(&archive, "release.zip", "rustpad-plus-plus.exe") {
        Err(UpdateError::ArchiveError(message)) => assert!(message.contains("not found")),
        other => panic!("expected ArchiveError, got {other:?}"),
    }

    match extract_binary_from_archive(b"not a zip", "release.zip", "rustpad-plus-plus.exe") {
        Err(UpdateError::ArchiveError(_)) => {}
        other => panic!("expected ArchiveError, got {other:?}"),
    }

    match extract_binary_from_archive(&archive, "release.7z", "rustpad-plus-plus.exe") {
        Err(UpdateError::ArchiveError(message)) => {
            assert!(message.contains("unsupported archive format"));
        }
        other => panic!("expected ArchiveError, got {other:?}"),
    }
}
