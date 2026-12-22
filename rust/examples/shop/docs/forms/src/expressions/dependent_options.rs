//! The samples of docs/forms/conditional-fields.md.

pub mod load_options_another_fields {
    //#region forms/expressions/dependent-options-1
    use halogen::form::{Form, Select, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Customer, CustomerPolicy};

    #[halogen::resource(
        model = Customer,
        policy = CustomerPolicy,
        record_title_attribute = Customer::name
    )]
    impl halogen::ResourceHooks for CustomerResource {
        fn form(form: Form<Customer>) -> Form<Customer> {
            form.columns(2).components((
                TextInput::new(Customer::name).required().max_length(255),
                TextInput::new(Customer::email).email().required().unique(),
                Select::new(Customer::country)
                    .options(COUNTRIES.map(|country| (country, country)))
                    .searchable()
                    .required(),
                Select::new(Customer::region)
                    .label("State, province or territory")
                    .options_with(Customer::country, regions),
            ))
        }

        fn table(table: Table<Customer>) -> Table<Customer> {
            table.columns((TextColumn::new(Customer::name).searchable(),))
        }
    }

    /// The countries the shop ships to.
    const COUNTRIES: [&str; 5] =
        ["Australia", "Canada", "Germany", "Japan", "United States"];

    /// The regions the shop ships to in `country`, or none where an address names none.
    async fn regions(
        country: String,
    ) -> laravel::Result<Vec<(&'static str, &'static str)>> {
        let regions: &[&str] = match country.as_str() {
            "Australia" => &["ACT", "NSW", "NT", "QLD", "SA", "TAS", "VIC", "WA"],
            "Canada" => &[
                "AB", "BC", "MB", "NB", "NL", "NS", "NT", "NU", "ON", "PE", "QC", "SK",
                "YT",
            ],
            "United States" => &["AL", "AK", "AZ", "CA", "CO", "FL", "NY", "TX", "WA"],
            _ => &[],
        };
        Ok(regions.iter().map(|region| (*region, *region)).collect())
    }
    //#endregion forms/expressions/dependent-options-1
}

pub mod query_database_options {
    //#region forms/expressions/dependent-options-2
    use crate::models::Category;

    /// The categories under `parent`, by name.
    async fn subcategories(parent: i64) -> laravel::Result<Vec<(i64, String)>> {
        let categories = Category::query()
            .filter(Category::parent_id.eq(parent))
            .order_by(Category::name.asc())
            .get()
            .await?;
        Ok(categories
            .into_iter()
            .map(|category| (category.id, category.name))
            .collect())
    }
    //#endregion forms/expressions/dependent-options-2
}

pub mod depend_several_fields {
    //#region forms/expressions/dependent-options-3
    use halogen::form::{Form, Select};
    use serde::{Deserialize, Serialize};

    #[derive(halogen::Input, Serialize, Deserialize)]
    pub struct ShippingInput {
        country: String,
        region: String,
        carrier: Option<String>,
    }
    async fn carriers(
        (country, region): (String, String),
    ) -> laravel::Result<Vec<(&'static str, &'static str)>> {
        let options = match (country.as_str(), region.as_str()) {
            ("Canada", "ON" | "QC") => {
                vec![("standard", "Standard"), ("express", "Express")]
            }
            _ => vec![("standard", "Standard")],
        };
        Ok(options)
    }

    pub fn form(form: Form<ShippingInput>) -> Form<ShippingInput> {
        form.components((Select::new(ShippingInput::carrier)
            .options_with((ShippingInput::country, ShippingInput::region), carriers),))
    }
    //#endregion forms/expressions/dependent-options-3
}
