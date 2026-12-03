use app::admin::resources::MeetupResource;
use app::models::{Meetup, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn markdown_is_stored_as_written_since_it_is_sanitized_when_rendered(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let notes = "## Agenda\n\n- **Talks**\n- <b onclick=\"order()\">Pizza</b>";

    let create = app
        .halogen()
        .create::<MeetupResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    assert_eq!(create.form_field("notes")["component"], json!("MarkdownEditor"));
    assert_eq!(create.form_field("notes")["maxLength"], json!(10_000));

    app.halogen()
        .store_raw::<MeetupResource>(json!({ "title": "Rust night", "starts_at": "18:30", "notes": notes }))
        .acting_as(&admin)
        .await
        .assert_redirect_contains("/edit");
    let saved = Meetup::first_where(Meetup::title.eq("Rust night"))
        .await?
        .expect("created");
    assert_eq!(saved.notes.as_deref(), Some(notes));

    app.halogen()
        .update_raw::<MeetupResource>(
            saved.id,
            json!({ "title": "Rust night", "starts_at": "18:30", "notes": null }),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_to(format!("/admin/meetups/{}/edit", saved.id));
    assert_eq!(Meetup::find_or_fail(saved.id).await?.notes, None);

    app.halogen()
        .update_raw::<MeetupResource>(
            saved.id,
            json!({ "title": "Rust night", "starts_at": "18:30", "notes": "x".repeat(10_001) }),
        )
        .acting_as(&admin)
        .header("accept", "application/json")
        .await
        .assert_unprocessable()
        .assert_invalid(&["notes"]);
    Ok(())
}
