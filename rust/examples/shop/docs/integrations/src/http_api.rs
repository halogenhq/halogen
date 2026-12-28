//! The samples of docs/ai-and-api/http-api.md.

pub mod orders {
    use halogen::action::{Actions, BulkActions};
    use halogen::api::ApiAccess;
    use halogen::form::{DateTimePicker, Form, Select, TextInput, Textarea};
    use halogen::table::{Tab, Table, TextColumn};

    use crate::admin::actions::{MarkAsShipped, MarkSelectedAsShipped};
    use crate::models::{Customer, Order, OrderPolicy, OrderStatus};

    #[halogen::resource(
        model = Order,
        policy = OrderPolicy,
        version = Order::lock_version,
        record_title_attribute = Order::number
    )]
    impl halogen::ResourceHooks for OrderResource {
        fn form(form: Form<Order>) -> Form<Order> {
            form.components((
                TextInput::new(Order::number).required().unique(),
                Select::relationship(Order::customer_id, Customer::name).required(),
                TextInput::new(Order::total).required().min_value(0.0),
                TextInput::new(Order::shipping_country)
                    .required()
                    .max_length(100),
                DateTimePicker::new(Order::placed_at).required(),
                Textarea::new(Order::notes),
            ))
        }

        fn table(table: Table<Order>) -> Table<Order> {
            table
                .columns((
                    TextColumn::new(Order::number).searchable(),
                    TextColumn::new(Order::status),
                    TextColumn::new(Order::user_id).sortable(),
                    TextColumn::new(Order::total).sortable(),
                ))
                .tabs([
                    Tab::new("all"),
                    Tab::new("pending").filter(Order::status, OrderStatus::Pending),
                    Tab::new("processing").filter(Order::status, OrderStatus::Processing),
                ])
        }

        fn record_actions(actions: Actions<Self>) -> Actions<Self> {
            actions.add::<MarkAsShipped>()
        }

        fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
            actions.add::<MarkSelectedAsShipped>()
        }

        //#region integrations/http-api/3
        fn api() -> ApiAccess<Self> {
            ApiAccess::read()
                .update()
                .action::<MarkAsShipped>()
                .bulk_action::<MarkSelectedAsShipped>()
                .without_fields([Order::user_id])
                .description("The customers' orders, which the warehouse ships.")
        }
        //#endregion integrations/http-api/3
    }
}

pub mod relationships {
    use halogen::api::ApiAccess;
    use halogen::form::{Form, TextInput};
    use halogen::relation_manager::RelationManagers;
    use halogen::table::{Table, TextColumn};

    use crate::models::{Product, ProductPolicy};
    use crate::resource_access::TagsRelationManager;

    #[halogen::resource(model = Product, policy = ProductPolicy)]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components([TextInput::new(Product::name).required()])
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns([TextColumn::new(Product::name)])
        }

        fn relation_managers(managers: RelationManagers<Self>) -> RelationManagers<Self> {
            managers.add::<TagsRelationManager>()
        }

        //#region integrations/http-api/relationships
        fn api() -> ApiAccess<Self> {
            ApiAccess::read().relation_manager::<TagsRelationManager>()
        }
        //#endregion integrations/http-api/relationships
    }
}

pub mod products {
    use halogen::api::ApiAccess;
    use halogen::form::{Form, Select, TextInput};
    use halogen::table::{Table, TextColumn};

    //#region integrations/http-api/feed
    use halogen::form::FormData;
    use laravel::numeric::Decimal;
    use serde::{Deserialize, Serialize};

    use crate::models::Product;

    #[derive(Serialize, schemars::JsonSchema)]
    pub struct ProductFeedItem {
        pub sku: String,
        pub name: String,
        pub price: String,
        pub in_stock: bool,
    }

    impl From<&Product> for ProductFeedItem {
        fn from(product: &Product) -> Self {
            Self {
                sku: product.sku.clone(),
                name: product.name.clone(),
                price: product.price.to_string(),
                in_stock: product.stock > 0,
            }
        }
    }

    #[derive(Clone, Serialize, Deserialize, halogen::Input)]
    #[serde(deny_unknown_fields)]
    pub struct PriceUpdate {
        pub price: Decimal,
    }

    impl From<PriceUpdate> for FormData<Product> {
        fn from(update: PriceUpdate) -> Self {
            FormData::new().set(Product::price, update.price)
        }
    }
    //#endregion integrations/http-api/feed

    use crate::models::{Category, ProductPolicy};

    #[halogen::resource(model = Product, policy = ProductPolicy)]
    impl halogen::ResourceHooks for ProductResource {
        fn form(form: Form<Product>) -> Form<Product> {
            form.components((
                Select::relationship(Product::category_id, Category::name).required(),
                TextInput::new(Product::name).required(),
                TextInput::new(Product::slug).required().unique(),
                TextInput::new(Product::sku).required().unique(),
                TextInput::new(Product::price).required().min_value(0.0),
            ))
        }

        fn table(table: Table<Product>) -> Table<Product> {
            table.columns((
                TextColumn::new(Product::name),
                TextColumn::new(Product::price),
            ))
        }

        //#region integrations/http-api/6
        fn api() -> ApiAccess<Self> {
            ApiAccess::read()
                .update()
                .representation::<ProductFeedItem>()
                .input::<PriceUpdate>()
        }
        //#endregion integrations/http-api/6
    }
}

pub mod turn_on {
    //#region integrations/http-api/1
    use halogen::Panel;
    use halogen::api::Api;

    use crate::models::{AccessToken, User};

    pub fn with_api(panel: Panel<User>) -> Panel<User> {
        panel.access_tokens::<AccessToken>().api(Api::new())
    }
    //#endregion integrations/http-api/1
}

pub mod enable_api {
    use halogen::Panel;
    use halogen_react::React;

    use super::orders::OrderResource;
    use super::turn_on::with_api;
    use crate::admin::plugins::StockAlerts;
    use crate::admin::resources::{
        CategoryResource, CustomerResource, OrderItemResource, ProductResource,
        TagResource,
    };
    use crate::models::{DatabaseNotification, User};
    use crate::policies::AdminPolicy;
    use crate::translations::ShopTranslations;

    /// Serves the orders to the scripts, for the tests that boot it.
    pub fn panel() -> Panel<User> {
        with_api(Panel::new(AdminPolicy::view_panel))
            .renderer::<React>()
            .database_notifications::<DatabaseNotification>()
            .resource::<OrderResource>()
            .resource::<CustomerResource>()
            .resource::<OrderItemResource>()
            .resource::<ProductResource>()
            .resource::<CategoryResource>()
            .resource::<TagResource>()
            .content_locale("en", "English")
            .content_locale("vi", "Vietnamese")
            .translation_driver(ShopTranslations)
            .plugin::<StockAlerts>()
    }
}

pub mod api_only {
    //#region integrations/http-api/7
    use halogen::Panel;
    use halogen::api::Api;

    use super::orders::OrderResource;
    use super::products::ProductResource;
    use crate::admin::resources::{
        CategoryResource, CustomerResource, OrderItemResource,
    };
    use crate::models::{AccessToken, DatabaseNotification, User};
    use crate::policies::AdminPolicy;

    pub fn integrations() -> Panel<User> {
        Panel::new(AdminPolicy::view_panel)
            .path("/integrations")
            .without_ui()
            .access_tokens::<AccessToken>()
            .api(Api::new())
            .database_notifications::<DatabaseNotification>()
            .resource::<OrderResource>()
            .resource::<CustomerResource>()
            .resource::<OrderItemResource>()
            .resource::<ProductResource>()
            .resource::<CategoryResource>()
    }
    //#endregion integrations/http-api/7
}

pub mod files {
    use crate::models::{ProductStatus, User as Member};

    pub struct ProductPolicy;

    /// The whole team reads a product on sale, and an admin a draft too.
    #[laravel::auth::policy]
    impl ProductPolicy {
        pub fn view(user: &Member, product: &Product) -> bool {
            user.is_admin() || product.status == ProductStatus::Active
        }
    }

    //#region integrations/http-api/files
    use halogen::ai::{AccessTokens, Scope};
    use laravel::prelude::*;
    use laravel::storage::{self, FileResponse};

    use crate::admin;
    use crate::models::{AccessToken, Product, User};

    /// Lets a script download a product's manual with its access token.
    pub fn routes(route: &mut Router) {
        route.get("/products/{product}/manual", download_manual);
    }

    async fn download_manual(
        Params(id): Params<i64>,
        request: Request,
    ) -> laravel::Result<FileResponse> {
        let bearer = request.bearer_token().unwrap_or_default();
        let (user, token) = AccessTokens::<User>::of::<AccessToken>()
            .authenticate(&admin::panel(), bearer)
            .await?
            .map_err(|_| laravel::abort(401))?;
        laravel::abort_unless(token.grant.allows(Scope::Read, "products"), 403)?;
        let product = Product::find_or_fail(id).await?;
        user.authorize(ProductPolicy::view, &product).await?;
        let manual = product.manual.ok_or_else(|| laravel::abort(404))?;
        Ok(storage::disk("local")?.download(&manual)?)
    }
    //#endregion integrations/http-api/files
}

pub mod coupons {
    use users_and_access::tenancy::own_records_through_tenant::CouponPolicy;

    //#region integrations/http-api/10
    use halogen::api::ApiAccess;
    use laravel::model::Fill;
    use laravel::validation::Validate;
    use serde::{Deserialize, Serialize};

    use crate::models::{Coupon, Store};

    #[derive(Serialize, schemars::JsonSchema)]
    pub struct CouponCode {
        pub code: String,
        pub percent_off: i32,
    }

    impl From<&Coupon> for CouponCode {
        fn from(coupon: &Coupon) -> Self {
            Self {
                code: coupon.code.clone(),
                percent_off: coupon.percent_off,
            }
        }
    }

    #[derive(Clone, Serialize, Deserialize, halogen::Input, Validate, Fill)]
    #[fills(Coupon)]
    pub struct IssuedCoupon {
        #[validate(required, max_length(20))]
        pub code: String,
        #[validate(required, min_value(1), max_value(90))]
        pub percent_off: i32,
    }

    #[halogen::resource(
        model = Coupon,
        policy = CouponPolicy,
        tenant = Store,
        tenant_ownership_relationship = Coupon::store_id,
        representation = CouponCode,
        input = IssuedCoupon
    )]
    impl halogen::ResourceHooks for CouponResource {
        fn api() -> ApiAccess<Self> {
            ApiAccess::read().create().update()
        }
    }
    //#endregion integrations/http-api/10
}

pub mod redemptions {
    use users_and_access::tenancy::own_records_through_parent::Redemption;

    //#region integrations/http-api/related-keys
    use halogen::form::{Rule, Rules};
    use laravel::validation::{self, DatabaseRules};

    use crate::models::{Coupon, Store, User};

    pub fn rules(_user: &User, _redemption: Option<&Redemption>) -> Rules<Redemption> {
        let store = halogen::tenancy::key::<Store>().unwrap_or(0);
        let coupon =
            validation::Rule::exists(Coupon::id).filter(Coupon::store_id.eq(store));
        Rules::new().field(
            Redemption::coupon_id,
            [Rule::from(validation::Rule::from(coupon))],
        )
    }
    //#endregion integrations/http-api/related-keys
}

pub mod settings {
    //#region integrations/http-api/settings
    use halogen::api::Api;
    use laravel::rate_limit::Limit;

    pub fn api() -> Api {
        Api::new()
            .search()
            .rate_limit(Limit::per_minute(300))
            .write_rate_limit(Limit::per_minute(60))
    }
    //#endregion integrations/http-api/settings
}
