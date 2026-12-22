//! What the post's content holds beyond text: meetup cards, which the editor previews and the website
//! renders, and @-mentions of the staff, which the editor finds as the policy lets its user see them.

use app::admin::resources::PostResource;
use app::models::{Meetup, Post, Role, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::{Value, json};

use crate::support::{forge, staff};

const BLOCK: &str = "/admin/forge/posts/fields/content/blocks/meetup-card";

/// The card of the meetup `id` as the editor writes it.
fn card(id: i64) -> String {
    format!(r#"<div data-type="customBlock" data-id="meetup-card" data-config="{{&quot;meetup_id&quot;:{id}}}"></div>"#)
}

/// A mention of `user` as the editor writes it.
fn mention(user: &User) -> String {
    format!(
        r#"<span data-type="mention" data-id="{}" data-label="{}" data-mention-suggestion-char="@">@{}</span>"#,
        user.id, user.name, user.name
    )
}

#[laravel::test]
async fn the_content_keeps_only_the_cards_it_declares_with_their_own_config(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = staff(Role::Author).await?;
    let meetup = create!(Meetup::factory() { title: "Rust Hanoi" }).await?;

    let content = app
        .halogen()
        .tenant(&forge)
        .create::<PostResource>()
        .acting_as_past_challenge(&author)
        .await
        .assert_halogen()
        .resource::<PostResource>()
        .form_field(Post::content)
        .clone();
    assert_eq!(
        content["customBlocks"],
        json!([{ "id": "meetup-card", "label": "Meetup card", "icon": "calendar-days" }])
    );
    assert_eq!(content["mentions"], json!(true));
    assert!(content["toolbarButtons"].to_string().contains("\"customBlocks\""));

    app.halogen().tenant(&forge)
        .store_raw::<PostResource>(json!({
            "title": "Meetups",
            "content": format!(
                r#"<div data-type="customBlock" data-id="poll" data-config="{{}}"><p>Vote</p></div>{}{}{}<p>{}</p>"#,
                format_args!(
                    r#"<div data-type="customBlock" data-id="meetup-card" data-config="{{&quot;meetup_id&quot;:{},&quot;admin&quot;:true}}" onclick="steal()"></div>"#,
                    meetup.id
                ),
                r#"<div data-type="customBlock" data-id="meetup-card" data-config="{&quot;meetup_id&quot;:&quot;soon&quot;}"></div>"#,
                r#"<span data-type="mergeTag" data-id="first_name">{{ First name }}</span>"#,
                mention(&author),
            ),
        }))
        .acting_as_past_challenge(&author)
        .await
        .assert_redirect_contains("/edit");

    let post = Post::first_where(Post::title.eq("Meetups")).await?.expect("created");
    assert_eq!(
        post.content,
        Some(format!(
            "{}<span>{{{{ First name }}}}</span><p>{}</p>",
            card(meetup.id),
            mention(&author)
        )),
        "an undeclared block and a config that isn't the card's are dropped, a card's config keeps only its own \
         keys, and a merge tag that the post doesn't declare is plain text"
    );
    Ok(())
}

#[laravel::test]
async fn a_card_is_inserted_through_its_form_which_the_server_validates(app: Application) -> laravel::Result<()> {
    let author = staff(Role::Author).await?;
    let next = create!(Meetup::factory() { title: "Rust Hanoi" }).await?;
    let past = create!(Meetup::factory() {
        title: "Rust Da Nang",
        starts_at: laravel::now().minus(1.week()).timestamp(),
    })
    .await?;

    let form = app
        .get(BLOCK)
        .acting_as_past_challenge(&author)
        .await
        .assert_ok()
        .json();
    assert_eq!(form["heading"], json!("Meetup card"));
    let select = &form["form"]["components"][0];
    assert_eq!(
        (&select["name"], &select["required"]),
        (&json!("meetup_id"), &json!(true))
    );
    assert_eq!(
        select["options"],
        json!([{ "value": next.id.to_string(), "label": "Rust Hanoi" }]),
        "a card invites to a meetup to come"
    );

    let preview = |values: Value| app.post(BLOCK).json(values).acting_as_past_challenge(&author);
    preview(json!({ "meetup_id": past.id }))
        .header("accept", "application/json")
        .await
        .assert_unprocessable()
        .assert_invalid(&["meetup_id"]);
    let card = preview(json!({ "meetup_id": next.id })).await.assert_ok().json();
    assert_eq!(card["config"], json!({ "meetup_id": next.id }));
    let shown = card["preview"].as_str().expect("the preview's HTML");
    assert!(
        shown.contains("<h3>Rust Hanoi</h3>") && shown.contains("Online"),
        "{shown}"
    );

    // A block that the editor doesn't declare has no form.
    app.get("/admin/forge/posts/fields/content/blocks/poll")
        .acting_as_past_challenge(&author)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn a_saved_card_keeps_its_preview_once_its_meetup_starts_is_called_off_or_is_deleted(
    app: Application,
) -> laravel::Result<()> {
    let author = staff(Role::Author).await?;
    let meetup = create!(Meetup::factory() { title: "Rust Hanoi" }).await?;
    let stored = |config: Value| {
        app.post(format!("{BLOCK}/preview"))
            .json(config)
            .acting_as_past_challenge(&author)
            .header("accept", "application/json")
    };
    let preview = |answer: Value| answer["preview"].as_str().expect("the preview's HTML").to_owned();

    Meetup::find_or_fail(meetup.id)
        .await?
        .update()
        .starts_at(laravel::now().minus(1.day()).timestamp())
        .await?;
    app.post(BLOCK)
        .json(json!({ "meetup_id": meetup.id }))
        .acting_as_past_challenge(&author)
        .header("accept", "application/json")
        .await
        .assert_unprocessable();
    let started = stored(json!({ "meetup_id": meetup.id })).await.assert_ok().json();
    assert_eq!(started["config"], json!({ "meetup_id": meetup.id }));
    assert!(
        preview(started).contains("<h3>Rust Hanoi</h3>"),
        "a card that the content holds is previewed, though its form offers only meetups to come"
    );

    Meetup::find_or_fail(meetup.id)
        .await?
        .update()
        .cancelled_at(Some(laravel::now().timestamp()))
        .await?;
    let cancelled = preview(stored(json!({ "meetup_id": meetup.id })).await.assert_ok().json());
    assert!(cancelled.contains("Called off"), "{cancelled}");

    Meetup::find_or_fail(meetup.id).await?.delete().await?;
    let deleted = preview(stored(json!({ "meetup_id": meetup.id })).await.assert_ok().json());
    assert_eq!(deleted, "", "the website renders nothing for it either");

    stored(json!({ "meetup_id": "soon" })).await.assert_unprocessable();
    app.post("/admin/forge/posts/fields/content/blocks/poll/preview")
        .json(json!({}))
        .acting_as_past_challenge(&author)
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn the_website_preview_shows_the_post_as_its_editor_does(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = staff(Role::Author).await?;
    let editor =
        create!(User::factory().has(User::publications, &forge) { name: "Ann Tran", role: Role::Editor }).await?;
    let meetup = create!(Meetup::factory() { title: "Rust Hanoi" }).await?;
    let content = format!(
        "<h2>See you there</h2>{}<p>{}, can you check the date?</p>",
        card(meetup.id),
        mention(&editor)
    );
    app.halogen()
        .tenant(&forge)
        .store_raw::<PostResource>(json!({ "title": "Rust Hanoi returns", "content": content }))
        .acting_as_past_challenge(&author)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("Rust Hanoi returns"))
        .await?
        .expect("created");

    // What the editor shows: the stored content, with the card as the server previews it.
    let preview = app
        .post(BLOCK)
        .json(json!({ "meetup_id": meetup.id }))
        .acting_as_past_challenge(&author)
        .await
        .assert_ok()
        .json();
    let stored = post.content.clone().expect("the content");
    let shown = stored.replace(&card(meetup.id), preview["preview"].as_str().expect("the preview"));
    assert_ne!(shown, stored, "the card is previewed");

    let edit = app
        .halogen()
        .tenant(&forge)
        .edit::<PostResource>(post.id)
        .acting_as_past_challenge(&author)
        .await
        .assert_halogen();
    let link = edit
        .prop("actionStates")
        .and_then(|states| states["preview"]["url"].as_str())
        .expect("the preview's link")
        .to_owned();
    assert!(link.contains("signature=") && link.contains("expires="), "{link}");

    let page = app.get(&link).await.assert_ok().text();
    assert!(page.contains(&shown), "the website renders {shown} in {page}");
    assert!(page.contains("<h1>Rust Hanoi returns</h1>"), "{page}");
    app.get(link.replace("signature=", "signature=x"))
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn the_view_page_shows_the_card_as_the_website_does(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let meetup = create!(Meetup::factory() { title: "Rust Hanoi" }).await?;
    let post = create!(Post::factory() {
        user: &editor,
        content: format!("<p>Join us.</p>{}<p>Bring a laptop.</p>", card(meetup.id)),
    })
    .recycle(&forge)
    .await?;
    let shown = async || {
        let view = app
            .halogen()
            .tenant(&forge)
            .show::<PostResource>(post.id)
            .acting_as_past_challenge(&editor)
            .await
            .assert_halogen();
        let content = view.prop("record.content").and_then(Value::as_str);
        content.expect("the article").to_owned()
    };

    let article = shown().await;
    assert!(
        article.starts_with("<p>Join us.</p><aside class=\"meetup-card\">")
            && article.contains("<h3>Rust Hanoi</h3>")
            && article.contains("<p>Bring a laptop.</p>"),
        "{article}"
    );

    Meetup::find_or_fail(meetup.id).await?.delete().await?;
    assert_eq!(shown().await, "<p>Join us.</p><p>Bring a laptop.</p>");
    Ok(())
}

#[laravel::test]
async fn a_mention_finds_the_staff_that_the_writer_may_see(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor =
        create!(User::factory().has(User::publications, &forge) { name: "Ann Tran", email: "ann@theforge.example", role: Role::Editor }).await?;
    let author = create!(User::factory().has(User::publications, &forge) { name: "Anh Vo", email: "anh@theforge.example", role: Role::Author }).await?;
    create!(User::factory().has(User::publications, &forge) { name: "Binh Le", email: "binh@theforge.example", role: Role::Author }).await?;
    let mentions = |user: &User, search: &str| {
        app.get(format!("/admin/forge/posts/fields/content/mentions?search={search}"))
            .acting_as_past_challenge(user)
    };

    // An editor finds colleagues by name or email, labelled by name.
    let found = mentions(&editor, "an").await.assert_ok().json();
    assert_eq!(
        found,
        json!([
            { "value": author.id.to_string(), "label": "Anh Vo" },
            { "value": editor.id.to_string(), "label": "Ann Tran" },
        ])
    );
    assert_eq!(
        mentions(&editor, "binh@").await.assert_ok().json()[0]["label"],
        json!("Binh Le")
    );

    // A writer reaches only their own staff record, and a moderator has no staff list.
    assert_eq!(
        mentions(&author, "an").await.assert_ok().json(),
        json!([{ "value": author.id.to_string(), "label": "Anh Vo" }])
    );
    mentions(&staff(Role::Moderator).await?, "an").await.assert_forbidden();
    Ok(())
}
