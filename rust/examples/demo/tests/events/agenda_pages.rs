//! A meetup's agenda as pages of its own: `AgendaItemResource` is nested under `MeetupResource`, so
//! the meetup's Agenda page lists its slots at `/meetups/{meetup}/agenda-items`, and each slot's
//! pages and writes reach the slots of that meetup alone. The page counts the slots that no speaker
//! has agreed to on the meetup's sub-navigation, which a write of its slots reloads with Reverb, sums
//! the programme up above the list, and exports the programme the venue prints.

use app::admin::resources::{AgendaItemResource, MeetupResource};
use app::admin::widgets::AgendaOverview;
use app::models::{AgendaItem, Meetup, Role};
use halogen::Status;
use halogen::action::{DeleteAction, DeleteBulkAction};
use halogen::events::{BulkActionRan, RecordDeleted, RecordUpdated};
use halogen::testing::prelude::*;
use halogen::testing::{AssertableHalogenPage, assert_write_event};
use laravel::testing::prelude::*;
use laravel::time::civil;
use serde_json::{Value, json};

use crate::meetup;
use crate::support::{forge, staff};

/// A meetup called `title` with a slot of its agenda for each of `slots`, in order.
async fn programme(title: &str, slots: &[&str]) -> laravel::Result<(Meetup, Vec<AgendaItem>)> {
    let meetup = meetup(title).await?;
    let mut items = Vec::new();
    for (position, slot) in (1..).zip(slots) {
        items.push(
            meetup
                .agenda_items()
                .create()
                .title(*slot)
                .starts_at(civil::time(18, 30, 0, 0))
                .minutes(Some(30))
                .position(position)
                .await?,
        );
    }
    Ok((meetup, items))
}

/// The labels and URLs of the items of a page's sub-navigation.
fn items(navigation: &Value) -> Vec<(String, String)> {
    navigation
        .as_array()
        .expect("the sub-navigation's items")
        .iter()
        .map(|item| {
            (
                item["label"].as_str().unwrap_or_default().to_owned(),
                item["url"].as_str().unwrap_or_default().to_owned(),
            )
        })
        .collect()
}

#[laravel::test]
async fn the_agenda_page_lists_the_meetups_own_slots_under_its_breadcrumbs(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let (hanoi, slots) = programme("Rust Hanoi", &["Doors open", "Talks"]).await?;
    let (saigon, others) = programme("Rust Saigon", &["Keynote"]).await?;

    let page = app
        .halogen()
        .tenant(&forge)
        .under::<MeetupResource>(hanoi.id)
        .index::<AgendaItemResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    page.component("Halogen/Resources/Index")
        .assert_can_see_table_records(slots.iter().map(|slot| slot.id))
        .assert_can_not_see_table_records([others[0].id])
        .equals("resource.slug", format!("meetups/{}/agenda-items", hanoi.id))
        .equals(
            "resource.breadcrumbs",
            json!([
                { "title": "Meetups", "url": "/admin/forge/meetups" },
                { "title": "Rust Hanoi", "url": format!("/admin/forge/meetups/{}", hanoi.id) },
            ]),
        );
    assert_eq!(
        items(page.prop("subNavigation").expect("the meetup's sub-navigation")),
        [
            ("View".to_owned(), format!("/admin/forge/meetups/{}", hanoi.id)),
            ("Edit".to_owned(), format!("/admin/forge/meetups/{}/edit", hanoi.id)),
            (
                "Agenda".to_owned(),
                format!("/admin/forge/meetups/{}/agenda-items", hanoi.id)
            ),
        ]
    );
    // Each page of the meetup has its icon, so their labels line up.
    page.equals("subNavigation.2.icon", "list-ordered");

    app.halogen()
        .tenant(&forge)
        .under::<MeetupResource>(saigon.id)
        .index::<AgendaItemResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .assert_can_see_table_records([others[0].id])
        .assert_can_not_see_table_records(slots.iter().map(|slot| slot.id));
    Ok(())
}

#[laravel::test]
async fn a_slot_under_another_meetup_is_not_found(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let (hanoi, slots) = programme("Rust Hanoi", &["Doors open"]).await?;
    let (saigon, _) = programme("Rust Saigon", &["Keynote"]).await?;
    let doors = slots[0].id;

    let under_saigon = || app.halogen().tenant(&forge).under::<MeetupResource>(saigon.id);
    under_saigon()
        .show::<AgendaItemResource>(doors)
        .acting_as_past_challenge(&editor)
        .await
        .assert_not_found();
    under_saigon()
        .edit::<AgendaItemResource>(doors)
        .acting_as_past_challenge(&editor)
        .await
        .assert_not_found();
    under_saigon()
        .call_action::<AgendaItemResource, DeleteAction>(doors, ())
        .acting_as_past_challenge(&editor)
        .await
        .assert_not_found();
    // A save goes back to the page it came from, with the toast of a record that is not there.
    let agenda = format!("/admin/forge/meetups/{}/agenda-items", saigon.id);
    under_saigon()
        .update_raw::<AgendaItemResource>(doors, json!({ "title": "Moved", "starts_at": "19:00" }))
        .acting_as_past_challenge(&editor)
        .from(&agenda)
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "The record no longer exists, so nothing was saved.");
    assert_eq!(AgendaItem::find_or_fail(doors).await?.title, "Doors open");

    // Under its own meetup, the slot's pages open, and its save stays under the meetup.
    let under_hanoi = || app.halogen().tenant(&forge).under::<MeetupResource>(hanoi.id);
    under_hanoi()
        .show::<AgendaItemResource>(doors)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .component("Halogen/Resources/View");
    under_hanoi()
        .update_raw::<AgendaItemResource>(doors, json!({ "title": "Doors", "starts_at": "18:30" }))
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect_to(format!("/admin/forge/meetups/{}/agenda-items/{doors}/edit", hanoi.id));
    assert_eq!(AgendaItem::find_or_fail(doors).await?.title, "Doors");
    Ok(())
}

/// The route keys of the records of the table at `prop` of `page`, in its order.
fn keys(page: &AssertableHalogenPage, prop: &str) -> Vec<String> {
    page.prop(&format!("{prop}.data"))
        .and_then(Value::as_array)
        .unwrap_or_else(|| panic!("the page has the records of `{prop}`"))
        .iter()
        .map(|record| record["id"].to_string())
        .collect()
}

#[laravel::test]
async fn the_meetups_view_page_lists_its_programme_as_the_agenda_page_does(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let (hanoi, slots) = programme("Rust Hanoi", &["Doors open", "Talks"]).await?;
    let (_, others) = programme("Rust Saigon", &["Keynote"]).await?;
    let (doors, keynote) = (slots[0].id, others[0].id);

    let agenda = app
        .halogen()
        .tenant(&forge)
        .under::<MeetupResource>(hanoi.id)
        .index::<AgendaItemResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    let view = app
        .get(format!("/admin/forge/meetups/{}?relation=agenda_items", hanoi.id))
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    view.component("Halogen/Resources/View")
        .equals(
            "relationManagers",
            json!([
                { "name": "agenda_items", "label": "Agenda", "icon": "list-ordered" },
                { "name": "issues", "label": "Issues that led with it", "icon": "send" },
            ]),
        )
        .equals(
            "relationManager:agenda_items.resource.slug",
            format!("meetups/{}/agenda-items", hanoi.id),
        )
        .equals("relationManager:agenda_items.resource.table.headerActions", json!([]));
    assert_eq!(
        keys(&view, "relationManager:agenda_items.records"),
        keys(&agenda, "records")
    );
    assert_eq!(
        keys(&view, "relationManager:agenda_items.records"),
        slots.iter().map(|slot| slot.id.to_string()).collect::<Vec<_>>()
    );

    // A slot opens read-only under its own meetup, and another meetup's is not found, as on the Agenda page.
    let manager = format!("/admin/forge/meetups/{}/relations/agenda_items", hanoi.id);
    let opened = app
        .get(format!("{manager}/{doors}?operation=view"))
        .acting_as_past_challenge(&editor)
        .await
        .assert_status(200)
        .json();
    assert_eq!(opened["record"]["title"], "Doors open");
    app.get(format!("{manager}/{keynote}?operation=view"))
        .acting_as_past_challenge(&editor)
        .await
        .assert_status(404);

    // The edit form writes the slots itself, so the edit page has no manager, and its writes aren't routed.
    app.get(format!("/admin/forge/meetups/{}/edit?relation=agenda_items", hanoi.id))
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .component("Halogen/Resources/Edit")
        .missing("relationManager:agenda_items");
    app.get(format!("{manager}/{doors}"))
        .acting_as_past_challenge(&editor)
        .await
        .assert_status(404);
    Ok(())
}

#[laravel::test]
async fn a_slot_created_on_the_agenda_page_belongs_to_its_meetup(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let (hanoi, _) = programme("Rust Hanoi", &[]).await?;

    app.halogen()
        .tenant(&forge)
        .under::<MeetupResource>(hanoi.id)
        .store_raw::<AgendaItemResource>(json!({ "title": "Lightning talks", "starts_at": "19:00", "minutes": 30 }))
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    let created = hanoi.agenda_items().get().await?;
    assert_eq!(
        created.iter().map(|slot| slot.title.as_str()).collect::<Vec<_>>(),
        ["Lightning talks"]
    );

    // The programme is the editors': a moderator reads the agenda, and adds nothing to it.
    let moderator = staff(Role::Moderator).await?;
    app.halogen()
        .tenant(&forge)
        .under::<MeetupResource>(hanoi.id)
        .index::<AgendaItemResource>()
        .acting_as_past_challenge(&moderator)
        .await
        .assert_halogen()
        .assert_can_see_table_records(created.iter().map(|slot| slot.id));
    app.halogen()
        .tenant(&forge)
        .under::<MeetupResource>(hanoi.id)
        .store_raw::<AgendaItemResource>(json!({ "title": "Social", "starts_at": "21:00" }))
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect();
    assert_eq!(hanoi.agenda_items().count().await?, 1);
    Ok(())
}

/// The application as it runs with Reverb.
fn with_reverb() -> Application {
    app::testing::configure()
        .with_envs([
            ("BROADCAST_CONNECTION", "reverb"),
            ("REVERB_APP_ID", "forge"),
            ("REVERB_APP_KEY", "forge-key"),
            ("REVERB_APP_SECRET", "forge-secret"),
            ("REVERB_HOST", "ws.theforge.test"),
            ("REVERB_PORT", "443"),
            ("REVERB_SCHEME", "https"),
        ])
        .create()
}

#[laravel::test(app = with_reverb)]
async fn a_write_of_the_meetups_slots_reloads_its_agenda_badge(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let (hanoi, _) = programme("Rust Hanoi", &["Talks"]).await?;
    // The slots' writes under the meetup arrive on the channel of its agenda's path.
    let channel = format!("halogen.admin.forge.meetups;{};agenda-items", hanoi.id);

    let subscribe = |name: &str| {
        app.post("/admin/forge/broadcasting/auth")
            .json(json!({ "socket_id": "1234.5678", "channel_name": format!("private-{name}") }))
            .acting_as_past_challenge(&editor)
    };
    subscribe(&channel).await.assert_ok();
    subscribe("halogen.admin.forge.agenda-items").await.assert_forbidden();
    subscribe("halogen.admin.forge.meetups;0;agenda-items")
        .await
        .assert_forbidden();

    for page in [
        app.halogen()
            .tenant(&forge)
            .show::<MeetupResource>(hanoi.id)
            .acting_as_past_challenge(&editor)
            .await,
        app.halogen()
            .tenant(&forge)
            .under::<MeetupResource>(hanoi.id)
            .index::<AgendaItemResource>()
            .acting_as_past_challenge(&editor)
            .await,
    ] {
        let page = page.assert_halogen();
        let live = &page.page().metadata.live_props;
        let badges = live
            .get("subNavigationBadges")
            .unwrap_or_else(|| panic!("the badges are live: {live:?}"));
        assert!(
            badges.listeners.iter().any(|listener| {
                listener.channel.name == channel && listener.events.iter().any(|event| event == "RecordsChanged")
            }),
            "{live:?}"
        );
    }
    Ok(())
}

#[laravel::test]
async fn the_meetups_agenda_item_counts_the_slots_no_speaker_has_agreed_to(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let (hanoi, mut slots) = programme("Rust Hanoi", &["Doors open", "Talks", "Social"]).await?;
    slots[0].update().confirmed(true).await?;
    let (saigon, _) = programme("Rust Saigon", &["Keynote"]).await?;
    let agenda = format!("/admin/forge/meetups/{}/agenda-items", hanoi.id);

    // The badge loads after the meetup's page, and counts that meetup's slots alone.
    app.halogen()
        .tenant(&forge)
        .show::<MeetupResource>(hanoi.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .missing("subNavigationBadges")
        .reload_only(&["subNavigationBadges"])
        .await
        .equals(
            "subNavigationBadges",
            json!({ agenda.as_str(): { "label": "2", "color": "warning" } }),
        );

    // The Agenda page shows the same sub-navigation, so it carries the same badge.
    app.halogen()
        .tenant(&forge)
        .under::<MeetupResource>(hanoi.id)
        .index::<AgendaItemResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .reload_only(&["subNavigationBadges"])
        .await
        .equals(
            "subNavigationBadges",
            json!({ agenda.as_str(): { "label": "2", "color": "warning" } }),
        );

    // A programme whose every slot is agreed has no badge.
    for mut slot in hanoi.agenda_items().get().await? {
        slot.update().confirmed(true).await?;
    }
    app.halogen()
        .tenant(&forge)
        .edit::<MeetupResource>(hanoi.id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .reload_only(&["subNavigationBadges"])
        .await
        .equals("subNavigationBadges", json!({}));
    assert_eq!(saigon.agenda_items().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn the_agenda_page_sums_up_its_meetups_programme(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let (hanoi, mut slots) = programme("Rust Hanoi", &["Doors open", "Talks"]).await?;
    slots[1]
        .update()
        .starts_at(civil::time(19, 0, 0, 0))
        .confirmed(true)
        .await?;
    programme("Rust Saigon", &["Keynote", "Panel", "Social"]).await?;

    let page = app
        .halogen()
        .tenant(&forge)
        .under::<MeetupResource>(hanoi.id)
        .index::<AgendaItemResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen();
    let overview = page.widget_data::<AgendaOverview>().await;
    let stats: Vec<(&str, &Value)> = overview
        .stats
        .iter()
        .map(|stat| (stat.label.as_str(), &stat.value))
        .collect();
    assert_eq!(
        stats,
        [
            ("Slots", &json!(2)),
            ("Confirmed", &json!(1)),
            ("Ends at", &json!("19:30")),
        ]
    );
    Ok(())
}

#[laravel::test]
async fn the_printed_programme_is_its_meetups_slots_in_order(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let (hanoi, _) = programme("Rust Hanoi", &["Doors open", "Talks", "Social"]).await?;
    programme("Rust Saigon", &["Keynote"]).await?;

    let file = app
        .halogen()
        .tenant(&forge)
        .under::<MeetupResource>(hanoi.id)
        .export_rows::<AgendaItemResource>(&editor)
        .await?;
    let title = file[0]
        .iter()
        .position(|cell| cell == "Title")
        .expect("the Title column");
    let titles: Vec<&str> = file[1..].iter().map(|row| row[title].as_str()).collect();
    assert_eq!(titles, ["Doors open", "Talks", "Social"]);
    Ok(())
}

/// The Agenda page's list listens on the meetup's own path, `meetups/{meetup}/agenda-items`, so each
/// write of a slot under it names that path: a save, a cell, a delete and a bulk delete.
#[laravel::test]
async fn each_write_under_a_meetup_is_heard_on_its_agenda_list(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let (hanoi, slots) = programme("Rust Hanoi", &["Doors open", "Talks", "Social"]).await?;
    let under_hanoi = || app.halogen().tenant(&forge).under::<MeetupResource>(hanoi.id);
    let agenda = format!("meetups/{}/agenda-items", hanoi.id);
    let events = laravel::event::fake();

    under_hanoi()
        .update_raw::<AgendaItemResource>(slots[0].id, json!({ "title": "Doors", "starts_at": "18:30" }))
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    under_hanoi()
        .update_column::<AgendaItemResource, _>(slots[1].id, AgendaItem::confirmed, true)
        .acting_as_past_challenge(&editor)
        .from(&format!("/admin/forge/{agenda}"))
        .await
        .assert_redirect();
    under_hanoi()
        .call_action::<AgendaItemResource, DeleteAction>(slots[0].id, ())
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();
    under_hanoi()
        .call_bulk_action::<AgendaItemResource, DeleteBulkAction>([slots[2].id], ())
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect();

    assert_write_event::<RecordUpdated>(&events, |event| {
        event.resource == agenda && event.change("title").is_some()
    });
    assert_write_event::<RecordUpdated>(&events, |event| {
        event.resource == agenda && event.change("confirmed").is_some()
    });
    assert_write_event::<RecordDeleted>(&events, |event| {
        event.resource == agenda && event.key == json!(slots[0].id)
    });
    assert_write_event::<BulkActionRan>(&events, |event| {
        event.resource == agenda && event.key == json!(slots[2].id)
    });
    Ok(())
}
