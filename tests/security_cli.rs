use std::process::Command;
#[test]
fn cloud_without_consent_fails_before_network() {
    let result = Command::new(env!("CARGO_BIN_EXE_ai-book-translator"))
        .args(["translate", "--engine", "gemini", "--model", "test-model"])
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("--allow-cloud"));
}
#[test]
fn local_dangerous_endpoint_rejected() {
    let result = Command::new(env!("CARGO_BIN_EXE_ai-book-translator"))
        .args([
            "translate",
            "--engine",
            "ollama",
            "--model",
            "test",
            "--local-url",
            "http://169.254.169.254",
        ])
        .output()
        .unwrap();
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("--allow-remote-ollama"));
}
