// CI-only synthetic fixture. Copied into security-core/examples on an isolated runner.
use anyhow::{ensure, Context, Result};

fn main() -> Result<()> {
    ensure!(
        std::env::var("ABT_ISOLATED_KEYRING_TEST").as_deref() == Ok("1"),
        "isolated fixture required"
    );
    const NAME: &str = "OPENAI_API_KEY";
    const V1: &str = "synthetic-abt-migration-v1";
    const V2: &str = "synthetic-abt-migration-v2";
    ensure!(
        std::env::var_os(NAME).is_none(),
        "environment credential override is forbidden in this fixture"
    );
    let mode = std::env::args().nth(1).context("missing fixture operation")?;
    match mode.as_str() {
        "write-v1" => security_core::store_secret(NAME, V1)?,
        "write-v2" => security_core::store_secret(NAME, V2)?,
        "read-v1" => ensure!(security_core::secret(NAME)?.as_str() == V1, "old value mismatch"),
        "read-v2" => ensure!(security_core::secret(NAME)?.as_str() == V2, "new value mismatch"),
        "delete" => security_core::delete_secret(NAME)?,
        "absent" => ensure!(security_core::secret(NAME).is_err(), "deleted entry unexpectedly readable"),
        _ => anyhow::bail!("unknown fixture operation"),
    }
    println!("ABT-SECRET-FIXTURE-PASS: {mode}");
    Ok(())
}
