//! What lives under a customer while they are in the trash: their nested orders and a page of
//! their own.

use app::models::{Customer, CustomerPolicy, Order, OrderPolicy, User};
use app::policies::AdminPolicy;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::{ActionResult, Badge, Input, Panel, SubNavigation};
use halogen_react::React;
use laravel::auth::policy;
use laravel::testing::prelude::*;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    user = User,
    record_title_attribute = Customer::name,
    soft_deletes = Customer::deleted_at
)]
impl halogen::ResourceHooks for CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((TextInput::new(Customer::name).required(),))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((TextColumn::new(Customer::name),))
    }

    fn record_sub_navigation(pages: SubNavigation<Self>) -> SubNavigation<Self> {
        pages
            .view()
            .page::<DiscountPage>()
            .resource::<OrderResource>()
    }
}

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    user = User,
    parent = CustomerResource,
    parent_relationship = Order::customer,
    globally_searchable_attributes = [Order::number]
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required(),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number),))
    }

    async fn navigation_badge(
        _user: &User,
        customer: &Customer,
    ) -> laravel::Result<Option<Badge>> {
        Ok(Some(Badge::new(customer.orders().count().await?)))
    }
}

#[derive(Input, Serialize, Deserialize)]
pub struct Discount {
    pub discount: i32,
}

struct DiscountPolicy;

#[policy]
impl DiscountPolicy {
    pub fn give(_user: &User, _customer: &Customer) -> bool {
        true
    }
}

#[halogen::page(resource = CustomerResource, policy = DiscountPolicy::give, title = "Discount")]
impl halogen::RecordPage for DiscountPage {
    fn components(form: Form<Discount>) -> Form<Discount> {
        form.components((TextInput::new(Discount::discount).required(),))
    }

    async fn mount(_user: &User, customer: &Customer) -> laravel::Result<Discount> {
        Ok(Discount {
            discount: customer.discount,
        })
    }

    async fn submit(
        _user: &User,
        customer: &Customer,
        given: Discount,
    ) -> laravel::Result<ActionResult> {
        customer.clone().update().discount(given.discount).await?;
        Ok(ActionResult::success("Saved."))
    }
}

fn customers() -> Application {
    app::testing::create_with(
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .resource::<CustomerResource>()
            .resource::<OrderResource>(),
    )
}

#[laravel::test(app = customers)]
async fn what_lives_under_a_record_in_the_trash_opens_once_it_is_restored(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let order = Order::factory().create().await?;
    let mut customer = Customer::find_or_fail(order.customer_id).await?;
    let base = format!("/admin/customers/{}", customer.id);
    let under = [
        format!("{base}/orders"),
        format!("{base}/orders/create"),
        format!("{base}/orders/{}/edit", order.number),
        format!("{base}/discount"),
    ];

    for (deleted_at, tabs) in [(None, 3), (Some(Timestamp::UNIX_EPOCH), 1), (None, 3)] {
        customer.update().deleted_at(deleted_at).await?;
        let is_kept = customer.deleted_at.is_none();
        app.get(&base)
            .acting_as(&admin)
            .await
            .assert_halogen()
            .equals("record.name", &customer.name)
            .has_count("subNavigation", tabs);
        for url in &under {
            let page = app.get(url).acting_as(&admin).await;
            if is_kept {
                page.assert_ok();
            } else {
                page.assert_not_found();
            }
        }
        let found = app
            .halogen::<User>()
            .global_search(&order.number)
            .acting_as(&admin)
            .await
            .assert_global_search();
        assert_eq!(
            found.groups().iter().any(|group| !group.results.is_empty()),
            is_kept
        );

        let submitted = app
            .halogen()
            .submit_record_page::<DiscountPage>(
                customer.id,
                FormData::new().set(Discount::discount, if is_kept { 5 } else { 90 }),
            )
            .acting_as(&admin)
            .await;
        if is_kept {
            submitted.assert_redirect();
        } else {
            submitted.assert_not_found();
        }
        assert_eq!(Customer::find_or_fail(customer.id).await?.discount, 5);
    }
    Ok(())
}
