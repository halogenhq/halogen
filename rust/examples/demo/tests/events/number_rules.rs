//! What a query builder's number rules keep of an integer column. The Forge's own builders compare no number, so the
//! resource is this test's.

use app::models::{Meetup, MeetupPolicy, Role, User};
use halogen::form::{Form, TextInput};
use halogen::table::{NumberConstraint, QueryBuilder, Table, TextColumn};
use halogen::testing::prelude::*;
use laravel::foundation::Providers;
use laravel::testing::prelude::*;

use crate::meetup;
use crate::support::staff;

#[halogen::resource(model = Meetup, policy = MeetupPolicy, without_tenant_scope, user = User, slug = "bookings")]
impl halogen::ResourceHooks for BookingResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((TextInput::new(Meetup::title).required(),))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table
            .columns((TextColumn::new(Meetup::title),))
            .filters((QueryBuilder::new().constraints((
                NumberConstraint::new(Meetup::price).nullable(),
                NumberConstraint::new(Meetup::reserved_seats),
            )),))
    }
}

fn with_bookings() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(app::admin::panel().resource::<BookingResource>());
            providers.add(app::write::panel());
        })
        .create()
}

#[laravel::test(app = with_bookings)]
async fn a_number_rule_compares_an_integer_column_exactly(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    for price in [
        Some(-2),
        Some(1),
        Some(9_007_199_254_740_992),
        Some(9_007_199_254_740_993),
        None,
    ] {
        let mut booked = meetup("Rust Hanoi").await?;
        booked.update().price(price).reserved_seats(7).await?;
    }

    for (column, operator, value, total) in [
        ("price", "is_min", "1.5", 2),
        ("price", "is_min.inverse", "1.5", 2),
        ("price", "is_max", "1.5", 2),
        ("price", "is_max.inverse", "1.5", 2),
        ("price", "is_max", "-2.5", 0),
        ("price", "is_min", "-2.5", 4),
        ("price", "equals", "1.5", 0),
        ("price", "equals.inverse", "1.5", 5),
        ("price", "equals.inverse", "1", 4),
        ("price", "equals", "1e0", 1),
        ("price", "equals", "9007199254740993", 1),
        ("price", "is_min", "9007199254740993", 1),
        ("price", "is_max", "9007199254740992.5", 3),
        ("price", "is_min", "1e30", 0),
        ("price", "is_min.inverse", "1e30", 4),
        ("price", "is_max", "1e30", 4),
        ("price", "is_max.inverse", "1e30", 0),
        ("price", "is_max", "-9223372036854775809", 0),
        ("price", "is_filled.inverse", "", 1),
        ("reserved_seats", "is_min", "3000000000", 0),
        ("reserved_seats", "is_max", "3000000000", 5),
        ("reserved_seats", "equals", "3000000000", 0),
        ("reserved_seats", "equals.inverse", "3000000000", 5),
        ("reserved_seats", "equals", "7", 5),
        ("price", "is_min", "many", 5),
    ] {
        let rule = format!(
            "filter[builder][0][constraint]={column}&filter[builder][0][operator]={operator}\
             &filter[builder][0][value]={value}"
        );
        let page = app
            .get(format!("/admin/forge/bookings?{rule}"))
            .acting_as_past_challenge(&editor)
            .await;
        let kept = page.assert_inertia().page().props["records"]["total"].clone();
        assert_eq!(kept, total, "{column} {operator} {value}");
    }
    Ok(())
}
