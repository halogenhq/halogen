use app::admin::resources::{MeetupResource, PostResource, TagResource};
use app::models::{Audience, Meetup, Post, Tag, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;
use laravel::time::civil;
use serde_json::Value;

/// The names of the tags that the post links, by name.
async fn tag_names(post: &Post) -> laravel::Result<Vec<String>> {
    let tags = post.tags().query().order_by(Tag::name).get().await?;
    Ok(tags.into_iter().map(|tag| tag.name).collect())
}

async fn tags() -> laravel::Result<[Tag; 3]> {
    Ok([
        Tag::create().name("Rust").await?,
        Tag::create().name("Laravel").await?,
        Tag::create().name("React").await?,
    ])
}

#[laravel::test]
async fn a_belongs_to_many_select_syncs_the_chosen_records_through_the_join_table(
    app: Application,
) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let [rust, laravel, react] = tags().await?;

    let create = app
        .halogen()
        .create::<PostResource>()
        .acting_as(&author)
        .await
        .assert_halogen();
    let field = create.form_field("tags");
    assert_eq!(field["component"], "Select");
    assert_eq!(field["multiple"], true);
    assert_eq!(field["relationship"], json!({ "titleAttribute": "name" }));
    assert_eq!(field["default"], json!([]));
    assert!(field.get("options").is_none(), "the options come from the endpoint");
    let options = app
        .halogen()
        .search("r")
        .options::<PostResource>("tags")
        .acting_as(&author)
        .await
        .json();
    let labels: Vec<&Value> = options
        .as_array()
        .expect("options")
        .iter()
        .map(|o| &o["label"])
        .collect();
    assert_eq!(labels, ["Laravel", "React", "Rust"], "ordered by title");

    app.halogen()
        .store::<PostResource>(
            FormData::new()
                .set(Post::user_id, author.id)
                .set(Post::title, "Tagged")
                .set_relationship(Post::tags, [rust.id, react.id]),
        )
        .acting_as(&author)
        .await
        .assert_redirect_contains("/edit");
    let post = Post::first_where(Post::title.eq("Tagged")).await?.expect("created");
    assert_eq!(tag_names(&post).await?, ["React", "Rust"]);

    // The edit page starts with the linked records, labelled before any search.
    app.halogen()
        .edit::<PostResource>(post.id)
        .acting_as(&author)
        .await
        .assert_halogen()
        .equals("record.tags", json!([rust.id.to_string(), react.id.to_string()]))
        .equals(
            "optionLabels.tags",
            json!([
                { "value": rust.id.to_string(), "label": "Rust" },
                { "value": react.id.to_string(), "label": "React" },
            ]),
        );

    // A save links exactly the chosen records, and one that leaves the field out keeps them.
    let update = |input: FormData<Post>| app.halogen().update::<PostResource>(post.id, input).acting_as(&author);
    let renamed = || FormData::new().set(Post::title, "Renamed");
    update(
        FormData::new()
            .set(Post::title, "Tagged")
            .set_relationship(Post::tags, [laravel.id, rust.id]),
    )
    .await
    .assert_redirect_to(format!("/admin/posts/{}/edit", post.id));
    assert_eq!(tag_names(&post).await?, ["Laravel", "Rust"]);
    update(renamed()).await.assert_redirect_contains("/edit");
    assert_eq!(tag_names(&post).await?, ["Laravel", "Rust"]);
    update(renamed().set_relationship(Post::tags, Vec::<i64>::new()))
        .await
        .assert_redirect_contains("/edit");
    assert!(tag_names(&post).await?.is_empty());

    update(renamed().set_relationship(Post::tags, [rust.id, 999_999]))
        .await
        .assert_unprocessable()
        .assert_invalid(&["tags"]);
    for tags in [json!(["x"]), json!(rust.id), json!([null])] {
        app.halogen()
            .update_raw::<PostResource>(post.id, json!({ "title": "Renamed", "tags": tags }))
            .acting_as(&author)
            .await
            .assert_unprocessable()
            .assert_invalid(&["tags"]);
    }
    update(renamed().set_relationship(Post::tags, [999_999]))
        .await
        .assert_invalid_messages(&[("tags", "The selected tags is invalid.")]);
    assert!(tag_names(&post).await?.is_empty());
    app.assert_database_count("post_tag", 0).await;
    Ok(())
}

#[laravel::test]
async fn a_user_who_may_not_list_the_related_records_keeps_the_linked_ones(app: Application) -> laravel::Result<()> {
    let writer = create!(User::factory() { email: "writer@posts-only.test" }).await?;
    let [rust, laravel, _] = tags().await?;
    let post = create!(Post::factory() { user: &writer, title: "Mine" }).await?;
    post.tags().sync([rust.id]).await?;

    app.halogen()
        .options::<PostResource>("tags")
        .acting_as(&writer)
        .await
        .assert_forbidden();
    let update = |tags: Vec<i64>| {
        app.halogen()
            .update::<PostResource>(
                post.id,
                FormData::new()
                    .set(Post::title, "Mine")
                    .set_relationship(Post::tags, tags),
            )
            .acting_as(&writer)
    };
    update(vec![laravel.id])
        .await
        .assert_unprocessable()
        .assert_invalid(&["tags"]);
    update(vec![rust.id]).await.assert_redirect_contains("/edit");
    assert_eq!(tag_names(&post).await?, ["Rust"]);
    update(vec![]).await.assert_redirect_contains("/edit");
    assert!(tag_names(&post).await?.is_empty(), "removing a record needs no listing");
    Ok(())
}

#[laravel::test]
async fn a_sync_that_fails_rolls_the_write_back(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let [rust, laravel, _] = tags().await?;
    let post = create!(Post::factory() { user: &author, title: "Kept" }).await?;
    post.tags().sync([rust.id]).await?;
    db::query!(
        "CREATE FUNCTION refuse_laravel_tags() RETURNS trigger AS $$
         BEGIN
             IF NEW.tag_id = (SELECT id FROM tags WHERE name = 'Laravel') THEN RAISE EXCEPTION 'refused'; END IF;
             RETURN NEW;
         END;
         $$ LANGUAGE plpgsql;
         CREATE TRIGGER refuse_laravel_tags BEFORE INSERT ON post_tag
             FOR EACH ROW EXECUTE FUNCTION refuse_laravel_tags();"
    )
    .unprepared()
    .await?;

    app.halogen()
        .store::<PostResource>(
            FormData::new()
                .set(Post::user_id, author.id)
                .set(Post::title, "Refused")
                .set_relationship(Post::tags, [laravel.id]),
        )
        .acting_as(&author)
        .from("/admin/posts/create")
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "Something went wrong, so nothing was saved. Try again.");
    app.assert_database_missing("posts", json!({ "title": "Refused" }))
        .await;

    app.halogen()
        .update::<PostResource>(
            post.id,
            FormData::new()
                .set(Post::title, "Changed")
                .set_relationship(Post::tags, [laravel.id]),
        )
        .acting_as(&author)
        .from(&format!("/admin/posts/{}/edit", post.id))
        .follow_redirects()
        .await
        .assert_halogen()
        .assert_notified(Status::Danger, "Something went wrong, so nothing was saved. Try again.");
    assert_eq!(Post::find_or_fail(post.id).await?.title, "Kept");
    assert_eq!(tag_names(&post).await?, ["Rust"], "the detach rolled back too");
    Ok(())
}

#[laravel::test]
async fn a_relationship_checkbox_list_offers_the_related_resources_records(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let ann = create!(User::factory() { email: "ann@author.test" }).await?;
    let anns = create!(Post::factory() { user: &ann, title: "Ann's" }).await?;
    let admins = create!(Post::factory() { user: &admin, title: "Admin's" }).await?;

    let create = app
        .halogen()
        .create::<TagResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    let posts = create.form_field("posts");
    assert_eq!(posts["component"], "CheckboxList");
    assert_eq!(posts["relationship"], json!({ "titleAttribute": "title" }));
    assert_eq!(
        (&posts["columns"], &posts["bulkToggleable"]),
        (&json!({ "sm": 2 }), &json!(true))
    );
    // An author lists only their own posts, which are all they may check.
    let offered = app
        .halogen()
        .options::<TagResource>("posts")
        .acting_as(&ann)
        .await
        .json();
    assert_eq!(offered, json!([{ "value": anns.id.to_string(), "label": "Ann's" }]));

    app.halogen()
        .store::<TagResource>(
            FormData::new()
                .set(Tag::name, "Mixed")
                .set_relationship(Tag::posts, [anns.id, admins.id]),
        )
        .acting_as(&ann)
        .await
        .assert_unprocessable()
        .assert_invalid(&["posts"]);
    app.assert_database_missing("tags", json!({ "name": "Mixed" })).await;
    app.halogen()
        .store::<TagResource>(
            FormData::new()
                .set(Tag::name, "Both")
                .set_relationship(Tag::posts, [anns.id, admins.id]),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_contains("/edit");
    let both = Tag::first_where(Tag::name.eq("Both")).await?.expect("created");
    let titles: Vec<String> = both.posts().get().await?.into_iter().map(|post| post.title).collect();
    assert_eq!(titles.len(), 2);

    // Ann keeps the admin's post on the tag, which she can't see, when she unchecks her own.
    app.halogen()
        .update::<TagResource>(
            both.id,
            FormData::new()
                .set(Tag::name, "Both")
                .set_relationship(Tag::posts, [admins.id]),
        )
        .acting_as(&ann)
        .await
        .assert_redirect_contains("/edit");
    let linked: Vec<i64> = both.posts().get().await?.into_iter().map(|post| post.id).collect();
    assert_eq!(linked, [admins.id]);
    Ok(())
}

#[laravel::test]
async fn a_checkbox_list_writes_several_of_its_options(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    let create = app
        .halogen()
        .create::<MeetupResource>()
        .acting_as(&admin)
        .await
        .assert_halogen();
    let audiences = create.form_field("audiences");
    assert_eq!(audiences["component"], "CheckboxList");
    assert_eq!(
        audiences["options"][1],
        json!({ "value": "experts", "label": "Experts" })
    );
    assert_eq!(audiences["default"], json!([]));

    app.halogen()
        .store::<MeetupResource>(
            FormData::new()
                .set(Meetup::title, "Rust night")
                .set(Meetup::starts_at, civil::time(18, 30, 0, 0))
                .set(Meetup::audiences, vec![Audience::Beginners, Audience::Teams]),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_contains("/edit");
    let saved = Meetup::first_where(Meetup::title.eq("Rust night"))
        .await?
        .expect("created");
    assert_eq!(saved.audiences.0, [Audience::Beginners, Audience::Teams]);
    for invalid in [json!(["beginners", "managers"]), json!("beginners")] {
        app.halogen()
            .store_raw::<MeetupResource>(json!({ "title": "Rust night", "starts_at": "18:30", "audiences": invalid }))
            .acting_as(&admin)
            .await
            .assert_unprocessable()
            .assert_invalid(&["audiences"]);
    }
    Ok(())
}
