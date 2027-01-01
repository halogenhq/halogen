use std::marker::PhantomData;

use halogen::custom::BoxFuture;
use halogen::form::TextInput;
use halogen::{Action, ActionDefinition, ActionResult, Icon, Notification};
use laravel::auth::Access;
use laravel::lang;
use laravel::mail;
use laravel::rate_limit::Limit;
use serde::{Deserialize, Serialize};

use crate::settings::settings;
use crate::state::State;
use crate::stored::Scope;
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
pub struct SendTest<U>(PhantomData<fn() -> U>);

impl<U: EmailTextsUser> Action for SendTest<U> {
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
        let scopes = settings::<U>().await?.scopes()?;
        let sent = (text.details.send_test)(scopes, text.locale.clone(), input.address.clone()).await;
        Ok(match sent {
            Ok(()) => ActionResult::success(lang::get!(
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

/// Sends the sample of `E` in a language to an address. The record holds it, since an action of a type for each email
/// would give its one ability as many checks.
pub(crate) fn send_test<E: EmailText>(scopes: Vec<Scope>, locale: String, address: String) -> BoxFuture<'static, ()> {
    Box::pin(async move {
        let words = Text::<E>::of(&scopes).await?.for_test();
        let sample = within(&locale, E::sample(words)).await?;
        mail::to(address.as_str()).locale(locale.as_str()).send(sample).await?;
        Ok(())
    })
}

/// Takes the team's text of a language away, so that the default goes out.
#[derive(Action)]
pub struct ResetText<U>(PhantomData<fn() -> U>);

impl<U: EmailTextsUser> Action for ResetText<U> {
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
