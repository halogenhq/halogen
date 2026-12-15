//! The post form's option forms: an editor tags a post with a topic the magazine hasn't covered
//! yet, creating the tag through the tag resource without leaving the post, and the reviewers'
//! portraits beside their names.

use app::admin::resources::PostResource;
use app::models::{Post, Role, Tag, User};
use halogen::schema::SelectOption;
use halogen::testing::FieldPath;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::json;

use crate::support::{forge, staff};

#[laravel::test]
async fn an_editor_creates_a_tag_from_the_post_form_which_the_select_chooses(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor = staff(Role::Editor).await?;
    let create = app
        .halogen()
        .tenant(&forge)
        .create::<PostResource>()
        .acting_as_past_challenge(&editor)
        .await
        .assert_halogen()
        .resource::<PostResource>();
    assert_eq!(
        create.form_field(FieldPath::relationship(Post::tags))["createOptionForm"],
        true
    );
    assert!(
        create
            .form_field(FieldPath::relationship(Post::tags))
            .get("editOptionForm")
            .is_none()
    );

    // The modal shows the tag resource's own create form.
    let modal = app
        .halogen()
        .tenant(&forge)
        .option_form::<PostResource>(FieldPath::relationship(Post::tags))
        .acting_as_past_challenge(&editor)
        .await
        .assert_option_form();
    assert_eq!(modal.heading, "Create tag");
    assert_eq!(modal.resource_url, "/admin/forge/tags");
    let form = serde_json::to_value(&modal.form)?;
    let fields: Vec<_> = form["components"]
        .as_array()
        .expect("the tag form's fields")
        .iter()
        .map(|field| field["name"].clone())
        .collect();
    assert_eq!(fields, [json!("name"), json!("handle")]);

    // The tag saves through the tag resource's write path, and comes back as the option to choose.
    let kotlin = || {
        app.halogen()
            .tenant(&forge)
            .create_option::<PostResource, Tag>(
                FieldPath::relationship(Post::tags),
                FormData::new().set(Tag::name, "Kotlin").set(Tag::handle, "kotlin"),
            )
            .acting_as_past_challenge(&editor)
    };
    let back = kotlin().from("/admin/forge/posts/create").follow_redirects().await;
    let tag = Tag::first_where(Tag::name.eq("Kotlin"))
        .await?
        .expect("the tag is created");
    back.assert_halogen()
        .component("Halogen/Resources/Create")
        .flash("option.value", tag.id.to_string())
        .flash("option.label", "Kotlin");

    // The tag resource's validation holds: its name is unique.
    kotlin()
        .header("accept", "application/json")
        .await
        .assert_halogen_invalid((Tag::name, Tag::handle));
    Ok(())
}

#[laravel::test]
async fn a_writer_whom_the_tag_policy_keeps_from_creating_tags_sees_no_create_button(
    app: Application,
) -> laravel::Result<()> {
    let forge = forge().await?;
    let author = staff(Role::Author).await?;
    let create = app
        .halogen()
        .tenant(&forge)
        .create::<PostResource>()
        .acting_as_past_challenge(&author)
        .await
        .assert_halogen()
        .resource::<PostResource>();
    assert!(
        create
            .form_field(FieldPath::relationship(Post::tags))
            .get("createOptionForm")
            .is_none()
    );

    app.halogen()
        .tenant(&forge)
        .option_form::<PostResource>(FieldPath::relationship(Post::tags))
        .acting_as_past_challenge(&author)
        .await
        .assert_forbidden();
    app.halogen()
        .tenant(&forge)
        .create_option::<PostResource, Tag>(
            FieldPath::relationship(Post::tags),
            FormData::new().set(Tag::name, "Go").set(Tag::handle, "go"),
        )
        .acting_as_past_challenge(&author)
        .await
        .assert_forbidden();
    assert!(Tag::first_where(Tag::name.eq("Go")).await?.is_none());

    // A select without an option form has none to open, whoever asks.
    let editor = staff(Role::Editor).await?;
    app.halogen()
        .tenant(&forge)
        .option_form::<PostResource>(Post::category_id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn the_reviewers_show_with_their_portraits(app: Application) -> laravel::Result<()> {
    let forge = forge().await?;
    let editor =
        create!(User::factory().has(User::publications, &forge) { name: "Eve Editor", email: "eve@editor.example", avatar: "avatars/eve.png" }).await?;
    let options = app
        .halogen()
        .tenant(&forge)
        .search("eve@")
        .options::<PostResource>(Post::reviewer_id)
        .acting_as_past_challenge(&editor)
        .await
        .assert_options();
    assert_eq!(
        options,
        [SelectOption {
            value: editor.id.to_string(),
            label: "Eve Editor (eve@editor.example)".into(),
            image: Some("/storage/avatars/eve.png".into()),
            ..SelectOption::default()
        }]
    );
    Ok(())
}
