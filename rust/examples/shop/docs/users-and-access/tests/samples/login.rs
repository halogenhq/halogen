//! The samples of docs/users/login.md whose effect only a login shows.

use app::models::User;
use app::policies::AdminPolicy;
use halogen::Panel;
use halogen_react::React;
use laravel::model::create;
use laravel::testing::prelude::*;
use users_and_access::login::lowercase_address::TeamLogin;

fn with_any_case() -> Application {
    app::testing::create_with(
        Panel::new(AdminPolicy::view_panel)
            .renderer::<React>()
            .login::<TeamLogin>(),
    )
}

#[laravel::test(app = with_any_case)]
async fn a_login_takes_the_address_in_any_case(app: Application) -> laravel::Result<()> {
    let ana = create!(User::factory() { email: "ana@example.com" }).await?;

    app.post("/admin/login")
        .json(json!({ "email": "", "password": "password" }))
        .await
        .assert_invalid(&["email"]);
    app.post("/admin/login")
        .json(json!({ "email": "Ana@Example.com", "password": "password" }))
        .await
        .assert_redirect_to("/admin")
        .assert_authenticated_as(&ana);
    Ok(())
}
