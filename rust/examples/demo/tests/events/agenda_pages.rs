//! A meetup's agenda as pages of its own: `AgendaItemResource` is nested under `MeetupResource`, so
//! the meetup's Agenda page lists its slots at `/meetups/{meetup}/agenda-items`, and each slot's
//! pages and writes reach the slots of that meetup alone.

use app::admin::resources::{AgendaItemResource, MeetupResource};
use app::models::{AgendaItem, Meetup, Role};
use halogen::Status;
use halogen::action::DeleteAction;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use laravel::time::civil;
use serde_json::{Value, json};

use crate::meetup;
use crate::support::staff;
use crate::support::{ActingAsStaff, forge};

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
        .acting_as_staff(&editor)
        .await
        .assert_halogen();
    page.component("Halogen/Resources/Index")
        .assert_can_see_table_records(slots.iter().map(|slot| slot.id))
        .assert_can_not_see_table_records([others[0].id])
        .equals("resource.slug", format!("meetups/{}/agenda-items", hanoi.id))
        .equals(
            "resource.breadcrumbs",
            json!([
                { "title": "Meetups", "url": "http://localhost/admin/forge/meetups" },
                { "title": "Rust Hanoi", "url": format!("http://localhost/admin/forge/meetups/{}", hanoi.id) },
            ]),
        );
    assert_eq!(
        items(page.prop("subNavigation").expect("the meetup's sub-navigation")),
        [
            (
                "View".to_owned(),
                format!("http://localhost/admin/forge/meetups/{}", hanoi.id)
            ),
            (
                "Edit".to_owned(),
                format!("http://localhost/admin/forge/meetups/{}/edit", hanoi.id)
            ),
            (
                "Agenda".to_owned(),
                format!("http://localhost/admin/forge/meetups/{}/agenda-items", hanoi.id)
            ),
        ]
    );
    // Each page of the meetup has its icon, so their labels line up.
    page.equals("subNavigation.2.icon", "list-ordered");

    app.halogen()
        .tenant(&forge)
        .under::<MeetupResource>(saigon.id)
        .index::<AgendaItemResource>()
        .acting_as_staff(&editor)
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
        .acting_as_staff(&editor)
        .await
        .assert_not_found();
    under_saigon()
        .edit::<AgendaItemResource>(doors)
        .acting_as_staff(&editor)
        .await
        .assert_not_found();
    under_saigon()
        .call_action::<AgendaItemResource, DeleteAction>(doors, ())
        .acting_as_staff(&editor)
        .await
        .assert_not_found();
    // A save goes back to the page it came from, with the toast of a record that is not there.
    let agenda = format!("/admin/forge/meetups/{}/agenda-items", saigon.id);
    under_saigon()
        .update_raw::<AgendaItemResource>(doors, json!({ "title": "Moved", "starts_at": "19:00" }))
        .acting_as_staff(&editor)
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
        .acting_as_staff(&editor)
        .await
        .assert_halogen()
        .component("Halogen/Resources/View");
    under_hanoi()
        .update_raw::<AgendaItemResource>(doors, json!({ "title": "Doors", "starts_at": "18:30" }))
        .acting_as_staff(&editor)
        .await
        .assert_redirect_to(format!("/admin/forge/meetups/{}/agenda-items/{doors}/edit", hanoi.id));
    assert_eq!(AgendaItem::find_or_fail(doors).await?.title, "Doors");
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
        .acting_as_staff(&editor)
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
        .acting_as_staff(&moderator)
        .await
        .assert_halogen()
        .assert_can_see_table_records(created.iter().map(|slot| slot.id));
    app.halogen()
        .tenant(&forge)
        .under::<MeetupResource>(hanoi.id)
        .store_raw::<AgendaItemResource>(json!({ "title": "Social", "starts_at": "21:00" }))
        .acting_as_staff(&moderator)
        .await
        .assert_redirect();
    assert_eq!(hanoi.agenda_items().count().await?, 1);
    Ok(())
}
