use std::marker::PhantomData;

use halogen::action::{self, ActionName, BulkAction, BulkCollectionAction, InputField, Skip};
use halogen::events::ActionChange;
use halogen::form::{SearchResults, Select, TextInput};
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;
use laravel::http::Download;
use laravel::lang;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::document::{Document, DocumentDefinition, Made, define, file_name, make};
use crate::kept::{keep_by, remake_by, send};
use crate::merge::merge;
use crate::{KeptDocument, PDF};

// What a request makes before a browser or a proxy gives up on it.
const LARGEST_SELECTION: usize = 50;

/// An action's name, its prefix and the document's ID, which a `const` writes without an allocation.
struct Name {
    bytes: [u8; Self::LENGTH],
    length: usize,
}

impl Name {
    const LENGTH: usize = 64;

    const fn new(prefix: &str, id: &str) -> Self {
        assert!(!id.is_empty(), "a document's ID isn't empty");
        assert!(
            prefix.len() + id.len() <= Self::LENGTH,
            "a document's ID has at most 48 characters"
        );
        let mut bytes = [0; Self::LENGTH];
        let mut length = 0;
        while length < prefix.len() {
            bytes[length] = prefix.as_bytes()[length];
            length += 1;
        }
        while length < prefix.len() + id.len() {
            bytes[length] = id.as_bytes()[length - prefix.len()];
            length += 1;
        }
        Self { bytes, length }
    }

    // The name's words with a capital first, `OpenInvoice`, since an ability's owner is an identifier.
    const fn upper_camel(&self) -> Self {
        let mut bytes = [0; Self::LENGTH];
        let (mut at, mut length, mut starts) = (0, 0, true);
        while at < self.length {
            let byte = self.bytes[at];
            if byte == b'-' {
                starts = true;
            } else {
                bytes[length] = if starts { byte.to_ascii_uppercase() } else { byte };
                length += 1;
                starts = false;
            }
            at += 1;
        }
        Self { bytes, length }
    }

    const fn text(&self) -> &str {
        match str::from_utf8(self.bytes.split_at(self.length).0) {
            Ok(text) => text,
            Err(_) => panic!("a document's ID is text"),
        }
    }
}

/// Names the actions of a document, each by a type of its own.
macro_rules! action {
    ($(#[$doc:meta])* $action:ident, $prefix:literal) => {
        $(#[$doc])*
        pub struct $action<D>(PhantomData<fn() -> D>);

        impl<D: Document> $action<D> {
            const NAMED: &'static Name = &Name::new($prefix, D::ID);
            const OWNED: &'static Name = &Self::NAMED.upper_camel();
        }

        impl<D: Document> ActionName for $action<D> {
            const NAME: &'static str = Self::NAMED.text();
            // Apart for each document, since an ability is checked by its name.
            const OWNER: &'static str = Self::OWNED.text();
        }
    };
}

action! {
    /// Opens a record's document over the page, `open-invoice`: the kept file, which the first opening makes, or else one
    /// made from the record as it is.
    OpenDocument, "open-"
}

action! {
    /// Opens the documents of a selection in one file, `open-selected-invoice`, which takes the records in the order
    /// of the list.
    OpenDocuments, "open-selected-"
}

action! {
    /// Emails a record's document, `email-invoice`, to the address that its dialog opens with or another.
    EmailDocument, "email-"
}

action! {
    /// Emails the documents of a selection, `email-selected-invoice`, each to its own record's address. A record
    /// without one is skipped.
    EmailDocuments, "email-selected-"
}

action! {
    /// Makes another version of a record's kept document, `remake-invoice`, and leaves the older ones on the Documents
    /// page.
    RemakeDocument, "remake-"
}

/// Which of a record's documents the user chose.
#[derive(halogen::Input, Serialize, Deserialize, Clone, Debug, Default)]
pub struct KeyInput {
    /// One of the document's [`keys_with`](DocumentDefinition::keys_with), or "" for a document without them.
    #[serde(default)]
    pub key: String,
}

/// What the dialog of [`EmailDocument`] asks.
#[derive(halogen::Input, Serialize, Deserialize, Clone, Debug, Default)]
pub struct EmailInput {
    /// As [`KeyInput::key`].
    #[serde(default)]
    pub key: String,
    /// The address that the document goes to.
    pub to: String,
}

impl<D: Document> Action for OpenDocument<D> {
    type Model = D::Model;
    type User = D::User;
    type Input = KeyInput;

    fn definition(definition: ActionDefinition<D::Model, KeyInput>) -> ActionDefinition<D::Model, KeyInput> {
        let document = define::<D>();
        let definition = definition
            .label(document.label.clone())
            .icon(document.icon)
            .openable()
            .without_database_transactions();
        match key_field::<D, _>(&document, KeyInput::key) {
            Some(key) => definition.schema((key,)),
            None => definition,
        }
    }

    async fn authorize(user: &D::User, record: &D::Model) -> laravel::Result<Access> {
        D::authorize(user, record).await
    }

    async fn handle(record: &mut D::Model, user: &D::User, input: KeyInput) -> laravel::Result<ActionResult> {
        let made_by = halogen::user_name(user).await?;
        Ok(answer(
            file::<D>(&define::<D>(), record, &input.key, Some(made_by)).await,
        ))
    }
}

impl<D: Document> BulkCollectionAction for OpenDocuments<D> {
    type Model = D::Model;
    type User = D::User;
    type Input = KeyInput;

    fn definition(definition: ActionDefinition<D::Model, KeyInput>) -> ActionDefinition<D::Model, KeyInput> {
        let document = define::<D>();
        let definition = definition
            .label(document.plural_label.clone().unwrap_or_else(|| document.label.clone()))
            .icon(document.icon)
            .openable()
            .without_database_transactions()
            .deselect_records_after_completion();
        let definition = match key_field::<D, _>(&document, KeyInput::key) {
            Some(key) => definition.schema((key,)),
            None => definition,
        };
        if document.is_queued {
            definition.queued()
        } else {
            definition
        }
    }

    async fn authorize(user: &D::User, record: &D::Model) -> laravel::Result<Access> {
        D::authorize(user, record).await
    }

    async fn handle(records: &mut [D::Model], user: &D::User, input: &KeyInput) -> laravel::Result<ActionResult> {
        let document = define::<D>();
        if !document.is_queued && records.len() > LARGEST_SELECTION {
            return Ok(ActionResult::danger(lang::get!(
                "Select at most :count records at once.",
                count = LARGEST_SELECTION
            )));
        }
        let made_by = halogen::user_name(user).await?;
        Ok(answer(together::<D>(&document, records, &input.key, &made_by).await))
    }
}

impl<D: Document> Action for EmailDocument<D> {
    type Model = D::Model;
    type User = D::User;
    type Input = EmailInput;

    fn definition(definition: ActionDefinition<D::Model, EmailInput>) -> ActionDefinition<D::Model, EmailInput> {
        let document = emailed::<D>();
        let definition = definition
            .label(document.email_label.clone())
            .icon(Icon::Mail)
            .without_database_transactions();
        let definition = match key_field::<D, _>(&document, EmailInput::key) {
            Some(key) => definition.schema((key,)),
            None => definition,
        };
        let (keys, recipient) = (document.keys, document.recipient);
        definition
            .schema((TextInput::new(EmailInput::to)
                .label("Email address")
                .email()
                .required()
                .max_length(255),))
            .fill_with(move |record: &D::Model, _user: &D::User| EmailInput {
                key: keys.as_ref().and_then(|(_, keys)| first(keys())).unwrap_or_default(),
                to: recipient
                    .as_ref()
                    .and_then(|recipient| recipient(record))
                    .unwrap_or_default(),
            })
    }

    async fn authorize(user: &D::User, record: &D::Model) -> laravel::Result<Access> {
        D::authorize_changes(user, record).await
    }

    async fn handle(record: &mut D::Model, user: &D::User, input: EmailInput) -> laravel::Result<ActionResult> {
        let sent_by = halogen::user_name(user).await?;
        Ok(
            match email::<D>(&define::<D>(), record, &input.key, &input.to, sent_by).await {
                Ok(()) => on_its_way(&input.to)?,
                Err(error) => not_sent(error),
            },
        )
    }
}

impl<D: Document> BulkAction for EmailDocuments<D> {
    type Model = D::Model;
    type User = D::User;
    type Input = KeyInput;

    fn definition(definition: ActionDefinition<D::Model, KeyInput>) -> ActionDefinition<D::Model, KeyInput> {
        let document = emailed::<D>();
        assert!(
            document.recipient.is_some(),
            "the document `{}` is emailed to a selection, and has no `recipient_with`",
            D::ID
        );
        let definition = definition
            .label(document.email_label.clone())
            .icon(Icon::Mail)
            .requires_confirmation()
            .modal_description("Each one goes to the address of its own record.")
            .without_database_transactions()
            .deselect_records_after_completion();
        let definition = match key_field::<D, _>(&document, KeyInput::key) {
            Some(key) => definition.schema((key,)),
            None => definition,
        };
        if document.is_queued {
            definition.queued()
        } else {
            definition
        }
    }

    async fn authorize(user: &D::User, record: &D::Model) -> laravel::Result<Access> {
        D::authorize_changes(user, record).await
    }

    async fn handle(record: &mut D::Model, user: &D::User, input: &KeyInput) -> laravel::Result<()> {
        let document = define::<D>();
        let recipient = document.recipient.as_ref().and_then(|recipient| recipient(record));
        let Some(recipient) = recipient.filter(|recipient| !recipient.trim().is_empty()) else {
            return Err(Skip(lang::get!("no email address")).into());
        };
        let sent_by = halogen::user_name(user).await?;
        email::<D>(&document, record, &input.key, &recipient, sent_by).await?;
        log(&recipient)
    }
}

impl<D: Document> Action for RemakeDocument<D> {
    type Model = D::Model;
    type User = D::User;
    type Input = KeyInput;

    fn definition(definition: ActionDefinition<D::Model, KeyInput>) -> ActionDefinition<D::Model, KeyInput> {
        let document = define::<D>();
        assert!(
            document.is_kept,
            "the document `{}` keeps no file, and each opening makes it again: call `kept`, or leave `RemakeDocument` out",
            D::ID
        );
        let definition = definition
            .label(document.remake_label.clone())
            .icon(Icon::RefreshCw)
            .requires_confirmation()
            .modal_description("It is made from the record as it is, and opens from then on. The older file stays.")
            .without_database_transactions();
        match key_field::<D, _>(&document, KeyInput::key) {
            Some(key) => definition.schema((key,)),
            None => definition,
        }
    }

    async fn authorize(user: &D::User, record: &D::Model) -> laravel::Result<Access> {
        D::authorize_changes(user, record).await
    }

    async fn handle(record: &mut D::Model, user: &D::User, input: KeyInput) -> laravel::Result<ActionResult> {
        let made_by = halogen::user_name(user).await?;
        Ok(
            match remake_by::<D>(&define::<D>(), record, &input.key, Some(made_by)).await {
                Ok(_) => ActionResult::success(lang::get!("The document is made again.")),
                Err(error) => not_made(error),
            },
        )
    }
}

// The definition of a document that an action emails.
fn emailed<D: Document>() -> DocumentDefinition<D::Model> {
    let document = define::<D>();
    assert!(
        document.mail.is_some(),
        "the document `{}` is emailed, and has no `mail_with`",
        D::ID
    );
    document
}

// The choice among the document's keys, which are read as the modal opens, since the months of a statement pass while
// the application runs.
fn key_field<D: Document, I: 'static>(
    document: &DocumentDefinition<D::Model>,
    field: InputField<I, String>,
) -> Option<Select<I, String, SearchResults>> {
    let (label, keys) = document.keys.clone()?;
    let (default, found) = (keys.clone(), keys.clone());
    Some(
        Select::new(field)
            .label(label)
            .required()
            .default_with(move |_user: &D::User| {
                let key = first(default()).unwrap_or_default();
                async move { Ok(key) }
            })
            .search_results_with(move |search: String| {
                let (search, keys) = (search.to_lowercase(), found());
                async move {
                    let found = keys
                        .into_iter()
                        .filter(move |(_, name)| name.to_lowercase().contains(&search))
                        .take(50);
                    Ok(found.collect::<Vec<_>>())
                }
            })
            .option_label_with(move |key: String| {
                let named = keys().into_iter().find(|(one, _)| *one == key);
                async move { Ok(named.map(|(_, name)| name)) }
            }),
    )
}

fn first(keys: Vec<(String, String)>) -> Option<String> {
    keys.into_iter().next().map(|(key, _)| key)
}

/// The document's file: the kept one, or one made now.
async fn file<D: Document>(
    document: &DocumentDefinition<D::Model>,
    record: &D::Model,
    key: &str,
    made_by: Option<String>,
) -> laravel::Result<Made> {
    if !document.is_kept {
        return make::<D>(document, record, key).await;
    }
    let kept = keep_by::<D>(document, record, key, made_by).await?;
    Ok(Made {
        bytes: kept.contents().await?,
        name: kept.name,
    })
}

// One after another, since a browser prints each with its own memory.
async fn together<D: Document>(
    document: &DocumentDefinition<D::Model>,
    records: &[D::Model],
    key: &str,
    made_by: &str,
) -> laravel::Result<Made> {
    let mut files = Vec::with_capacity(records.len());
    for record in records {
        let made = file::<D>(document, record, key, Some(made_by.to_owned())).await?;
        if records.len() == 1 {
            return Ok(made);
        }
        files.push(made.bytes);
    }
    let label = document.plural_label.as_ref().unwrap_or(&document.label).text();
    let bytes = tokio::task::spawn_blocking(move || merge(&files)).await??;
    Ok(Made {
        name: file_name(&label),
        bytes,
    })
}

async fn email<D: Document>(
    document: &DocumentDefinition<D::Model>,
    record: &D::Model,
    key: &str,
    recipient: &str,
    sent_by: String,
) -> laravel::Result<()> {
    let kept = keep_by::<D>(document, record, key, Some(sent_by.clone())).await?;
    send::<D>(document, record, &kept, recipient, Some(sent_by)).await
}

/// Answers with the kept file itself.
pub(crate) async fn open(kept: KeptDocument) -> ActionResult {
    answer(kept.contents().await.map(|bytes| Made { name: kept.name, bytes }))
}

// A browser that can't print is the operator's to mend, and the user's page stays as it is.
fn answer(made: laravel::Result<Made>) -> ActionResult {
    match made {
        Ok(made) => ActionResult::download(Download::new(made.name, made.bytes).content_type(PDF)),
        Err(error) => not_made(error),
    }
}

fn not_made(error: laravel::Error) -> ActionResult {
    laravel::report(error);
    ActionResult::danger(lang::get!(
        "The document couldn't be opened. Try again, or tell an administrator."
    ))
}

pub(crate) fn on_its_way(recipient: &str) -> laravel::Result<ActionResult> {
    log(recipient)?;
    Ok(ActionResult::success(lang::get!("The email is on its way.")))
}

// The activity log says to whom the email went.
fn log(recipient: &str) -> laravel::Result<()> {
    action::changed(ActionChange::new("recipient", "Email address", Value::Null, recipient))
}

pub(crate) fn not_sent(error: laravel::Error) -> ActionResult {
    laravel::report(error);
    ActionResult::danger(lang::get!(
        "The email couldn't be sent. Try again, or tell an administrator."
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_action_s_name_joins_its_prefix_and_the_document() {
        const NAMED: &Name = &Name::new("open-selected-", "fee-statement");
        assert_eq!(NAMED.text(), "open-selected-fee-statement");
        assert_eq!(NAMED.upper_camel().text(), "OpenSelectedFeeStatement");
    }
}
