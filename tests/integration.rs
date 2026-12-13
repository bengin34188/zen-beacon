use assert_cmd::Command;

#[test]
fn test_no_args() {
    Command::cargo_bin("zen_beacon")
        .unwrap()
        .assert()
        .success();
}