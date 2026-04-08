use assert_cmd::Command;
use tempfile::tempdir;

#[test]
fn init_and_doctor() {
    let dir = tempdir().unwrap();
    let db = dir.path().join("db");

    Command::cargo_bin("db-cli").unwrap()
        .args(["init", "--db"])
        .arg(&db)
        .assert()
        .success();

    Command::cargo_bin("db-cli").unwrap()
        .args(["doctor", "--db"])
        .arg(&db)
        .assert()
        .success();
}
