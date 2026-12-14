//! The test samples of docs/rust/extending/themes.md.

mod check_theme {
    mod acme_halogen_soft_theme {
        pub use app::docs::extending::themes::write_theme_crate::Soft;
    }
    //#region extending/themes/9
    use acme_halogen_soft_theme::Soft;
    use halogen::testing::assert_theme_conforms;
    use halogen_react::React;

    #[test]
    fn the_theme_conforms() {
        assert_theme_conforms::<Soft, React>();
    }
    //#endregion extending/themes/9
}
