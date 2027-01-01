use halogen::i18n::Label;
use halogen::rich_content::MergeTagValue;
use halogen_email_texts::{DefaultText, EmailText, Text, button};
use laravel::lang;
use laravel::mail::{self, Mailable, Message};
use serde::{Deserialize, Serialize};

use crate::http::handlers::subscriptions;
use crate::models::{Publication, Subscriber};

/// What the text of the confirmation email fills in for each reader.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, halogen::HasLabel, halogen::HasOptions)]
#[serde(rename_all = "snake_case")]
pub enum ConfirmationTag {
    #[label("First name")]
    FirstName,
    #[label("Publication")]
    Publication,
    #[label("Confirm button")]
    ConfirmButton,
}

/// The email with the link that confirms a pending reader's address, in the words that the audience team gives it for
/// each title.
pub struct ConfirmSubscription {
    first_name: String,
    publication: String,
    link: String,
    text: Text<Self>,
}

impl EmailText for ConfirmSubscription {
    type Tag = ConfirmationTag;

    const NAME: &'static str = "confirm-subscription";
    const REQUIRED_TAGS: &'static [ConfirmationTag] = &[ConfirmationTag::ConfirmButton];
    const HTML_TAGS: &'static [ConfirmationTag] = &[ConfirmationTag::ConfirmButton];

    fn label() -> Label {
        "Confirmation email".into()
    }

    fn description() -> Option<Label> {
        Some("It asks a reader to confirm their address".into())
    }

    fn default_text() -> DefaultText {
        DefaultText::new(
            lang::get!("Confirm your subscription to {{ publication }}"),
            lang::get!(
                "<p>Hi {{ first_name }},</p><p>Please confirm that you want the newsletter of {{ publication }} at \
                 this address.</p><p>{{ confirm_button }}</p><p>If you didn't sign up for it, ignore this email and \
                 you won't get the newsletter.</p>"
            ),
        )
    }

    fn value(&self, tag: ConfirmationTag) -> laravel::Result<MergeTagValue> {
        match tag {
            ConfirmationTag::FirstName => Ok(self.first_name.as_str().into()),
            ConfirmationTag::Publication => Ok(self.publication.as_str().into()),
            ConfirmationTag::ConfirmButton => button(&lang::get!("Confirm my address"), &self.link),
        }
    }

    async fn sample(text: Text<Self>) -> laravel::Result<Self> {
        let publication = Publication::find_or_fail(halogen::tenancy::key::<Publication>()?).await?;
        Ok(Self {
            first_name: "Mai".to_owned(),
            publication: publication.name,
            link: "https://theforge.example/subscriptions/confirm".to_owned(),
            text,
        })
    }
}

impl Mailable for ConfirmSubscription {
    fn build(&self) -> laravel::Result<Message> {
        self.text.message(self)
    }
}

/// Mails each of `readers`, of one title's newsletter, the link that confirms their address, in their language.
pub async fn ask_to_confirm(publication_id: i64, readers: &[Subscriber]) -> laravel::Result<()> {
    let publication = Publication::find_or_fail(publication_id).await?;
    let text = Text::load_tenant(publication.id).await?;
    for reader in readers {
        let email = ConfirmSubscription {
            first_name: reader.first_name.clone(),
            publication: publication.name.clone(),
            link: laravel::url::signed_route(subscriptions::confirm, reader.id)?,
            text: text.clone(),
        };
        mail::to(&reader.email).locale(&reader.locale).queue(email).await?;
    }
    Ok(())
}
