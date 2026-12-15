// Copyright 2017-2022 Matthias Krüger. See the COPYRIGHT
// file at the top-level directory of this distribution.
//
// Licensed under the Apache License, Version 2.0 <LICENSE-APACHE or
// http://www.apache.org/licenses/LICENSE-2.0> or the MIT license
// <LICENSE-MIT or http://opensource.org/licenses/MIT>, at your
// option. This file may not be copied, modified, or distributed
// except according to those terms.

// note: to make debug prints work:
// cargo test -- --nocapture
#[path = "../src/test_helpers.rs"]
mod test_helpers;

use crate::test_helpers::bin_path;
use std::process::Command;

#[test]
#[cfg_attr(feature = "offline_tests", ignore)]
fn no_rustup_installed_toolchain() {
    // run it on the fake cargo cache dir
    let cargo_cache = Command::new(bin_path())
        .arg("toolchain")
        .env("RUSTUP_HOME", "/tmp/this/dir/does/not/exist")
        .output();
    assert!(cargo_cache.is_ok(), "cargo cache toolchain failed to run");
    let cc_output = &cargo_cache.unwrap();
    let cc_stdout = String::from_utf8_lossy(&cc_output.stdout).into_owned();
    // we need to get the actual path to fake cargo home dir and make it an absolute path
    let cc_stderr = String::from_utf8_lossy(&cc_output.stderr).into_owned();

    assert_eq!(cc_stdout, "");

    assert_eq!(
        cc_stderr,
        "Could not find any toolchains installed via rustup!\n"
    );
}

#[cfg(unix)]
#[test]
fn skips_a_dangling_toolchain_without_losing_valid_toolchains() {
    use std::{fs, os::unix::fs::symlink};

    let tmp = tempfile::tempdir().unwrap();
    let toolchains = tmp.path().join("toolchains");
    let stable = toolchains.join("installed-stable");
    let linked_target = tmp.path().join("custom");
    fs::create_dir_all(&stable).unwrap();
    fs::create_dir(&linked_target).unwrap();
    fs::write(stable.join("payload"), b"stable").unwrap();
    fs::write(linked_target.join("payload"), b"custom").unwrap();
    symlink(linked_target, toolchains.join("linked-custom")).unwrap();
    symlink(
        tmp.path().join("missing"),
        toolchains.join("dangling-custom"),
    )
    .unwrap();

    let output = Command::new(env!("CARGO_BIN_EXE_cargo-cache"))
        .arg("toolchain")
        .env("RUSTUP_HOME", tmp.path())
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(output.status.success(), "{stderr}");
    assert!(stdout.contains("installed-stable"), "{stdout}");
    assert!(stdout.contains("linked-custom"), "{stdout}");
    assert!(!stdout.contains("dangling-custom"), "{stdout}");
    assert!(stderr.contains("dangling-custom"), "{stderr}");
}
