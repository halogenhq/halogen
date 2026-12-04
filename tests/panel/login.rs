//! Logging in to the panel: the password check, the intended page, the throttle, and the staff
//! member that `make:halogen-user` creates.

use app::admin::resources::StaffResource;
use app::models::{Role, User};
use halogen::events::LoginFailed;
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;
use laravel::{event, task};

use crate::support::staff;

#[laravel::test]
async fn staff_log_in_through_the_panel(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;

    app.post("/admin/login")
        .json(json!({ "email": editor.email, "password": "wrong" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["email"]);

    let login = app
        .post("/admin/login")
        .json(json!({ "email": editor.email, "password": "password" }))
        .await;
    login.assert_redirect_to("/admin");
    app.get("/admin").with_cookies_from(&login).await.assert_ok();
    Ok(())
}

#[laravel::test]
async fn logged_in_staff_skip_the_login_page_and_return_to_the_intended_page(app: Application) -> laravel::Result<()> {
    let admin = staff(Role::Admin).await?;
    app.get("/admin/login")
        .acting_as(&admin)
        .await
        .assert_redirect_to("/admin");

    let guest = app.halogen().index::<StaffResource>().await;
    guest.assert_redirect_to("/admin/login");
    app.post("/admin/login")
        .with_cookies_from(&guest)
        .json(json!({ "email": admin.email, "password": "password" }))
        .await
        .assert_redirect_to("/admin/staff");
    Ok(())
}

#[laravel::test]
async fn logins_are_throttled(app: Application) -> laravel::Result<()> {
    let editor = staff(Role::Editor).await?;
    for _ in 0..5 {
        app.post("/admin/login")
            .json(json!({ "email": editor.email, "password": "wrong" }))
            .await
            .assert_unprocessable();
    }
    app.post("/admin/login")
        .json(json!({ "email": editor.email, "password": "password" }))
        .await
        .assert_status(429);
    Ok(())
}

#[laravel::test]
async fn one_address_that_tries_many_accounts_is_throttled_after_the_fifth(app: Application) -> laravel::Result<()> {
    // The whole newsroom logs in from the office's one address: a success doesn't count.
    for _ in 0..6 {
        let member = staff(Role::Author).await?;
        app.post("/admin/login")
            .json(json!({ "email": member.email, "password": "password" }))
            .await
            .assert_redirect_to("/admin");
    }

    // A password tried on 30 accounts, a bcrypt each, stops after the fifth, whatever the account.
    let editor = staff(Role::Editor).await?;
    for attempt in 0..30 {
        let response = app
            .post("/admin/login")
            .json(json!({ "email": format!("staff{attempt}@theforge.example"), "password": "password" }))
            .await;
        match attempt {
            0..5 => response.assert_unprocessable(),
            _ => response.assert_status(429),
        };
    }
    app.post("/admin/login")
        .json(json!({ "email": editor.email, "password": "password" }))
        .await
        .assert_status(429);
    Ok(())
}

#[laravel::test]
async fn a_spray_sent_at_once_checks_no_password_past_the_fifth(app: Application) -> laravel::Result<()> {
    let events = event::fake();
    // Twelve accounts tried at once from one address: each attempt passes the address's bucket only
    // once the failures before it count.
    let attempts = (0..12).map(|attempt| {
        app.post("/admin/login")
            .json(json!({ "email": format!("staff{attempt}@theforge.example"), "password": "password" }))
            .with_ip([10, 0, 4, 1])
            .into_future()
    });
    let responses = task::map(attempts, 12, async |attempt| Ok::<_, laravel::Error>(attempt.await)).await?;
    let checked = responses.iter().filter(|response| response.status() == 422).count();
    let refused = responses.iter().filter(|response| response.status() == 429).count();
    assert_eq!((checked, refused), (5, 7));
    events.assert_dispatched_times::<LoginFailed>(5);
    Ok(())
}

#[laravel::test]
async fn make_halogen_user_creates_a_staff_member_who_logs_in(app: Application) -> laravel::Result<()> {
    app.command_args([
        "make:halogen-user",
        "--name=Linh Tran",
        "--email=linh@theforge.example",
        "--password=a long secret",
        "--role=editor",
        "--verified",
    ])
    .await
    .assert_successful()
    .assert_error_output_contains("Created linh@theforge.example.");
    let login = app
        .post("/admin/login")
        .json(json!({ "email": "linh@theforge.example", "password": "a long secret" }))
        .await;
    login.assert_redirect_to("/admin");
    app.get("/admin").with_cookies_from(&login).await.assert_ok();

    // It asks for what it isn't given, the password without showing it, and refuses a taken address.
    app.command("make:halogen-user --verified")
        .expects_question("Name", "Minh Pham")
        .expects_question("Email address", "minh@theforge.example")
        .expects_password("Password", "another secret")
        .expects_choice("Role", Role::Moderator)
        .await
        .assert_successful();
    let minh = User::query()
        .filter(User::email.eq("minh@theforge.example"))
        .first_or_fail()
        .await?;
    assert_eq!((minh.name.as_str(), minh.role), ("Minh Pham", Role::Moderator));
    assert!(minh.email_verified_at.is_some());
    // The panel's email rule and the application's password rule, which the panel's own forms enforce.
    app.command("make:halogen-user --name=Linh --email=linh@theforge.example --password=a-long-secret --role=viewer")
        .await
        .assert_failed()
        .assert_error_output_contains("The email has already been taken.");
    app.command("make:halogen-user --name=Linh --email=linh.theforge.example --password=x --role=viewer")
        .await
        .assert_failed()
        .assert_error_output_contains("The email field must be a valid email address.")
        .assert_error_output_contains("at least 8 characters");
    Ok(())
}
