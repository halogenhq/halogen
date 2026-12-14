// The samples of docs/rust/resources/definition.md, which no target compiles.

//#region resources/definition/3
impl OrderResource {
    /// Agents read the orders and run Mark as shipped, never the notes.
    fn mcp() -> McpAccess<Self> {
        McpAccess::read()
            .action::<MarkAsShipped>()
            .without_fields([Order::notes])
            .description("The shop's orders, which the team ships.")
    }

    /// Scripts read the orders; the API opens nothing by default.
    fn api() -> ApiAccess<Self> {
        ApiAccess::read().without_fields([Order::notes])
    }
}
//#endregion resources/definition/3
