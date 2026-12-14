//! The samples of docs/rust/reference/configuration.md.

pub mod plugins_config_section {
    //#region reference/configuration/1
    use laravel::config::Section;

    /// The settings of the shop's reviews plugin.
    #[derive(Clone, Section)]
    pub struct ReviewsConfig {
        /// How many reviews a product's page lists.
        #[env("REVIEWS_PER_PAGE", default = 20)]
        pub per_page: u32,
    }
    //#endregion reference/configuration/1
}
