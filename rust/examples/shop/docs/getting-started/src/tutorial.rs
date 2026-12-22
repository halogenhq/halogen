//! The samples of docs/getting-started/quickstart.md and docs/tutorial/catalog.md.

pub mod products_have_database_table {
    //#region getting-started/tutorial/quickstart-2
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
    //#endregion getting-started/tutorial/quickstart-2
}

pub mod quickstart_model {
    //#region getting-started/tutorial/quickstart-4
    use laravel::model::{Faker, IntoCreate, create, factory, model};
    use laravel::numeric::Decimal;
    use laravel::time::Timestamp;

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
    //#endregion getting-started/tutorial/quickstart-4
}

pub mod quickstart_resource {
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        //#region getting-started/quickstart/form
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
                    .min_value(0.0),
                TextInput::new(Product::stock).min_value(0).suffix("units"),
            ))
        }
        //#endregion getting-started/quickstart/form

        //#region getting-started/quickstart/table
        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((
                TextColumn::new(Product::name)
                    .description(Product::sku)
                    .sortable()
                    .searchable(),
                TextColumn::new(Product::price).money("USD").sortable(),
                TextColumn::new(Product::stock).numeric(0).sortable(),
            ))
        }
        //#endregion getting-started/quickstart/table
    }
}

pub mod quickstart_policy {
    //#region getting-started/quickstart/policy
    use laravel::auth::{Access, policy};

    use crate::models::{Product, User};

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

        /// A product leaves the catalog once it has sold out.
        pub fn delete(_user: &User, product: &Product) -> Access {
            match product.stock {
                0 => Access::allow(),
                _ => Access::deny("Sell out a product before you delete it."),
            }
        }
    }
    //#endregion getting-started/quickstart/policy
}

pub mod every_user_has_role {
    //#region getting-started/tutorial/set-up-4
    use laravel::auth::{Authenticatable, RememberToken};
    use laravel::hash::PasswordHash;
    use laravel::model::{Faker, IntoCreate, create, factory, model};
    use laravel::time::Timestamp;
    use serde::{Deserialize, Serialize};

    /// What a member of the shop's team does, which decides what the panel lets them do.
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
        halogen::HasOptions,
    )]
    #[serde(rename_all = "snake_case")]
    pub enum Role {
        /// Runs the shop: the catalog, the customers and every order.
        Admin,
        /// Packs and ships the orders and looks after the customers, and reads the
        /// catalog.
        Staff,
    }

    /// A member of the shop's team, who logs in to the panel with their email and
    /// password.
    #[model]
    #[derive(Authenticatable)]
    pub struct User {
        pub id: i64,
        pub name: String,
        pub email: String,
        pub email_verified_at: Option<Timestamp>,
        #[serde(skip)]
        pub password: PasswordHash,
        #[serde(skip)]
        pub remember_token: Option<RememberToken>,
        pub role: Role, // [!code ++]
        pub created_at: Timestamp,
        pub updated_at: Timestamp,
    }

    impl User {
        pub fn is_admin(&self) -> bool {
            self.role == Role::Admin
        }
    }

    #[factory(User)]
    pub struct UserFactory;

    /// An admin, unless a state says otherwise.
    impl UserFactory {
        fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
            create!(User {
                name: fake.name(),
                email: fake.unique().email(),
                email_verified_at: laravel::now(),
                password: "password",
                role: Role::Admin, // [!code ++]
            })
        }

        pub fn staff(self) -> Self {
            self.state(|user, _| user.role(Role::Staff))
        }
    }
    //#endregion getting-started/tutorial/set-up-4
}

pub mod installer_registers_team_panel {
    //#region getting-started/tutorial/set-up-6
    use laravel::Application;
    use laravel::foundation::ApplicationBuilder;

    pub fn configure() -> ApplicationBuilder {
        Application::configure()
            // Keep the existing migrations, authentication, routing and middleware.
            .with_providers(|providers| {
                providers
                    .add(halogen::HalogenServiceProvider::<halogen_react::React>::new());
            })
    }
    //#endregion getting-started/tutorial/set-up-6
}

pub mod team_sees_stores_brand {
    //#region getting-started/tutorial/set-up-12
    use halogen::widgets::Widgets;
    use halogen::{Dashboard, PanelPage};

    use crate::models::User;

    /// The panel's home page: how the shop did over the last month.
    pub struct ShopDashboard;

    impl PanelPage for ShopDashboard {
        type User = User;
        const SLUG: &'static str = "";
    }

    impl Dashboard for ShopDashboard {
        type Filters = ();

        fn widgets(widgets: Widgets<User>) -> Widgets<User> {
            widgets
        }
    }
    //#endregion getting-started/tutorial/set-up-12
}

pub mod team_sees_stores_brand_2 {
    use crate::admin::dashboard;
    //#region getting-started/tutorial/set-up-13
    use halogen::Panel;
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    /// The shop's panel at `/admin`, where the team ships the orders and keeps the
    /// catalog.
    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .brand_logo("/logo.svg")
            .dark_mode_brand_logo("/logo-dark.svg")
            .brand_logo_height("1.75rem")
            .favicon("/favicon.svg")
            .dashboard::<dashboard::ShopDashboard>()
    }
    //#endregion getting-started/tutorial/set-up-13
}

pub mod products_categories_have_storage_3 {
    //#region getting-started/tutorial/products-4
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
    //#endregion getting-started/tutorial/products-4
}

pub mod models_carry_catalog_types {
    //#region getting-started/tutorial/products-5
    use laravel::auth::policy;
    use laravel::db::Json;
    use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
    use laravel::numeric::Decimal;
    use laravel::str::Str;
    use laravel::time::Timestamp;
    use serde::{Deserialize, Serialize};

    use crate::models::{Category, User};

    /// Whether the store sells a product. Its label and color are the same in the
    /// form's buttons and the list's badges, and the buttons add its icon.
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

    /// Every member of the team keeps the catalog, until the end of the chapter narrows it.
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
    //#endregion getting-started/tutorial/products-5
}

pub mod models_carry_catalog_types_2 {
    //#region getting-started/tutorial/products-6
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

    /// Every member of the team keeps the catalog, until the end of the chapter narrows it.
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
    //#endregion getting-started/tutorial/products-6
}

pub mod products_have_typed_form {
    //#region getting-started/tutorial/products-9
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
    //#endregion getting-started/tutorial/products-9
}

pub mod categories_edit_modals_under {
    //#region getting-started/tutorial/products-10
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
        simple,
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
                Select::tree(Category::parent_id, Category::name, Category::parent_id)
                    .label("Parent")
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
    //#endregion getting-started/tutorial/products-10
}

pub mod categories_edit_modals_under_2 {
    use crate::admin::{dashboard, resources};
    //#region getting-started/tutorial/products-11
    use halogen::{Icon, NavigationGroup, Panel};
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
            // [!code ++:3]
            .navigation_groups([
                NavigationGroup::new(Department::Catalog).icon(Icon::Store)
            ])
            .dashboard::<dashboard::ShopDashboard>()
            .resource::<resources::ProductResource>() // [!code ++]
            .resource::<resources::CategoryResource>() // [!code ++]
    }
    //#endregion getting-started/tutorial/products-11
}

pub mod category_writes_require_admin {
    use laravel::auth::{Access, policy};

    use crate::models::{Category, User};

    //#region getting-started/tutorial/roles-1
    /// The catalog is the admins'; the rest of the team reads it.
    pub struct CategoryPolicy;

    #[policy]
    impl CategoryPolicy {
        pub fn view_any(_user: &User) -> bool {
            true
        }

        pub fn create(user: &User) -> Access {
            keeps_catalog(user)
        }

        pub fn update(user: &User, _category: &Category) -> Access {
            keeps_catalog(user)
        }

        pub fn delete(user: &User, _category: &Category) -> Access {
            keeps_catalog(user)
        }
    }

    /// Whether the user may change the catalog, which only admins do.
    pub fn keeps_catalog(user: &User) -> Access {
        if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only an admin changes the catalog.")
        }
    }
    //#endregion getting-started/tutorial/roles-1
}

pub mod product_writes_require_admin {
    use laravel::auth::{Access, policy};

    use crate::models::{Product, User, keeps_catalog};

    //#region getting-started/tutorial/roles-2
    /// The catalog is the admins'; the rest of the team reads it.
    pub struct ProductPolicy;

    #[policy]
    impl ProductPolicy {
        pub fn view_any(_user: &User) -> bool {
            true
        }

        pub fn create(user: &User) -> Access {
            keeps_catalog(user)
        }

        pub fn update(user: &User, _product: &Product) -> Access {
            keeps_catalog(user)
        }

        pub fn delete(user: &User, _product: &Product) -> Access {
            keeps_catalog(user)
        }
    }
    //#endregion getting-started/tutorial/roles-2
}
