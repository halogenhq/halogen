//! The test samples of docs/rust/users-and-access/email-change.md.

mod test_both_links {
    //#region users-and-access/email-change/4
    use app::admin::pages::{Profile, ProfilePage};
    use app::models::User;
    use halogen::events::EmailChanged;
    use halogen::testing::assert_security_event;
    use halogen::testing::prelude::*;
    use laravel::testing::prelude::*;
    use laravel::{event, mail};

    #[laravel::test]
    async fn a_new_address_waits_for_its_link(app: Application) -> laravel::Result<()> {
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
        assert_ne!(
            User::find_or_fail(olivia.id).await?.email,
            "olivia@shop.test"
        );

        let link = mail.email_change_verification_url("olivia@shop.test");
        app.get(link.as_str())
            .acting_as(&olivia)
            .await
            .assert_redirect_to("/admin");
        assert_eq!(
            User::find_or_fail(olivia.id).await?.email,
            "olivia@shop.test"
        );
        assert_security_event::<EmailChanged>(&events, |event| {
            event.actor == json!(olivia.id)
        });
        Ok(())
    }
    //#endregion users-and-access/email-change/4
}
