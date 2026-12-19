//! The Tags plugin, the crate `halogen-tags`: a meetup's topics are Spatie's tags of the type `topic`, one set that both
//! titles share, which the editors name and keep on the Topics page and among which the community team chooses. The
//! crate's own tests cover the field, the filter and the page in depth.

use app::admin::resources::MeetupResource;
use app::admin::topics::plugin;
use app::models::{Role, User};
use halogen::testing::assert_plugin_conforms;
use halogen::testing::prelude::*;
use halogen_react::React;
use halogen_tags::spatie_tags::{self, HasTags, Tag};
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{Masthead, forge, staff};
use crate::{input, meetup};

async fn topic(en: &str, vi: &str) -> laravel::Result<Tag> {
    spatie_tags::Tags::new("en")?
        .create(json!({ "en": en, "vi": vi }), Some("topic"))
        .await
}

#[test]
fn the_tags_plugin_conforms() {
    assert_plugin_conforms::<User, React>(plugin());
}

#[laravel::test]
async fn the_editors_keep_the_topics_on_their_page(app: Application) -> laravel::Result<()> {
    let masthead = Masthead::hire().await?;
    let rust = topic("Rust", "Rust").await?;
    topic("Community", "Cộng đồng").await?;
    meetup("Rust Hanoi").await?.taggable().attach(&[rust.id]).await?;

    let page = app
        .get("/admin/forge/topics")
        .acting_as_past_challenge(&masthead.editor)
        .await
        .assert_ok()
        .assert_halogen();
    page.assert_count_table_records(2)
        .equals("records.data.0.name", "Rust")
        .equals("records.data.1.name", "Community");
    // The counts come once the table shows, as a lazy column's values do.
    page.reload_only(&["lazyStates"])
        .await
        .equals(&format!("lazyStates.{}.records", rust.id), 1);
    for member in [&masthead.moderator, &masthead.author, &masthead.viewer] {
        app.get("/admin/forge/topics")
            .acting_as_past_challenge(member)
            .await
            .assert_forbidden();
    }
    Ok(())
}

#[laravel::test]
async fn the_community_team_chooses_among_the_topics_and_an_editor_names_one(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let moderator = staff(Role::Moderator).await?;
    let editor = staff(Role::Editor).await?;
    let rust = topic("Rust", "Rust").await?;
    let saved = meetup("Rust Hanoi").await?;
    let edit = app.halogen().tenant(&forge).edit_url::<MeetupResource>(saved.id);

    app.halogen()
        .tenant(&forge)
        .update_raw::<MeetupResource>(
            saved.id,
            input("Rust Hanoi", json!({ "topics": [{ "id": rust.id, "name": "Rust" }] })),
        )
        .acting_as_past_challenge(&moderator)
        .await
        .assert_redirect_to(&edit);
    app.halogen()
        .tenant(&forge)
        .update_raw::<MeetupResource>(
            saved.id,
            input("Rust Hanoi", json!({ "topics": [{ "name": "Tokio" }] })),
        )
        .acting_as_past_challenge(&moderator)
        .submitted_from(&edit)
        .await
        .assert_redirect_back_with_errors(&["topics.0"]);
    let topics = saved.taggable().tags_with_type(Some("topic")).get().await?;
    assert_eq!(topics.iter().map(|topic| topic.id).collect::<Vec<_>>(), [rust.id]);

    app.halogen()
        .tenant(&forge)
        .update_raw::<MeetupResource>(
            saved.id,
            input(
                "Rust Hanoi",
                json!({ "topics": [{ "id": rust.id, "name": "Rust" }, { "name": "Tokio" }] }),
            ),
        )
        .acting_as_past_challenge(&editor)
        .await
        .assert_redirect_to(&edit);
    let topics = saved.taggable().tags_with_type(Some("topic")).get().await?;
    assert_eq!(topics.len(), 2);
    assert_eq!(topics[1].name.0["en"], "Tokio");
    Ok(())
}

#[laravel::test]
async fn the_meetups_list_keeps_those_of_a_topic(app: Application) -> laravel::Result<()> {
    let moderator = staff(Role::Moderator).await?;
    let (rust, react) = (topic("Rust", "Rust").await?, topic("React", "React").await?);
    let rust_hanoi = meetup("Rust Hanoi").await?;
    rust_hanoi.taggable().attach(&[rust.id]).await?;
    let forms = meetup("Accessible forms").await?;
    forms.taggable().attach(&[react.id]).await?;

    let list = app
        .get(format!("/admin/forge/meetups?filter[topics][]={}", rust.id))
        .acting_as_past_challenge(&moderator)
        .await
        .assert_ok()
        .assert_halogen();
    list.assert_count_table_records(1)
        .assert_can_see_table_records([rust_hanoi.id]);
    list.reload_only(&["lazyStates"])
        .await
        .equals(&format!("lazyStates.{}.topic_names", rust_hanoi.id), json!(["Rust"]));
    Ok(())
}

#[laravel::test]
async fn the_meetups_form_loads_the_tags_module_and_the_dashboard_doesnt(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let saved = meetup("Rust Hanoi").await?;
    let tags = r#"href="http://localhost/vendor/tags/"#;
    let dashboard = app.get("/admin/forge").acting_as_past_challenge(&editor).await.text();
    assert!(
        !dashboard.contains(tags),
        "the dashboard, which shows no topics, loads the Tags plugin's module"
    );
    assert!(dashboard.contains(r#"<meta name="halogen-module-stylesheets" content="">"#));
    let edit = app.halogen().tenant(&forge).edit_url::<MeetupResource>(saved.id);
    let form = app.get(&edit).acting_as_past_challenge(&editor).await.text();
    assert!(form.contains(r#"<link rel="modulepreload" href="http://localhost/vendor/tags/halogen-tags.js?id="#));
    assert!(form.contains(r#"<link rel="stylesheet" href="http://localhost/vendor/tags/halogen-tags.css?id="#));
    Ok(())
}
