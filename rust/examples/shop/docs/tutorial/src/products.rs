//! The samples of docs/rust/tutorial/products.md.

pub mod products_categories_have_storage_3 {
    //#region tutorial/products/4
    use laravel::db::{Driver, Transaction};

    /// PostgreSQL's accent-insensitive search needs `unaccent`.
    pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
        if tx.driver() == Driver::Postgres {
            tx.query("CREATE EXTENSION IF NOT EXISTS unaccent")
                .statement()
                .await?;
        }
        Ok(())
    }
    //#endregion tutorial/products/4
}

pub mod models_carry_catalog_types {
    //#region tutorial/products/5
    use laravel::auth::policy;
    use laravel::db::Json;
    use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
    use laravel::numeric::Decimal;
    use laravel::str::Str;
    use laravel::time::Timestamp;
    use serde::{Deserialize, Serialize};

    use crate::models::{Category, User};

    /// Whether the store sells a product. Its label, color and icon are the same in the
    /// form's buttons and the list's badges.
    #[derive(
        Clone,
        Copy,
        Debug,
        PartialEq,
        Eq,
        Serialize,
        Deserialize,
        laravel::Enum,
        halogen::HasLabel,
        halogen::HasColor,
        halogen::HasIcon,
        halogen::HasOptions,
    )]
    #[serde(rename_all = "snake_case")]
    pub enum ProductStatus {
        /// Still being written up; the store doesn't show it.
        #[color(Gray)]
        #[icon(Pencil)]
        Draft,
        #[color(Success)]
        #[icon(CircleCheck)]
        Active,
        /// Kept for order history and hidden from the storefront.
        #[color(Warning)]
        #[icon(Archive)]
        Archived,
    }

    /// Something the shop sells, found by its slug in URLs, as in
    /// `/admin/products/aria-headphones/edit`.
    #[model(route_key = "slug")]
    pub struct Product {
        pub id: i64,
        pub category_id: i64,
        pub name: String,
        pub slug: String,
        /// The stock-keeping unit that the warehouse labels the product with.
        pub sku: String,
        /// The store page's description, as HTML.
        pub description: Option<String>,
        pub price: Decimal,
        /// The units on the shelf.
        #[default]
        pub stock: i32,
        #[default]
        pub status: ProductStatus,
        /// Shown on the store's home page.
        #[default]
        pub featured: bool,
        /// The paths of the product's photos on the `public` disk, the first of them its
        /// cover.
        pub images: Option<Json<Vec<String>>>,
        pub created_at: Timestamp,
        pub updated_at: Timestamp,

        #[belongs_to]
        pub category: BelongsTo<Category>,
    }

    /// Every member of the team keeps the catalog, until the next chapter narrows it.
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

        pub fn delete(_user: &User, _product: &Product) -> bool {
            true
        }
    }

    #[factory(Product)]
    pub struct ProductFactory;

    /// An active product, in stock.
    impl ProductFactory {
        fn definition(fake: &mut Faker) -> impl IntoCreate<Product> {
            let name = fake.words(3);
            create!(Product {
                category: Category::factory(),
                slug: name.slug(),
                sku: format!("SKU-{}", fake.unique().alphanumeric(6).to_uppercase()),
                name,
                price: fake.decimal(5..=500, 2),
                stock: fake.number(0..=100),
                status: ProductStatus::Active,
            })
        }
    }
    //#endregion tutorial/products/5
}

pub mod models_carry_catalog_types_2 {
    //#region tutorial/products/6
    use laravel::auth::policy;
    use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
    use laravel::str::Str;
    use laravel::time::Timestamp;

    use crate::models::{Product, User};

    /// A shelf of the catalog, such as Audio, or Headphones under it.
    #[model]
    pub struct Category {
        pub id: i64,
        pub parent_id: Option<i64>,
        pub name: String,
        pub slug: String,
        pub created_at: Timestamp,
        pub updated_at: Timestamp,

        #[belongs_to(foreign_key = "parent_id")]
        pub parent: BelongsTo<Option<Category>>,
        #[has_many]
        pub products: HasMany<Product>,
    }

    /// Every member of the team keeps the catalog, until the next chapter narrows it.
    pub struct CategoryPolicy;

    #[policy]
    impl CategoryPolicy {
        pub fn view_any(_user: &User) -> bool {
            true
        }

        pub fn create(_user: &User) -> bool {
            true
        }

        pub fn update(_user: &User, _category: &Category) -> bool {
            true
        }

        pub fn delete(_user: &User, _category: &Category) -> bool {
            true
        }
    }

    #[factory(Category)]
    pub struct CategoryFactory;

    impl CategoryFactory {
        fn definition(fake: &mut Faker) -> impl IntoCreate<Category> {
            let name = fake.unique().word();
            create!(Category {
                slug: name.slug(),
                name,
            })
        }
    }
    //#endregion tutorial/products/6
}

pub mod products_have_typed_form {
    //#region tutorial/products/9
    use halogen::form::{
        ContainerSize, Derive, FileUpload, Flex, Form, Group, Money, RichEditor,
        RichEditorTool, Section, Select, TextInput, Toggle, ToggleButtons,
    };
    use halogen::table::{SelectFilter, Table, TextColumn};
    use halogen::{HasColor, HasIcon, HasOptions, Icon};

    use crate::admin::Department;
    use crate::models::{Category, Product, ProductPolicy, ProductStatus};

    /// What `Derive::Slug` writes: lowercase letters, marks and digits of any script,
    /// between single dashes, as "Café Crème" gives `café-crème`.
    const SLUG: &str =
        r"^[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+(?:-[\p{Ll}\p{Lm}\p{Lo}\p{M}\p{N}]+)*$";

    /// The catalog. A product is written in a wide column beside an aside that keeps its
    /// status and its category in view.
    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        navigation_icon = Icon::Package,
        navigation_group = Department::Catalog,
        navigation_sort = 1,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            use RichEditorTool::*;

            form.components((Flex::new().from(ContainerSize::Xl3).schema((
                Group::new().schema((
                    Section::new("Details").columns(2).schema((
                        TextInput::new(Product::name).required().max_length(255),
                        TextInput::new(Product::slug)
                            .derive_from(Product::name, Derive::Slug)
                            .required()
                            .max_length(255)
                            .regex(SLUG)
                            .unique(),
                        RichEditor::new(Product::description)
                            .toolbar_buttons(&[
                                &[Bold, Italic, Link],
                                &[H2, H3, BulletList, OrderedList],
                                &[Undo, Redo],
                            ])
                            .column_span_full(),
                    )),
                    Section::new("Pricing & inventory").columns(3).schema((
                        TextInput::new(Product::price)
                            .prefix("$")
                            .required()
                            .min_value(0.0)
                            .mask(Money {
                                thousands: ',',
                                decimal: '.',
                                precision: 2,
                            }),
                        TextInput::new(Product::sku)
                            .label("SKU")
                            .required()
                            .max_length(32)
                            .unique(),
                        TextInput::new(Product::stock)
                            .min_value(0)
                            .default(0)
                            .suffix("units")
                            .helper_text("Reordered below 10 units."),
                    )),
                    Section::new("Media").schema((FileUpload::new(Product::images)
                        .hidden_label()
                        .image()
                        .disk("public")
                        .directory("products")
                        .reorderable()
                        .max_files(8),)),
                )),
                Group::new().without_grow().schema((
                    Section::new("Status").schema((
                        ToggleButtons::new(Product::status)
                            .options(ProductStatus::options())
                            .colors(ProductStatus::colors())
                            .icons(ProductStatus::icons())
                            .default(ProductStatus::Draft)
                            .grouped()
                            .hidden_label(),
                        Toggle::new(Product::featured)
                            .helper_text("Shown on the store's home page."),
                    )),
                    Section::new("Organization").schema((Select::tree(
                        Product::category_id,
                        Category::name,
                        Category::parent_id,
                    )
                    .label("Category")
                    .required(),)),
                )),
            )),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table
                .columns((
                    TextColumn::new(Product::name)
                        .description(Product::sku)
                        .sortable()
                        .searchable(),
                    TextColumn::relationship(Product::category, Category::name)
                        .label("Category"),
                    TextColumn::new(Product::price).money("USD").sortable(),
                    TextColumn::new(Product::stock).numeric(0).sortable(),
                    TextColumn::new(Product::status)
                        .badge()
                        .labels(ProductStatus::options())
                        .colors(ProductStatus::colors())
                        .sortable(),
                ))
                .filters((
                    SelectFilter::new(Product::status).options(ProductStatus::options()),
                    SelectFilter::relationship(Product::category, Category::name)
                        .label("Category"),
                ))
        }
    }
    //#endregion tutorial/products/9
}

pub mod categories_edit_modals_under {
    //#region tutorial/products/10
    use halogen::Icon;
    use halogen::form::{Derive, Form, Select, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::admin::Department;
    use crate::models::{Category, CategoryPolicy};

    /// The catalog's shelves, in a tree. A category is a few fields, so the list creates
    /// and edits them in its modal, with no page of their own.
    #[halogen::resource(
        model = Category,
        policy = CategoryPolicy,
        simple, // [!code ++]
        navigation_icon = Icon::FolderTree,
        navigation_group = Department::Catalog,
        navigation_sort = 2,
        record_title_attribute = Category::name
    )]
    impl halogen::ResourceHooks for CategoryResource {
        fn form(form: Form<Category>) -> Form<Category> {
            form.components((
                TextInput::new(Category::name).required().max_length(255),
                TextInput::new(Category::slug)
                    .derive_from(Category::name, Derive::Slug)
                    .required()
                    .max_length(255)
                    .unique(),
                Select::tree(Category::parent_id, Category::name, Category::parent_id) // [!code ++]
                    .label("Parent") // [!code ++]
                    .ignore_record(),
            ))
        }

        fn table(table: Table<Category>) -> Table<Category> {
            table.columns((
                TextColumn::new(Category::name).sortable().searchable(),
                TextColumn::relationship(Category::parent, Category::name)
                    .label("Parent")
                    .placeholder("Top level"),
                TextColumn::count(Category::products)
                    .label("Products")
                    .sortable(),
            ))
        }
    }
    //#endregion tutorial/products/10
}

pub mod categories_edit_modals_under_2 {
    use crate::admin::{dashboard, resources};
    //#region tutorial/products/11
    use halogen::{Colors, Icon, NavigationGroup, Panel};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    /// A group of the sidebar, which each resource joins by value.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, halogen::HasLabel)]
    pub enum Department {
        Catalog,
    }

    /// The shop's panel at `/admin`, where the team ships the orders and keeps the
    /// catalog.
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .brand_logo("/logo.svg")
            .dark_mode_brand_logo("/logo-dark.svg")
            .brand_logo_height("1.75rem")
            .favicon("/favicon.svg")
            .colors(Colors::new().primary("#3654d5"))
            .navigation_groups([
                NavigationGroup::new(Department::Catalog).icon(Icon::Store), // [!code ++]
            ])
            .dashboard::<dashboard::ShopDashboard>()
            .resource::<resources::ProductResource>() // [!code ++]
            .resource::<resources::CategoryResource>()
    }
    //#endregion tutorial/products/11
}
