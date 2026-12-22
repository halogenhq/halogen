//! The samples of docs/reference/configuration.md.

pub mod plugins_config_section {
    //#region reference/configuration/1
    use laravel::config::Section;

    /// The settings of the shop's Stock alerts plugin.
    #[derive(Clone, Section)]
    pub struct StockAlertsConfig {
        /// An active product runs low below this many units.
        #[env("STOCK_ALERTS_THRESHOLD", default = 10)]
        pub threshold: i32,
    }
    //#endregion reference/configuration/1
}
