// SPDX-License-Identifier: MIT

#[test]
fn dashboard_browser_regressions() {
    let output = std::process::Command::new("node")
        .args(["--test", "--test-timeout=10000"])
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/src/unit_tests/browser.test.cjs"
        ))
        .output()
        .expect("run dashboard browser tests with Node.js from the mise toolchain");
    assert!(
        output.status.success(),
        "dashboard browser tests failed:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}
