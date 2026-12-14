//! The test samples of docs/rust/upgrade/0-3.md.

mod resources_methods_belong_capabilities_2 {
    //#region upgrade/0-3/12
    use app::admin::resources::CustomerResource;
    use halogen::ResourceImports;

    #[test]
    fn the_customer_import_maps_four_columns() {
        let customers = CustomerResource::new();
        let importer = customers.importer().expect("the customer import");
        assert_eq!(importer.names(), ["name", "email", "phone", "country"]);
    }
    //#endregion upgrade/0-3/12
}
