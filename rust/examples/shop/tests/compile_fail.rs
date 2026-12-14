//! The samples the compiler rejects, which the docs include from `tests/compile_fail`,
//! fail with the errors their `.stderr` holds.

#[test]
fn the_rejected_samples_fail_to_compile() {
    trybuild::TestCases::new().compile_fail("tests/compile_fail/**/*.rs");
}
