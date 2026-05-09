#[test]
fn operation_metadata_compile_tests() {
    let tests = trybuild::TestCases::new();
    tests.pass("tests/ui/pass/operation_metadata.rs");
    tests.compile_fail("tests/ui/fail/unsupported_lifecycle.rs");
    tests.compile_fail("tests/ui/fail/unsupported_format.rs");
    tests.compile_fail("tests/ui/fail/unsupported_optimization.rs");
    tests.compile_fail("tests/ui/fail/invalid_owner.rs");
}
