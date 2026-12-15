//! The samples of docs/rust/getting-started/quickstart.md.

pub mod products_have_database_table {
    //#region getting-started/quickstart/2
    use laravel::db::Transaction;

    pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
        tx.schema()
            .create("products", |table| {
                table.id();
                table.string("name");
                table.string("sku").length(32).unique();
                table.decimal("price", 10, 2);
                table.integer("stock").default(0);
                table.timestamps();
            })
            .await
    }
    //#endregion getting-started/quickstart/2
}

pub mod model_owns_deletion_rule {
    //#region getting-started/quickstart/4
    use laravel::auth::{Access, policy};
    use laravel::model::{Faker, IntoCreate, create, factory, model};
    use laravel::numeric::Decimal;
    use laravel::time::Timestamp;

    use crate::models::User;

    /// Something the shop sells.
    #[model]
    pub struct Product {
        pub id: i64,
        pub name: String,
        /// The stock-keeping unit that the warehouse labels the product with.
        pub sku: String,
        pub price: Decimal,
        /// The units on the shelf.
        #[default]
        pub stock: i32,
        pub created_at: Timestamp,
        pub updated_at: Timestamp,
    }

    /// Everyone in the panel keeps the catalog, and a product leaves it once it's sold
    /// out.
    pub struct ProductPolicy;

    #[policy]
    impl ProductPolicy {
        pub fn view_any(_user: &User) -> bool {
            true
        }

        pub fn create(_user: &User) -> bool {
            true
        }

        pub fn update(_user: &User, _product: &Product) -> bool {
            true
        }

        pub fn delete(_user: &User, product: &Product) -> Access {
            match product.stock {
                0 => Access::allow(),
                _ => Access::deny("Sell out a product before you delete it."),
            }
        }
    }

    #[factory(Product)]
    pub struct ProductFactory;

    impl ProductFactory {
        fn definition(fake: &mut Faker) -> impl IntoCreate<Product> {
            create!(Product {
                name: fake.words(3),
                sku: format!("SKU-{}", fake.unique().alphanumeric(6).to_uppercase()),
                price: fake.decimal(5..=500, 2),
            })
        }
    }
    //#endregion getting-started/quickstart/4
}

pub mod panel_has_form_searchable {
    //#region getting-started/quickstart/6
    use halogen::Icon;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        navigation_icon = Icon::Package,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((
                TextInput::new(Product::name).required().max_length(255),
                TextInput::new(Product::sku)
                    .label("SKU")
                    .required()
                    .max_length(32)
                    .unique(),
                TextInput::new(Product::price)
                    .prefix("$")
                    .required()
                    .min_value(0.0), // [!code ++]
                TextInput::new(Product::stock).min_value(0).suffix("units"),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((
                TextColumn::new(Product::name)
                    .description(Product::sku)
                    .sortable()
                    .searchable(),
                TextColumn::new(Product::price).money("USD").sortable(), // [!code ++]
                TextColumn::new(Product::stock).numeric(0).sortable(),
            ))
        }
    }
    //#endregion getting-started/quickstart/6
}
