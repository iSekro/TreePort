use std::{
    io::Write,
    process::{Command, Stdio},
};
use treeport::scan;
fn rules(data: &[u8]) -> Vec<String> {
    scan(data, None)["issues"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x["rule"].as_str().unwrap().to_owned())
        .collect()
}
#[test]
fn clean() {
    assert!(rules("café/one two\0COM10\0auxiliary.txt\0.config".as_bytes()).is_empty())
}
#[test]
fn devices() {
    for name in ["AUX.txt", "Nul.x.y", "Lpt²", "com1", "con .bin", "prn"] {
        assert_eq!(rules(name.as_bytes()), ["device"])
    }
}
#[test]
fn suffix() {
    assert_eq!(rules(b"dir./a\0dir./b\0z "), ["suffix", "suffix"])
}
#[test]
fn invalid() {
    assert_eq!(rules(b"a:b\0x\ny\0z\\q"), ["character"; 3])
}
#[test]
fn casing() {
    assert_eq!(rules(b"Lib/a\0lib/b"), ["case"])
}
#[test]
fn mixed() {
    assert_eq!(rules(b"lib\0LIB/b"), ["file-directory"])
}
#[test]
fn bytes() {
    assert_eq!(rules(b"abc\xff"), ["encoding"])
}
#[test]
fn length() {
    assert_eq!(rules("💻".repeat(128).as_bytes()), ["component"]);
    assert_eq!(
        scan("💻".as_bytes(), Some(1))["issues"][0]["rule"],
        "budget"
    )
}
#[test]
fn sorted() {
    assert_eq!(scan(b"b\0B\0b", None), scan(b"B\0b", None))
}
#[test]
fn flags() {
    let out = Command::new(env!("CARGO_BIN_EXE_treeport"))
        .args(["--rev", "--help"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(2))
}
#[test]
fn git_tree() {
    let dir = std::env::temp_dir().join(format!(
        "treeport-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    std::fs::create_dir(&dir).unwrap();
    let git = |args: &[&str], input: &str| {
        let mut p = Command::new("git")
            .args(args)
            .current_dir(&dir)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        p.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
        let o = p.wait_with_output().unwrap();
        assert!(o.status.success());
        String::from_utf8(o.stdout).unwrap().trim().to_owned()
    };
    git(&["init", "-q"], "");
    let hash = git(&["hash-object", "-w", "--stdin"], "sample");
    let tree = git(
        &["mktree"],
        &format!(
            "100644 blob {hash}\tAUX.txt\n100644 blob {hash}\tApp.rs\n100644 blob {hash}\tapp.rs\n"
        ),
    );
    let out = Command::new(env!("CARGO_BIN_EXE_treeport"))
        .current_dir(&dir)
        .args(["--rev", &tree, "--json"])
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1));
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(report["issues"].as_array().unwrap().len(), 2);
    assert!(!dir.join("App.rs").exists());
    std::fs::remove_dir_all(dir).unwrap();
}
