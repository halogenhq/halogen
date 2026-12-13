//! A meetup's programme through the newsroom's HTTP API: the venue's screen reads the evening's slots
//! under their meetup, and a slot of another meetup is out of its reach, whatever key it sends.

use app::models::{AgendaItem, Meetup, Role};
use halogen::testing::prelude::*;
use laravel::http::Method;
use laravel::testing::prelude::*;
use laravel::time::civil;

use crate::meetup;
use crate::support::{forge, staff};

/// A meetup called `title` with a slot called `slot`.
async fn with_slot(title: &str, slot: &str) -> laravel::Result<(Meetup, AgendaItem)> {
    let meetup = meetup(title).await?;
    let item = meetup
        .agenda_items()
        .create()
        .title(slot)
        .starts_at(civil::time(18, 30, 0, 0))
        .minutes(Some(30))
        .position(1)
        .await?;
    Ok((meetup, item))
}

#[laravel::test]
async fn the_programme_is_read_under_its_meetup_alone(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let (rust, opening) = with_slot("Rust Hanoi", "Opening talk").await?;
    let (_, other) = with_slot("Go Saigon", "Lightning talks").await?;
    let api = app.halogen().tenant(&forge).api(&editor);

    let programme = api
        .request(Method::GET, &format!("/meetups/{}/agenda-items", rust.id))
        .await;
    programme.assert_ok();
    let titles: Vec<String> = programme.json()["data"]
        .as_array()
        .expect("the meetup's slots")
        .iter()
        .filter_map(|slot| slot["title"].as_str().map(str::to_owned))
        .collect();
    assert_eq!(titles, ["Opening talk"]);
    api.request(
        Method::GET,
        &format!("/meetups/{}/agenda-items/{}", rust.id, opening.id),
    )
    .await
    .assert_ok();
    // Another meetup's slot is no slot of this one.
    api.request(Method::GET, &format!("/meetups/{}/agenda-items/{}", rust.id, other.id))
        .await
        .assert_problem_status(404);
    // A slot is reached through its meetup alone.
    api.request(Method::GET, &format!("/agenda-items/{}", opening.id))
        .await
        .assert_problem_status(404);
    Ok(())
}
