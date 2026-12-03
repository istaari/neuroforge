use std::{
    env,
    ffi::OsStr,
    path::Path,
    process::{Command, exit},
};

fn main() {
    let mut arguments = env::args_os().skip(1);
    if arguments.next().as_deref() != Some(OsStr::new("checks")) || arguments.next().is_some() {
        eprintln!("Run `cargo xtask checks` from the workspace root.");
        exit(2);
    }

    let cargo = env::var_os("CARGO").unwrap_or_else(|| "cargo".into());
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let checks: &[&[&str]] = &[
        &["build", "--workspace"],
        &["fmt", "--all", "--", "--check"],
        &[
            "clippy",
            "--workspace",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ],
        &["test", "--workspace"],
    ];

    for arguments in checks {
        let command = arguments.join(" ");
        eprintln!("cargo {command}");

        match Command::new(&cargo)
            .args(*arguments)
            .current_dir(&workspace)
            .status()
        {
            Ok(status) if status.success() => {}
            Ok(status) => exit(status.code().unwrap_or(1)),
            Err(error) => {
                eprintln!("Could not start `cargo {command}`. {error}");
                exit(1);
            }
        }
    }
}
