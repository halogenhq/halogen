#[test]
fn ui_pass() {
    trybuild::TestCases::new().pass("tests/ui/pass/*.rs");
}

// The expected errors hold the compiler's and laravel-rust's wording, which CI compares only on the pinned toolchain
// with the committed lock file.
#[test]
fn ui_compile_fail() {
    trybuild::TestCases::new().compile_fail("tests/ui/*.rs");
}
