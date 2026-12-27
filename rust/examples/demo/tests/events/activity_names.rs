//! The name of a nested resource in the activity log: a meetup's slot is under its meetups. The evenings are this test's,
//! since the slots of The Forge keep their history.

use app::admin::resources::{AgendaItemResource, MeetupResource};
use app::models::{AgendaItem, AgendaItemPolicy, Meetup, MeetupPolicy, Role, User};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::testing::prelude::*;
use halogen::testing::{ActivityEvent, AssertableHalogenPage};
use laravel::foundation::Providers;
use laravel::testing::prelude::*;
use laravel::time::civil;
use serde_json::{Value, json};

use crate::meetup;
use crate::support::{anvil, forge, staff};

#[halogen::resource(model = Meetup, policy = MeetupPolicy, without_tenant_scope, user = User, slug = "evenings")]
impl halogen::ResourceHooks for EveningResource {
    fn form(form: Form<Meetup>) -> Form<Meetup> {
        form.components((TextInput::new(Meetup::title).required(),))
    }

    fn table(table: Table<Meetup>) -> Table<Meetup> {
        table.columns((TextColumn::new(Meetup::title),))
    }
}

#[halogen::resource(
    model = AgendaItem,
    policy = AgendaItemPolicy,
    without_tenant_scope,
    user = User,
    parent = EveningResource,
    parent_relationship = AgendaItem::meetup,
    slug = "drafts",
    without_activity_log
)]
impl halogen::ResourceHooks for DraftSlotResource {
    fn form(form: Form<AgendaItem>) -> Form<AgendaItem> {
        form.components((TextInput::new(AgendaItem::title).required(),))
    }

    fn table(table: Table<AgendaItem>) -> Table<AgendaItem> {
        table.columns((TextColumn::new(AgendaItem::title),))
    }
}

fn with_evenings() -> Application {
    app::testing::configure()
        .with_providers(|providers| {
            *providers = Providers::default();
            providers.add(
                app::admin::panel()
                    .resource::<EveningResource>()
                    .resource::<DraftSlotResource>(),
            );
            providers.add(app::write::panel());
        })
        .create()
}

async fn slot(meetup: &Meetup, title: &str) -> laravel::Result<AgendaItem> {
    meetup
        .agenda_items()
        .create()
        .title(title)
        .starts_at(civil::time(18, 30, 0, 0))
        .position(1)
        .await
}

/// The resources and the titles of the entries that the Activity page shows of `resource`.
async fn shown(app: &Application, tenant: &str, reader: &User, resource: &str) -> Vec<(String, String)> {
    let page: AssertableHalogenPage = app
        .get(format!(
            "/admin/{tenant}/activity?filter%5Bresource%5D%5B%5D={resource}"
        ))
        .acting_as_past_challenge(reader)
        .await
        .assert_halogen();
    let text = |value: &Value| value.as_str().unwrap_or_default().to_owned();
    page.prop("records.data")
        .and_then(Value::as_array)
        .expect("the page lists its rows")
        .iter()
        .map(|row| (text(&row["resource"]), text(&row["record"])))
        .collect()
}

#[laravel::test]
async fn a_meetups_slot_is_in_the_log_under_its_meetups(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    admin.publications().attach([anvil().await?.id]).await?;
    let hanoi = meetup("Rust Hanoi").await?;
    let doors = slot(&hanoi, "Doors open").await?;

    let agenda = || app.halogen().tenant(&forge).under::<MeetupResource>(hanoi.id);
    agenda()
        .update_raw::<AgendaItemResource>(doors.id, json!({ "title": "Welcome", "starts_at": "18:30" }))
        .acting_as_past_challenge(&admin)
        .await
        .assert_redirect();

    app.halogen()
        .tenant(&forge)
        .assert_activity_logged::<AgendaItemResource>(doors.id, |entry| {
            entry.event == ActivityEvent::Updated && entry.changed(AgendaItem::title)
        })
        .await;
    let name = "meetups/agenda-items";
    // The titles share their meetups, so The Anvil reads what The Forge changed.
    for tenant in ["forge", "anvil"] {
        assert_eq!(
            shown(&app, tenant, &admin, name).await,
            [(name.to_owned(), "Welcome".to_owned())],
            "{tenant}"
        );
    }
    let view = agenda()
        .show::<AgendaItemResource>(doors.id)
        .acting_as_past_challenge(&admin)
        .await
        .assert_halogen();
    view.equals(
        "activityUrl",
        format!(
            "http://localhost/admin/forge/activity?filter[resource][]=meetups%2Fagenda-items&filter[record_key]={}",
            doors.id
        ),
    );
    view.reload_only(&["activity"])
        .await
        .has_count("activity.data", 1)
        .equals("activity.data.0.resource", name);
    Ok(())
}

#[laravel::test(app = with_evenings)]
async fn a_nested_resource_without_a_log_leaves_no_entry(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let admin = staff(Role::Admin).await?;
    let hanoi = meetup("Rust Hanoi").await?;
    let doors = slot(&hanoi, "Doors open").await?;

    app.halogen()
        .tenant(&forge)
        .under::<EveningResource>(hanoi.id)
        .update_raw::<DraftSlotResource>(doors.id, json!({ "title": "Welcome" }))
        .acting_as_past_challenge(&admin)
        .await
        .assert_redirect();

    app.assert_database_has("agenda_items", json!({ "id": doors.id, "title": "Welcome" }))
        .await;
    app.assert_database_missing("activity_log", json!({ "record_key": doors.id.to_string() }))
        .await;
    Ok(())
}
