use std::{io, process::Command};

// Run in Cargo's scratch directory so the checkout's .env and real database
// cannot affect which startup path the binary takes.
fn stderr(args: &[&str], env: &[(&str, &str)]) -> io::Result<String> {
    let output = Command::new(env!("CARGO_BIN_EXE_nine-dev-tech"))
        .args(args)
        .current_dir(env!("CARGO_TARGET_TMPDIR"))
        .env_clear()
        .envs(env.iter().copied())
        .output()?;
    assert!(!output.status.success());
    Ok(String::from_utf8_lossy(&output.stderr).into_owned())
}

#[test]
fn invalid_configuration_fails_before_connecting() -> io::Result<()> {
    for (args, env, message) in [
        (
            &[][..],
            &[("HOST", "localhost")][..],
            "HOST must be an IP address",
        ),
        (
            &[],
            &[("PORT", "65536")],
            "PORT must be an integer from 1 to 65535",
        ),
        (&[], &[], "DATABASE_URL is required"),
        (&["migrate"], &[], "DATABASE_URL is required"),
        (
            &["migrate"],
            &[("DATABASE_URL", "mysql://localhost/db")],
            "DATABASE_URL must be a PostgreSQL URL",
        ),
        (
            &[],
            &[
                ("DATABASE_URL", "postgres://localhost/db"),
                ("DATABASE_MAX_CONNECTIONS", "0"),
            ],
            "DATABASE_MAX_CONNECTIONS must be a positive integer",
        ),
        (
            &["unknown"],
            &[],
            "usage: nine-dev-tech [migrate | admin create <username>]",
        ),
        (
            &["admin", "create", "name"],
            &[],
            "DATABASE_URL is required",
        ),
        (
            &[],
            &[
                ("DATABASE_URL", "postgres://localhost/db"),
                ("CSRF_ALLOWED_ORIGINS", "https://9dev.tech/"),
            ],
            "CSRF_ALLOWED_ORIGINS must be",
        ),
        (
            &[],
            &[
                ("DATABASE_URL", "postgres://localhost/db"),
                ("AUTH_CLIENT_IP_MODE", "unknown"),
            ],
            "AUTH_CLIENT_IP_MODE",
        ),
    ] {
        let stderr = stderr(args, env)?;
        assert!(stderr.contains(message), "{stderr}");
    }
    Ok(())
}
