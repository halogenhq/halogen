use std::marker::PhantomData;

use halogen::form::TextInput;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Notification};
use laravel::auth::Access;
use laravel::lang;
use laravel::mail;
use laravel::rate_limit::Limit;
use serde::{Deserialize, Serialize};

use crate::settings::settings;
use crate::state::State;
use crate::text::within;
use crate::texts::LanguageText;
use crate::{EmailText, EmailTextsPolicy, EmailTextsUser, Text, stored};

/// Where a test goes.
#[derive(halogen::Input, Serialize, Deserialize)]
pub struct TestInput {
    pub address: String,
}

/// Sends what goes out in a language, over the sample's values and with a mark before its subject.
#[derive(Action)]
pub struct SendTest<U, E>(PhantomData<fn() -> (U, E)>);

impl<U: EmailTextsUser, E: EmailText> Action for SendTest<U, E> {
    type Model = LanguageText;
    type User = U;
    type Input = TestInput;

    fn definition(definition: ActionDefinition<LanguageText, TestInput>) -> ActionDefinition<LanguageText, TestInput> {
        definition
            .label("Send a test")
            .past_label("Sent a test")
            .icon(Icon::Send)
            .schema((TextInput::new(TestInput::address)
                .label("Send to")
                .helper_text("It sends the text that goes out, with made-up values. Unsaved changes aren't in it.")
                .email()
                .required(),))
            .fill_with(|_, user: &U| TestInput {
                address: user.test_email_address().unwrap_or_default(),
            })
            .rate_limit(Limit::per_minute(10))
            .without_database_transactions()
    }

    async fn authorize(user: &U, text: &LanguageText) -> laravel::Result<Access> {
        Ok(EmailTextsPolicy::send_test(user, text))
    }

    async fn handle(text: &mut LanguageText, _user: &U, input: TestInput) -> laravel::Result<ActionResult> {
        let words = Text::<E>::of(&settings::<U>().await?.scopes()?).await?.for_test();
        let sent = match within(&text.locale, E::sample(words)).await {
            Ok(sample) => {
                mail::to(input.address.as_str())
                    .locale(text.locale.as_str())
                    .send(sample)
                    .await
            }
            Err(error) => Err(error),
        };
        Ok(match sent {
            Ok(_) => ActionResult::success(lang::get!(
                "The test is on its way to :address.",
                address = input.address
            )),
            Err(error) => {
                laravel::report(error);
                ActionResult::danger(
                    Notification::new("The test can't be sent.").body("The application's log says why."),
                )
            }
        })
    }
}

/// Takes the team's text of a language away, so that the default goes out.
#[derive(Action)]
pub struct ResetText<U, E>(PhantomData<fn() -> (U, E)>);

impl<U: EmailTextsUser, E: EmailText> Action for ResetText<U, E> {
    type Model = LanguageText;
    type User = U;
    type Input = ();

    fn definition(definition: ActionDefinition<LanguageText, ()>) -> ActionDefinition<LanguageText, ()> {
        definition
            .label("Reset to default")
            .past_label("Reset to default")
            .icon(Icon::RotateCcw)
            .requires_confirmation()
            .modal_description("The default text goes out from the next email, and this one is gone.")
            .visible_with(|text: &LanguageText| text.state != State::Default)
    }

    async fn authorize(user: &U, text: &LanguageText) -> laravel::Result<Access> {
        Ok(EmailTextsPolicy::update(user, text))
    }

    async fn handle(text: &mut LanguageText, _user: &U, _input: ()) -> laravel::Result<ActionResult> {
        if let Some(own) = &text.details.own {
            stored::reset(&settings::<U>().await?.scope()?, own).await?;
        }
        Ok(ActionResult::success("The default text goes out again."))
    }
}
