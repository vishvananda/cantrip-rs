use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};

fn matches_pin(root: &Path, revision: &str) -> bool {
    root.join("data/mtgish.lines.ron").is_file()
        && root.join("data/oracle.json").is_file()
        && Command::new("git")
            .arg("-C")
            .arg(root)
            .args(["rev-parse", "HEAD"])
            .output()
            .is_ok_and(|output| {
                output.status.success()
                    && String::from_utf8_lossy(&output.stdout).trim() == revision
            })
}

fn fixture_root() -> PathBuf {
    let revision = include_str!("Cargo.toml")
        .lines()
        .find_map(|line| {
            line.trim_start()
                .strip_prefix("mtgish-source =")?
                .split_once("rev = \"")?
                .1
                .split('"')
                .next()
        })
        .expect("mtgish-source must pin a Git revision");
    if let Some(root) = env::var_os("MTGISH_SOURCE_ROOT").map(PathBuf::from) {
        if matches_pin(&root, revision) {
            return root.canonicalize().unwrap();
        }
    }
    // Cargo checks out the full repository for the Git dependency. Its
    // tracked corpus comes from the same revision as the linked producer.
    let cargo_home = env::var_os("CARGO_HOME")
        .map(PathBuf::from)
        .or_else(|| {
            env::var_os("HOME")
                .or_else(|| env::var_os("USERPROFILE"))
                .map(|home| PathBuf::from(home).join(".cargo"))
        })
        .expect("locate the Cargo home or set MTGISH_SOURCE_ROOT");
    if let Ok(checkouts) = fs::read_dir(cargo_home.join("git/checkouts")) {
        for entry in checkouts.flatten() {
            if entry.file_name().to_string_lossy().starts_with("mtgish-") {
                let root = entry.path().join(&revision[..7]);
                if matches_pin(&root, revision) {
                    return root.canonicalize().unwrap();
                }
            }
        }
    }
    panic!("MTGish fixtures for {revision} unavailable; set MTGISH_SOURCE_ROOT to that checkout");
}

fn main() {
    println!("cargo:rerun-if-env-changed=MTGISH_SOURCE_ROOT");
    let root = fixture_root();
    println!("cargo:rustc-env=MTGISH_SOURCE_ROOT={}", root.display());

    let tests = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap()).join("tests");
    println!("cargo:rerun-if-changed={}", tests.display());
    // MTGish owns its parser, lowering, and migration tests. This suite runs
    // the cases that pass Source through the Cantrip backend.
    let mut modules: Vec<_> = fs::read_dir(&tests)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.extension().is_some_and(|ext| ext == "rs")
                && path
                    .file_stem()
                    .unwrap()
                    .to_string_lossy()
                    .starts_with("cantrip_")
        })
        .collect();
    modules.sort();
    let harness: String = modules
        .iter()
        .map(|path| {
            format!(
                "#[path = {:?}]\nmod {};\n",
                path,
                path.file_stem().unwrap().to_str().unwrap(),
            )
        })
        .collect();
    fs::write(
        PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("source_cases.rs"),
        harness,
    )
    .unwrap();
}
