use std::process::Command;
#[test]
fn strips_all_known_credentials() {
    let mut command = Command::new("unused");
    for k in security_core::SECRET_NAMES {
        command.env(k, "synthetic-test-value");
    }
    security_core::strip_secrets(&mut command);
    for k in security_core::SECRET_NAMES {
        assert!(command
            .get_envs()
            .any(|(name, value)| name == std::ffi::OsStr::new(k) && value.is_none()));
    }
}
#[test]
fn rejects_unapproved_secret_name() {
    assert!(security_core::allowed_secret("PATH").is_err());
}
