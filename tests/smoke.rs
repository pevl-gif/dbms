use assert_cmd::Command;

#[test]
fn smoke() {
    let mut cmd = Command::cargo_bin("db-cli").unwrap();
    cmd.arg("--help").assert().success();
}
