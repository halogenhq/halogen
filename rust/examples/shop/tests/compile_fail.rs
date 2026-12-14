//! The samples the compiler rejects, which the docs include from `tests/compile_fail`,
//! fail with the errors their `.stderr` holds.

#[test]
fn the_rejected_samples_fail_to_compile() {
    // The rejections are rustc's diagnostics, which change between toolchains; CI's
    // pinned one checks them.
    if std::env::var_os("HALOGEN_SKIP_COMPILE_FAIL").is_none_or(|skip| skip.is_empty()) {
        trybuild::TestCases::new().compile_fail("tests/compile_fail/**/*.rs");
    }
}
