//! The samples of docs/users-and-access/authorization.md.

pub mod declare_operation_abilities {
    //#region users-and-access/authorization/1
    use laravel::auth::{Access, policy};

    use crate::models::{Product, User};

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

    /// Whether the user may change the catalog, which only admins do.
    fn keeps_catalog(user: &User) -> Access {
        if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only an admin changes the catalog.")
        }
    }
    //#endregion users-and-access/authorization/1
}

pub mod add_user_dependent_validation {
    //#region users-and-access/authorization/2
    use halogen::form::{Form, Rule, Rules, Select};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((Select::new(Order::status).enum_options().required(),))
        }

        fn rules(user: &User, _order: Option<&Order>) -> Rules<Order> {
            if user.is_admin() {
                Rules::new()
            } else {
                Rules::new()
                    .field(Order::status, [Rule::not_one_of([OrderStatus::Cancelled])])
            }
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }
    }
    //#endregion users-and-access/authorization/2
}

pub mod list_abilities_panel_checks {
    //#region users-and-access/authorization/3
    use halogen::Panel;

    use crate::models::User;

    /// One line for each ability that the panel checks, with what it allows `member`.
    pub async fn access_report(member: &User) -> laravel::Result<Vec<String>> {
        let panel = laravel::resolve::<Panel<User>>().await?;
        let mut lines = Vec::new();
        for ability in panel.abilities() {
            let answer = match panel.allows(member, &ability).await? {
                Some(true) => "allowed",
                Some(false) => "denied",
                None => "depends on the record",
            };
            lines.push(format!(
                "{}: {} {answer}",
                ability.label(),
                ability.ability().name()
            ));
        }
        Ok(lines)
    }
    //#endregion users-and-access/authorization/3
}

pub mod name_an_ability {
    //#region users-and-access/authorization/named-ability
    use halogen::ability;
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Product, ProductPolicy};

    #[halogen::resource(model = Product, policy = ProductPolicy)]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((
                TextInput::new(Product::name).required(),
                TextInput::new(Product::cost)
                    .prefix("$")
                    .min_value(0.0)
                    .visible_for(ability!(ProductPolicy::view_cost)),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }
    }
    //#endregion users-and-access/authorization/named-ability
}

pub mod answer_policies {
    //#region users-and-access/authorization/4
    use halogen::{Panel, PolicyAbility};
    use halogen_react::React;

    use crate::models::User;
    use crate::policies::AdminPolicy;

    pub fn panel() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .authorize_with(verified_catalog)
    }

    /// Keeps a team member whose email address isn't verified from changing the products.
    async fn verified_catalog(
        user: &User,
        ability: PolicyAbility,
    ) -> laravel::Result<Option<bool>> {
        let changes_products = ability.owner() == "ProductPolicy"
            && matches!(ability.method(), "create" | "update" | "delete");
        Ok((changes_products && user.email_verified_at.is_none()).then_some(false))
    }
    //#endregion users-and-access/authorization/4
}

pub mod panel_entry_resource_abilities {
    //#region users-and-access/authorization/authorization-1
    use laravel::auth::{Access, policy};

    use crate::models::{Order, User};

    pub struct OrderPolicy;

    #[policy]
    impl OrderPolicy {
        pub fn view_any(_user: &User) -> bool {
            true
        }

        pub fn create(_user: &User) -> bool {
            true
        }

        pub fn update(_user: &User, _order: &Order) -> bool {
            true
        }

        pub fn delete(user: &User, _order: &Order) -> Access {
            if user.is_admin() {
                Access::allow()
            } else {
                Access::deny("Only an admin deletes an order.")
            }
        }

        /// Hands an order to the carrier, once it has been paid for or packed.
        pub fn ship(_user: &User, order: &Order) -> Access {
            if order.status.is_open() {
                Access::allow()
            } else {
                Access::deny("Only a pending or processing order ships.")
            }
        }
    }
    //#endregion users-and-access/authorization/authorization-1
}

pub mod actions_field_access {
    //#region users-and-access/authorization/authorization-2
    use halogen::form::{Form, TextInput};
    use laravel::auth::policy;

    use crate::models::{Customer, User};

    pub struct ContactDetailsPolicy;

    #[policy]
    impl ContactDetailsPolicy {
        /// The staff ship to a customer's address; only an admin calls them.
        pub fn view_phone(user: &User) -> bool {
            user.is_admin()
        }
    }

    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::phone)
                .tel()
                .max_length(32)
                .visible_for(ContactDetailsPolicy::view_phone),
        ))
    }
    //#endregion users-and-access/authorization/authorization-2
}

pub mod narrow_base_query {
    //#region users-and-access/authorization/scoping-1
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};
    use laravel::db::Builder;

    use crate::models::{Product, ProductPolicy, ProductStatus, User};

    #[halogen::resource(
        model = Product,
        policy = ProductPolicy,
        record_title_attribute = Product::name
    )]
    impl halogen::ResourceHooks for ProductResource {
        /// Archived products are the admins' to see: to the staff they don't exist.
        fn query(
            query: Builder<Product>,
            user: Option<&User>,
            _: &(),
        ) -> Builder<Product> {
            let Some(user) = user else {
                return halogen::reaches_nothing(query);
            };
            query.when(!user.is_admin(), |query| {
                query.filter(Product::status.ne(ProductStatus::Archived))
            })
        }

        fn form(form: Form<Product>) -> Form<Product> {
            form.components((TextInput::new(Product::name).required().max_length(255),))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((TextColumn::new(Product::name).searchable(),))
        }
    }
    //#endregion users-and-access/authorization/scoping-1
}

pub mod reuse_scope_own_code {
    //#region users-and-access/authorization/scoping-2
    use crate::admin::resources::ProductResource;
    use crate::models::{Product, User};

    /// The products the user sees that are running out.
    pub async fn running_out(user: &User) -> laravel::Result<u64> {
        ProductResource::scoped_query(user)?
            .filter(Product::stock.lt(10))
            .count()
            .await
    }
    //#endregion users-and-access/authorization/scoping-2
}

pub mod let_only_some_users {
    //#region users-and-access/authorization/field-authorization-1
    use halogen::form::{DateTimePicker, Form, TextInput, ToggleButtons};
    use halogen::table::{Table, TextColumn};
    use halogen::{HasColor, HasIcon, HasOptions};

    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    /// Whether the user sets an order's status by hand, rather than with its actions.
    fn sets_status(user: &User) -> bool {
        user.is_admin()
    }

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                TextInput::new(Order::number)
                    .prefix("#")
                    .required()
                    .max_length(20),
                ToggleButtons::new(Order::status)
                    .options(OrderStatus::options())
                    .colors(OrderStatus::colors())
                    .icons(OrderStatus::icons())
                    .default(OrderStatus::Pending)
                    .editable_for(sets_status),
                DateTimePicker::new(Order::shipped_at).visible_for(sets_status),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }
    }
    //#endregion users-and-access/authorization/field-authorization-1
}

pub mod show_field_some_users {
    //#region users-and-access/authorization/field-authorization-2
    use halogen::form::{DateTimePicker, Form};

    use crate::models::{Order, User};

    fn sets_status(user: &User) -> bool {
        user.is_admin()
    }

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components(
            (DateTimePicker::new(Order::shipped_at).visible_for(sets_status),),
        )
    }
    //#endregion users-and-access/authorization/field-authorization-2
}

pub mod hide_group_fields_some {
    //#region users-and-access/authorization/field-authorization-3
    use halogen::HasOptions;
    use halogen::form::{DateTimePicker, Form, Section, ToggleButtons};

    use crate::models::{Order, OrderStatus, User};

    fn sets_status(user: &User) -> bool {
        user.is_admin()
    }

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((Section::new("Status").visible_for(sets_status).schema((
            ToggleButtons::new(Order::status)
                .options(OrderStatus::options())
                .default(OrderStatus::Pending),
            DateTimePicker::new(Order::shipped_at),
        )),))
    }
    //#endregion users-and-access/authorization/field-authorization-3
}

pub mod set_value_user_never {
    //#region users-and-access/authorization/field-authorization-4
    use halogen::form::{Form, Hidden};

    use crate::models::{Order, User};

    pub fn form(form: Form<Order>) -> Form<Order> {
        form.components((Hidden::fill_on_create(Order::placed_at, |_: &User| {
            laravel::now().timestamp()
        }),))
    }
    //#endregion users-and-access/authorization/field-authorization-4
}

pub mod lock_form {
    //#region users-and-access/authorization/field-authorization-5
    use halogen::form::{Form, TextInput};
    use halogen::table::{Table, TextColumn};

    use crate::models::{Order, OrderPolicy, OrderStatus, User};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((TextInput::new(Order::number).prefix("#").required(),))
        }

        /// A delivered order stays as the customer received it.
        async fn form_locked(order: &Order, _user: &User) -> Option<String> {
            (order.status == OrderStatus::Delivered)
                .then(|| "This order has been delivered, so it can't change.".to_owned())
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table.columns((TextColumn::new(Order::number).searchable(),))
        }
    }
    //#endregion users-and-access/authorization/field-authorization-5
}

pub mod declare_guest_readable_policies {
    //#region users-and-access/authorization/guest-access-1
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
    //#endregion users-and-access/authorization/guest-access-1
}
