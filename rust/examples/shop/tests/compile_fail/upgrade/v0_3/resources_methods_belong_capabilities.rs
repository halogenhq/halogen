//#region upgrade/0-3/11
use app::admin::resources::CustomerResource;
use halogen::Resource;

fn check_the_customer_import() {
    let customers = CustomerResource::new();
    let importer = customers.importer().expect("the customer import");
    assert_eq!(importer.names(), ["name", "email", "phone", "country"]);
}
//#endregion upgrade/0-3/11

fn main() {
    check_the_customer_import();
}
