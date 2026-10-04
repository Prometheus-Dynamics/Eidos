#[test]
fn param_derive_compile_tests() {
    let tests = trybuild::TestCases::new();
    tests.pass("tests/ui/pass/op_params.rs");
    tests.compile_fail("tests/ui/fail/missing_default.rs");
    tests.compile_fail("tests/ui/fail/range_on_enum.rs");
    tests.compile_fail("tests/ui/fail/op_params_on_enum.rs");
    tests.compile_fail("tests/ui/fail/variant_with_fields.rs");
    tests.compile_fail("tests/ui/fail/unknown_argument.rs");
}
