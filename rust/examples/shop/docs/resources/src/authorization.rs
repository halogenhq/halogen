//! The samples of docs/rust/resources/authorization.md.

pub mod declare_operation_abilities {
    //#region resources/authorization/1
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
    //#endregion resources/authorization/1
}

pub mod add_user_dependent_validation {
    //#region resources/authorization/2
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
    //#endregion resources/authorization/2
}

pub mod list_abilities_panel_checks {
    //#region resources/authorization/3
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
    //#endregion resources/authorization/3
}

pub mod name_an_ability {
    //#region resources/authorization/named-ability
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
    //#endregion resources/authorization/named-ability
}

pub mod answer_policies {
    //#region resources/authorization/4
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
    //#endregion resources/authorization/4
}
