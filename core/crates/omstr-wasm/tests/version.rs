#[test]
fn core_version_is_the_workspace_version() {
    assert_eq!(omstr_wasm::core_version(), "0.1.0");
}
