// To test a different binary: SHELL_BIN=/path/to/shell cargo test

use std::env;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

struct TestDir {
    work: PathBuf,
    home: PathBuf,
}

fn setup(name: &str) -> TestDir {
    let root = env::temp_dir().join(format!("shell-test-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);

    let work = root.join("work");
    let home = root.join("home");
    fs::create_dir_all(work.join("sub")).unwrap();
    fs::create_dir_all(&home).unwrap();
    fs::write(work.join("a.txt"), "").unwrap();
    fs::write(work.join("b.txt"), "").unwrap();
    fs::write(work.join("main.rs"), "").unwrap();
    fs::write(work.join("sub/inner.txt"), "").unwrap();

    TestDir {
        work: work.canonicalize().unwrap(),
        home: home.canonicalize().unwrap(),
    }
}

fn shell_binary() -> String {
    match env::var("SHELL_BIN") {
        Ok(bin) => bin,
        Err(_) => env!("CARGO_BIN_EXE_rust-language-assignment").to_string(),
    }
}

fn run(dir: &TestDir, input: &str) -> String {
    let mut child = Command::new(shell_binary())
        .current_dir(&dir.work)
        .env("HOME", &dir.home)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("could not start the shell binary");

    let stdin = child.stdin.as_mut().unwrap();
    stdin.write_all(input.as_bytes()).unwrap();

    let output = child.wait_with_output().unwrap();
    String::from_utf8_lossy(&output.stdout).to_string()
}

fn sorted_lines(text: &str) -> Vec<&str> {
    let mut lines: Vec<&str> = text.lines().collect();
    lines.sort();
    lines
}

#[test]
fn pwd_prints_starting_directory() {
    let dir = setup("pwd");
    let output = run(&dir, "pwd\nexit\n");
    assert_eq!(output, format!("{}\n", dir.work.display()));
}

#[test]
fn cd_changes_directory() {
    let dir = setup("cd");
    let output = run(&dir, "cd sub\npwd\nexit\n");
    assert_eq!(output, format!("{}\n", dir.work.join("sub").display()));
}

#[test]
fn cd_to_missing_directory_fails_and_stays() {
    let dir = setup("cd-missing");
    let output = run(&dir, "cd nope\npwd\nexit\n");
    let lines: Vec<&str> = output.lines().collect();
    assert_eq!(lines.len(), 2);
    assert!(lines[0].starts_with("cd: nope"));
    assert_eq!(lines[1], dir.work.display().to_string());
}

#[test]
fn ls_lists_current_directory() {
    let dir = setup("ls");
    let output = run(&dir, "ls\nexit\n");
    assert_eq!(sorted_lines(&output), vec!["a.txt", "b.txt", "main.rs", "sub"]);
}

#[test]
fn ls_lists_given_directory() {
    let dir = setup("ls-dir");
    let output = run(&dir, "ls sub\nexit\n");
    assert_eq!(output, "inner.txt\n");
}

#[test]
fn alias_runs_its_command() {
    let dir = setup("alias");
    let output = run(&dir, "alias ll=ls sub\nll\nexit\n");
    assert_eq!(output, "inner.txt\n");
}

#[test]
fn stdout_redirects_to_file() {
    let dir = setup("stdout");
    let output = run(&dir, "echo hello > out.txt\nexit\n");
    assert_eq!(output, "");
    let file = fs::read_to_string(dir.work.join("out.txt")).unwrap();
    assert_eq!(file, "hello\n");
}

#[test]
fn stderr_redirects_to_file() {
    let dir = setup("stderr");
    let output = run(&dir, "cat nope 2> err.txt\nexit\n");
    assert_eq!(output, "");
    let file = fs::read_to_string(dir.work.join("err.txt")).unwrap();
    assert!(file.contains("nope"));
}

#[test]
fn star_and_tilde_are_expanded() {
    let dir = setup("expand");
    let output = run(&dir, "echo *.txt\necho ~\nexit\n");
    assert_eq!(output, format!("a.txt b.txt\n{}\n", dir.home.display()));
}

#[test]
fn chaining_with_semicolon_and_and() {
    let dir = setup("chain");
    let output = run(&dir, "false && echo skipped ; echo ran\nexit\n");
    assert_eq!(output, "ran\n");
}
