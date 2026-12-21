// SPDX-License-Identifier: GPL-3.0-or-later
#[test]
fn malformed_transfer_is_rejected_before_opening_the_sysroot() {
    for count in [0, 1, 2, 3, 5] {
        let result = std::process::Command::new(std::env::var_os("ALCARD_TEST_HELPER").unwrap())
            .arg("pull-progress")
            .args(vec!["invalid"; count])
            .output()
            .unwrap();
        assert!(!result.status.success());
        assert!(String::from_utf8_lossy(&result.stderr).contains("REPO REMOTE"));
    }
}

#[test]
fn helper_advertises_checksum_verification_during_local_pulls() {
    let out = std::process::Command::new(std::env::var_os("ALCARD_TEST_HELPER").unwrap())
        .arg("alcard-capabilities")
        .output()
        .unwrap();
    assert!(out.status.success());
    assert!(String::from_utf8(out.stdout)
        .unwrap()
        .split_whitespace()
        .any(|capability| capability == "verified-pull-progress"));
}
