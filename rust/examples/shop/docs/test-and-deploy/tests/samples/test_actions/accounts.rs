//! Samples for docs/testing/actions-and-accounts.md.

mod pass_multi_factor_challenge {
    //#region test-and-deploy/test-actions/accounts-1
    use app::admin::resources::OrderResource;
    use app::models::User;
    use halogen::auth::HasEmailAuthentication;
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn staff_with_a_second_factor_reach_the_orders(
        app: Application,
    ) -> laravel::Result<()> {
        let mut staff = User::factory().staff().create().await?;
        staff.save_email_authentication(true).await?;

        app.halogen()
            .index::<OrderResource>()
            .acting_as_past_challenge(&staff)
            .await
            .assert_halogen()
            .component("Halogen/Resources/Index");
        Ok(())
    }
    //#endregion test-and-deploy/test-actions/accounts-1
}

mod test_guest_reaches {
    //#region test-and-deploy/test-actions/accounts-2
    use app::admin::resources::OrderResource;
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    #[laravel::test]
    async fn a_guest_is_sent_to_the_login(app: Application) -> laravel::Result<()> {
        app.halogen()
            .index::<OrderResource>()
            .await
            .assert_redirect_to("/admin/login");
        Ok(())
    }
    //#endregion test-and-deploy/test-actions/accounts-2
}

mod take_back_an_email_change {
    //#region testing/actions-and-accounts/email-change
    use app::admin::pages::{Profile, ProfilePage};
    use app::models::User;
    use halogen::events::EmailChangeReverted;
    use halogen::testing::assert_security_event;
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;
    use laravel::{event, mail};

    #[laravel::test]
    async fn the_old_address_takes_the_change_back(
        app: Application,
    ) -> laravel::Result<()> {
        let (mail, events) = (mail::fake(), event::fake());
        let olivia = User::factory().create().await?;

        let input = FormData::new()
            .set(Profile::name, olivia.name.clone())
            .set(Profile::email, "olivia@shop.test")
            .set(Profile::current_password, Some("password".to_owned()));
        app.halogen()
            .submit::<ProfilePage>(input)
            .acting_as(&olivia)
            .await
            .assert_redirect();
        let waiting = User::find_or_fail(olivia.id).await?;
        assert_eq!(waiting.email, olivia.email);

        let verify = mail.email_change_verification_url("olivia@shop.test");
        app.get(verify.as_str())
            .acting_as(&olivia)
            .await
            .assert_redirect_to("/admin");
        let changed = User::find_or_fail(olivia.id).await?;
        assert_eq!(changed.email, "olivia@shop.test");

        let revert = mail.email_change_revert_url(&olivia);
        app.get(revert.as_str())
            .await
            .assert_redirect_to("/admin/login");
        let restored = User::find_or_fail(olivia.id).await?;
        assert_eq!(restored.email, olivia.email);
        assert_security_event::<EmailChangeReverted>(&events, |event| {
            event.actor == json!(olivia.id)
        });
        Ok(())
    }
    //#endregion testing/actions-and-accounts/email-change
}

mod answer_with_passkey {
    //#region testing/actions-and-accounts/passkey
    use app::models::User;
    use halogen::testing::FakeAuthenticator;
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;

    const FACTORS: &str = "/admin/multi-factor-authentication";

    #[laravel::test]
    async fn a_passkey_answers_the_next_login(app: Application) -> laravel::Result<()> {
        let staff = User::factory().staff().create().await?;
        let laptop = FakeAuthenticator::new();

        let options = app
            .get(&format!("{FACTORS}/passkeys/create"))
            .acting_as_past_challenge(&staff)
            .with_password_confirmed(&staff)
            .header("accept", "application/json")
            .await;
        app.post(&format!("{FACTORS}/passkeys"))
            .with_cookies_from(&options)
            .acting_as_past_challenge(&staff)
            .with_password_confirmed(&staff)
            .json(json!({
                "name": "Work laptop",
                "credential": laptop.create(&options.json()),
            }))
            .from("/admin/profile")
            .await
            .assert_redirect_to("/admin/profile");

        let login = app
            .post("/admin/login")
            .json(json!({ "email": staff.email, "password": "password" }))
            .await;
        login.assert_redirect_to(&format!("{FACTORS}/challenge"));
        let asked = app
            .get(&format!("{FACTORS}/challenge?provider=passkey"))
            .with_cookies_from(&login)
            .await
            .assert_halogen()
            .prop("passkeyOptions")
            .cloned()
            .expect("the passkey's options");
        app.post(&format!("{FACTORS}/challenge"))
            .with_cookies_from(&login)
            .json(json!({ "provider": "passkey", "code": laptop.get(&asked, 1) }))
            .await
            .assert_redirect_to("/admin");
        Ok(())
    }
    //#endregion testing/actions-and-accounts/passkey
}
