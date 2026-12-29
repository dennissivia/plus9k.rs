use std::process::{Command, Output};

fn run(event: &str, token: &str) -> Output {
    Command::new(env!("CARGO_BIN_EXE_plus9k"))
        .env_clear()
        .env("GITHUB_EVENT_PATH", event)
        .env("GITHUB_TOKEN", token)
        .output()
        .unwrap()
}

#[test]
fn ordinary_comment_exits_successfully() {
    let result = run("tests/fixtures/comment.json", "test");
    assert!(result.status.success());
    assert!(String::from_utf8_lossy(&result.stdout).contains("Comment seems legit."));
}

#[test]
fn failed_reply_exits_with_an_error() {
    // A newline makes the authorization header invalid before any network I/O.
    let result = run("tests/fixtures/plus-one.json", "invalid\nheader");
    assert_eq!(result.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&result.stderr).contains("Request failed"));
}

#[test]
fn unreadable_event_exits_with_an_error() {
    let result = run("tests/fixtures/missing.json", "test");
    assert_eq!(result.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&result.stderr).contains("Cannot read GitHub event"));
}
