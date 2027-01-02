//! Replays seeds/<target>/ through the fuzz properties on stable Rust: `cargo test`.

type Target = fn(&[u8]);

#[test]
fn seeds_replay() {
    let targets: [(&str, Target); 7] = [
        ("custom", gnarl_fuzz::custom),
        ("git", gnarl_fuzz::git),
        ("apache", gnarl_fuzz::apache),
        ("hg", gnarl_fuzz::hg),
        ("svn", gnarl_fuzz::svn),
        ("cvs_exp", gnarl_fuzz::cvs_exp),
        ("timeparse", gnarl_fuzz::timeparse),
    ];
    for (name, target) in targets {
        let dir = format!("{}/seeds/{name}", env!("CARGO_MANIFEST_DIR"));
        let mut count = 0;
        for entry in std::fs::read_dir(&dir).expect("seed directory") {
            let path = entry.expect("seed entry").path();
            target(&std::fs::read(&path).expect("seed file"));
            count += 1;
        }
        assert!(count > 0, "no seeds in {dir}");
    }
}
