use app::admin::resources::{CategoryResource, PostResource, UserResource};
use app::models::{Category, Post, User};
use halogen::Status;
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_create_lands_on_the_new_records_edit_page(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let store = |title| {
        app.halogen()
            .store::<PostResource>(FormData::new().set(Post::user_id, author.id).set(Post::title, title))
            .acting_as(&author)
    };

    let response = store("Fresh").await;
    let post = Post::first_where(Post::title.eq("Fresh"))
        .await?
        .expect("the post was created");
    response.assert_redirect_to(app.halogen().edit_url::<PostResource>(post.id));

    let page = store("Fresher").follow_redirects().await;
    let post = Post::first_where(Post::title.eq("Fresher"))
        .await?
        .expect("the post was created");
    page.assert_halogen()
        .component("Halogen/Resources/Edit")
        .equals("record.id", post.id)
        .assert_notified(Status::Success, "Created.");
    Ok(())
}

#[laravel::test]
async fn a_create_the_user_may_not_edit_lands_on_the_list(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.halogen()
        .store::<UserResource>(
            FormData::new()
                .set(User::name, "Locked")
                .set(User::email, "new@locked.test")
                .set(User::password, "secret123"),
        )
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .resource("users")
        .assert_notified(Status::Success, "Created.");
    app.assert_database_has("users", json!({ "email": "new@locked.test" }))
        .await;
    Ok(())
}

#[laravel::test]
async fn a_save_stays_on_the_edit_page(app: Application) -> laravel::Result<()> {
    let author = User::factory().create().await?;
    let post = create!(Post::factory() { user: &author, title: "Draft" }).await?;
    let update = |title| {
        app.halogen()
            .update::<PostResource>(post.id, FormData::new().set(Post::title, title))
            .acting_as(&author)
    };

    update("Edited")
        .await
        .assert_redirect_to(app.halogen().edit_url::<PostResource>(post.id));
    update("Edited again")
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Edit")
        .equals("record.title", "Edited again")
        .assert_notified(Status::Success, "Saved.");
    Ok(())
}

#[laravel::test]
async fn a_save_goes_to_the_records_new_route_key(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    Category::create().name("Guides").slug("guides").await?;

    app.halogen()
        .update::<CategoryResource>(
            "guides",
            FormData::new()
                .set(Category::name, "Handbooks")
                .set(Category::slug, "handbooks"),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_to(app.halogen().edit_url::<CategoryResource>("handbooks"));
    Ok(())
}

#[laravel::test]
async fn a_save_the_user_may_no_longer_edit_lands_on_the_list(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let user = User::factory().create().await?;

    app.halogen()
        .update::<UserResource>(
            user.id,
            FormData::new()
                .set(User::name, &user.name)
                .set(User::email, "now@locked.test"),
        )
        .acting_as(&admin)
        .follow_redirects()
        .await
        .assert_halogen()
        .component("Halogen/Resources/Index")
        .assert_notified(Status::Success, "Saved.");
    Ok(())
}
