use app::models::{Post, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn text_inputs_hint_and_validate_their_variants(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    app.get("/admin/posts/create")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("resource.form.components.1.component", "TextInput")
        .equals("resource.form.components.1.name", "title")
        .equals("resource.form.components.1.required", true)
        .equals("resource.form.components.1.maxLength", 255)
        .missing("resource.form.components.1.type");
    app.get("/admin/users/create")
        .acting_as(&admin)
        .await
        .assert_inertia()
        .equals("resource.form.components.1.type", "email")
        .equals("resource.form.components.2.type", "password");

    let too_long = app
        .post("/admin/posts")
        .acting_as(&admin)
        .header("x-inertia", "true")
        .from("/admin/posts/create")
        .json(json!({ "user_id": admin.id.to_string(), "title": "x".repeat(256) }))
        .header("accept", "text/html, application/xhtml+xml")
        .await;
    too_long
        .assert_redirect_back_with_errors(&["title"])
        .assert_invalid_messages(&[("title", "255")]);
    app.get("/admin/posts/create")
        .acting_as(&admin)
        .with_cookies_from(&too_long)
        .await
        .assert_inertia()
        .has("errors.title");
    app.post("/admin/users")
        .acting_as(&admin)
        .header("accept", "application/json")
        .json(json!({ "name": "Ann", "email": "not-an-email", "password": "secret123" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["email"]);

    app.post("/admin/posts")
        .acting_as(&admin)
        .json(json!({ "user_id": admin.id.to_string(), "title": "x".repeat(255) }))
        .await
        .assert_redirect_to("/admin/posts");
    assert!(Post::first_where(Post::title.eq("x".repeat(255))).await?.is_some());
    Ok(())
}
