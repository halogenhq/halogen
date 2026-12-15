//! The samples of docs/rust/users-and-access/guest-access.md.

pub mod declare_guest_readable_policies {
    //#region users-and-access/guest-access/1
    use halogen::entries::{Infolist, TextEntry};
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use laravel::auth::policy;
    use laravel::db::Builder;

    use crate::models::{Category, Product, ProductStatus, User};

    /// What anyone may read of the catalog: the active products, logged in or not.
    pub struct CatalogPolicy;

    #[policy]
    impl CatalogPolicy {
        pub fn view_any(_user: Option<&User>) -> bool {
            true
        }

        pub fn view(user: Option<&User>, product: &Product) -> bool {
            user.is_some_and(User::is_admin) || product.status == ProductStatus::Active
        }

        pub fn create(user: &User) -> bool {
            user.is_admin()
        }

        pub fn update(user: &User, _product: &Product) -> bool {
            user.is_admin()
        }

        pub fn delete(user: &User, _product: &Product) -> bool {
            user.is_admin()
        }
    }

    #[halogen::resource(
        model = Product,
        policy = CatalogPolicy,
        slug = "catalog",
        view = true,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for CatalogResource {
        /// Guests and the staff read the active products; admins see every product.
        fn query(
            query: Builder<Product>,
            user: Option<&User>,
            _: &(),
        ) -> Builder<Product> {
            query.when(!user.is_some_and(User::is_admin), |query| {
                query.filter(Product::status.eq(ProductStatus::Active))
            })
        }

        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required().max_length(255),))
        }

        fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
            infolist.components((
                TextEntry::new(Product::name),
                TextEntry::relationship(Product::category, Category::name)
                    .label("Category"),
                TextEntry::new(Product::price).money("USD"),
                TextEntry::new(Product::description).html(),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((
                TextColumn::new(Product::name).searchable().sortable(),
                TextColumn::relationship(Product::category, Category::name)
                    .label("Category"),
                TextColumn::new(Product::price).money("USD").sortable(),
            ))
        }
    }
    use halogen::Panel;
    use halogen_react::React;

    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .guest_access()
            .resource::<CatalogResource>()
    }
    //#endregion users-and-access/guest-access/1
}
