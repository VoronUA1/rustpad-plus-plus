use crate::updates::UpdateError;
use crate::updates::extract_binary_from_archive;

use crate::tests::updater::common::make_tar_gz_bytes;

#[test]
fn extracts_nested_binary_from_tar_gz_and_tgz() {
    let archive = make_tar_gz_bytes(&[
        ("rustpad-plus-plus-0.9.0/README.md", b"readme"),
        ("rustpad-plus-plus-0.9.0/bin/rustpad-plus-plus", b"binary"),
    ]);

    for name in ["rustpad-plus-plus-0.9.0-linux-x86_64.tar.gz", "rustpad-plus-plus-0.9.0-linux-x86_64.tgz"] {
        let extracted = extract_binary_from_archive(&archive, name, "rustpad-plus-plus").unwrap();
        assert_eq!(extracted, b"binary", "archive `{name}`");
    }
}

#[test]
fn missing_binary_or_corrupt_tar_reports_archive_errors() {
    let archive = make_tar_gz_bytes(&[("README.md", b"readme")]);

    match extract_binary_from_archive(&archive, "release.tar.gz", "rustpad-plus-plus") {
        Err(UpdateError::ArchiveError(message)) => {
            assert!(message.contains("not found in tar.gz"));
        }
        other => panic!("expected ArchiveError, got {other:?}"),
    }

    match extract_binary_from_archive(b"not gzip", "release.tar.gz", "rustpad-plus-plus") {
        Err(UpdateError::ArchiveError(_)) => {}
        other => panic!("expected ArchiveError, got {other:?}"),
    }
}
