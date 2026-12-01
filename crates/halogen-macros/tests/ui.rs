#[test]
fn ui() {
    let cases = trybuild::TestCases::new();
    cases.pass("tests/ui/pass/*.rs");
    // The expected errors carry the compiler's and laravel-rust's wording, which changes between
    // releases, so CI compares them on one leg, with a pinned toolchain and the locked dependencies.
    if std::env::var_os("HALOGEN_SKIP_COMPILE_FAIL").is_none_or(|skip| skip.is_empty()) {
        cases.compile_fail("tests/ui/*.rs");
    }
}
