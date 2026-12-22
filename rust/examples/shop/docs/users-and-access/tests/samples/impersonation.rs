//! The test samples of docs/users/impersonation.md.

mod test_restoration_denied_targets {
    use users_and_access::impersonation::enable_action_feature::{TeamResource, panel};

    //#region users-and-access/impersonation/4
    use app::models::User;
    use halogen::action::ImpersonateAction;
    use halogen::events::{ImpersonationStarted, ImpersonationStopped};
    use halogen::testing::assert_security_event;
    use halogen::testing::prelude::*;
    use laravel::event;
    use laravel::testing::prelude::*;

    fn with_team() -> Application {
        app::testing::create_with(panel())
    }

    #[laravel::test(app = with_team)]
    async fn an_admin_returns_from_a_colleagues_account(
        app: Application,
    ) -> laravel::Result<()> {
        let events = event::fake();
        let (olivia, sam) = (
            User::factory().create().await?,
            User::factory().staff().create().await?,
        );

        let run = app
            .halogen()
            .call_action::<TeamResource, ImpersonateAction>(sam.id, ())
            .acting_as(&olivia)
            .header("x-inertia", "true")
            .await;
        let started = app.get(run.impersonation_url()).acting_as(&olivia).await;
        started.assert_impersonated_by(&olivia);
        assert_security_event::<ImpersonationStarted>(&events, |event| {
            event.actor == json!(olivia.id) && event.impersonated == json!(sam.id)
        });

        app.delete("/admin/impersonation")
            .with_cookies_from(&started)
            .await
            .assert_redirect_to("/admin")
            .assert_not_impersonating();
        assert_security_event::<ImpersonationStopped>(&events, |event| {
            event.actor == json!(olivia.id) && event.impersonated == json!(sam.id)
        });
        Ok(())
    }
    //#endregion users-and-access/impersonation/4
}

mod tell_impersonation_from_login {
    //#region users-and-access/impersonation/last-login
    use halogen::events::ACTOR;
    use laravel::auth::events::LoggedIn;
    use laravel::event::{Event, listener};
    use laravel::prelude::*;
    use laravel::time::Timestamp;

    use crate::models::User;

    /// Keeps when each user last logged in, which nobody who acts as them changes.
    #[listener]
    pub async fn keep_last_login(event: Event<LoggedIn<User>>) -> laravel::Result<()> {
        if laravel::context::get_hidden::<i64>(ACTOR).is_some() {
            return Ok(());
        }
        let key = format!("last-login:{}", event.user.id);
        laravel::cache::put(&key, Timestamp::now(), 365.days()).await
    }
    //#endregion users-and-access/impersonation/last-login

    use halogen::action::ImpersonateAction;
    use halogen::testing::prelude::*;
    use laravel::cache;
    use laravel::testing::prelude::*;
    use users_and_access::impersonation::enable_action_feature::{TeamResource, panel};

    // Laravel discovers the listeners of `app` alone, and this one lives in the test crate.
    fn with_team() -> Application {
        app::testing::configure(app::configure_with(panel()))
            .with_events(|events, _| {
                events.discover(env!("CARGO_CRATE_NAME"));
            })
            .create()
    }

    #[laravel::test(app = with_team)]
    async fn an_impersonation_is_no_login_of_either_user(
        app: Application,
    ) -> laravel::Result<()> {
        let (olivia, sam) = (
            User::factory().create().await?,
            User::factory().staff().create().await?,
        );
        let run = app
            .halogen()
            .call_action::<TeamResource, ImpersonateAction>(sam.id, ())
            .acting_as(&olivia)
            .header("x-inertia", "true")
            .await;
        let started = app.get(run.impersonation_url()).acting_as(&olivia).await;
        started.assert_impersonated_by(&olivia);
        app.delete("/admin/impersonation")
            .with_cookies_from(&started)
            .await
            .assert_not_impersonating();
        for user in [&olivia, &sam] {
            assert!(!cache::has(&format!("last-login:{}", user.id)).await?);
        }

        app.post("/admin/login")
            .json(json!({ "email": sam.email, "password": "password" }))
            .await
            .assert_redirect_to("/admin");
        assert!(cache::has(&format!("last-login:{}", sam.id)).await?);
        Ok(())
    }
}
