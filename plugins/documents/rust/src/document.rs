use std::sync::Arc;

use halogen::i18n::Label;
use halogen::{Icon, PanelUser};
use laravel::auth::Access;
use laravel::lang;
use laravel::mail::{Attachment, Message};
use laravel::model::Model;
use laravel::str::Str;
use laravel::time::ExactDuration;
use serde::Serialize;
use serde_json::Value;
use spatie_pdf::{PdfBuilder, PdfFactory};

use crate::kept::key_of;

// What a file name's column holds, with room for the extension.
const NAME_LENGTH: usize = 180;

/// A document that a record prints as, such as an order's invoice: a view of the application's, the data that it shows,
/// and who may open it.
///
/// ```ignore
/// pub struct Invoice;
///
/// impl Document for Invoice {
///     const ID: &'static str = "invoice";
///     type Model = Order;
///     type User = User;
///
///     fn definition(document: DocumentDefinition<Order>) -> DocumentDefinition<Order> {
///         document
///             .label("Invoice")
///             .view("documents.invoice")
///             .file_name_with(|order, _key| format!("Invoice {}", order.number))
///             .kept()
///     }
///
///     async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
///         Ok(OrderPolicy::view(user, order))
///     }
///
///     async fn data(order: &Order, _key: &str) -> laravel::Result<Value> {
///         Ok(json!({ "number": order.number, "total": order.total }))
///     }
/// }
/// ```
pub trait Document: Send + Sync + 'static {
    /// Names the document in the plugin's table and in its actions, `open-invoice`, `email-invoice` and
    /// `remake-invoice`, in kebab case and at most 48 characters long. The kept copies carry it, so it stays as it is.
    const ID: &'static str;

    /// The model whose records print as the document.
    type Model: Model + Serialize;

    /// The panel's user.
    type User: PanelUser;

    /// How the document shows and what the plugin does with its files, built on `document`.
    fn definition(document: DocumentDefinition<Self::Model>) -> DocumentDefinition<Self::Model>;

    /// Whether `user` may open the document of `record`.
    fn authorize(user: &Self::User, record: &Self::Model) -> impl Future<Output = laravel::Result<Access>> + Send;

    /// Whether `user` may email the document of `record` and make it again. Whoever may open it, by default.
    fn authorize_changes(
        user: &Self::User,
        record: &Self::Model,
    ) -> impl Future<Output = laravel::Result<Access>> + Send {
        Self::authorize(user, record)
    }

    /// The data of the view, for one record. `key` is the one of [`keys_with`](DocumentDefinition::keys_with) that the
    /// user chose, or "". The view escapes what it shows, unless it marks it `safe`.
    fn data(record: &Self::Model, key: &str) -> impl Future<Output = laravel::Result<Value>> + Send;
}

type Keys = Arc<dyn Fn() -> Vec<(String, String)> + Send + Sync>;
type FileName<M> = Box<dyn Fn(&M, &str) -> String + Send + Sync>;
type Pdf<M> = Box<dyn Fn(PdfBuilder, &M) -> PdfBuilder + Send + Sync>;
pub(crate) type OfRecord<M> = Arc<dyn Fn(&M) -> Option<String> + Send + Sync>;
type Mail<M> = Box<dyn Fn(&M, Attachment) -> laravel::Result<Message> + Send + Sync>;

/// How a [`Document`] shows, and what the plugin does with its files.
pub struct DocumentDefinition<M> {
    pub(crate) label: Label,
    pub(crate) plural_label: Option<Label>,
    pub(crate) email_label: Label,
    pub(crate) remake_label: Label,
    pub(crate) icon: Icon,
    view: Option<String>,
    file_name: Option<FileName<M>>,
    pdf: Option<Pdf<M>>,
    locale: Option<OfRecord<M>>,
    pub(crate) keys: Option<(Label, Keys)>,
    pub(crate) is_kept: bool,
    pub(crate) retention: Option<ExactDuration>,
    pub(crate) recipient: Option<OfRecord<M>>,
    pub(crate) mail: Option<Mail<M>>,
    pub(crate) is_queued: bool,
}

impl<M> std::fmt::Debug for DocumentDefinition<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DocumentDefinition")
            .field("label", &self.label)
            .field("view", &self.view)
            .field("is_kept", &self.is_kept)
            .field("retention", &self.retention)
            .field("is_queued", &self.is_queued)
            .finish_non_exhaustive()
    }
}

impl<M> DocumentDefinition<M> {
    fn new(id: &str) -> Self {
        Self {
            label: id.replace('-', " ").upper_first().into(),
            plural_label: None,
            email_label: "Send by email".into(),
            remake_label: "Make again".into(),
            icon: Icon::FileText,
            view: None,
            file_name: None,
            pdf: None,
            locale: None,
            keys: None,
            is_kept: false,
            retention: None,
            recipient: None,
            mail: None,
            is_queued: false,
        }
    }

    /// Names the document on its button and on the Documents page, such as "Invoice".
    pub fn label(mut self, label: impl Into<Label>) -> Self {
        self.label = label.into();
        self
    }

    /// Names the button that opens the documents of a selection, and the file that holds them, such as "Invoices".
    pub fn plural_label(mut self, label: impl Into<Label>) -> Self {
        self.plural_label = Some(label.into());
        self
    }

    /// Names the button that emails the document, "Send by email" by default.
    pub fn email_label(mut self, label: impl Into<Label>) -> Self {
        self.email_label = label.into();
        self
    }

    /// Names the button that makes another version, "Make again" by default.
    pub fn remake_label(mut self, label: impl Into<Label>) -> Self {
        self.remake_label = label.into();
        self
    }

    /// Shows `icon` on the document's button, in place of a page of text.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = icon;
        self
    }

    /// Prints the application's view `name`, such as `documents.invoice`. Every document needs one.
    pub fn view(mut self, name: impl Into<String>) -> Self {
        self.view = Some(name.into());
        self
    }

    /// Names the file of a record and a key, without its extension, in place of the label and the record's key.
    pub fn file_name_with(mut self, name: impl Fn(&M, &str) -> String + Send + Sync + 'static) -> Self {
        self.file_name = Some(Box::new(name));
        self
    }

    /// Sets the paper, the margins, the header and the footer, and anything else of Spatie's builder:
    /// `pdf_with(|pdf, _order| pdf.format(Format::A4).footer_view("documents.footer", json!({})))`.
    pub fn pdf_with(mut self, pdf: impl Fn(PdfBuilder, &M) -> PdfBuilder + Send + Sync + 'static) -> Self {
        self.pdf = Some(Box::new(pdf));
        self
    }

    /// Writes the document, its file's name and its email in the language that `locale` gives for the record, such as
    /// the customer's, in place of the user's. None keeps the user's.
    pub fn locale_with(mut self, locale: impl Fn(&M) -> Option<String> + Send + Sync + 'static) -> Self {
        self.locale = Some(Arc::new(locale));
        self
    }

    /// Lets the user choose which document of the record to open, such as the month of a statement, under `label`.
    /// `keys` gives each key with its name as the modal opens, and the first is chosen. A key has at most 64
    /// characters.
    pub fn keys_with(
        mut self,
        label: impl Into<Label>,
        keys: impl Fn() -> Vec<(String, String)> + Send + Sync + 'static,
    ) -> Self {
        self.keys = Some((label.into(), Arc::new(keys)));
        self
    }

    /// Keeps the file that the first opening makes, and opens that file from then on, whatever changes in the record.
    /// Without it, each opening makes the document from the record as it is.
    pub fn kept(mut self) -> Self {
        self.is_kept = true;
        self
    }

    /// Has `halogen:prune` delete the kept files older than `retention`, as in `retention(365.days())`. They stay for
    /// good by default.
    ///
    /// # Panics
    ///
    /// When `retention` is shorter than a second.
    #[track_caller]
    pub fn retention(mut self, retention: impl Into<ExactDuration>) -> Self {
        let retention = retention.into();
        assert!(
            retention.as_secs() >= 1,
            "a document's retention of {retention} isn't positive"
        );
        self.retention = Some(retention);
        self
    }

    /// The address that the record's document goes to, which the email's dialog opens with. An email to a selection
    /// skips a record without one.
    pub fn recipient_with(mut self, recipient: impl Fn(&M) -> Option<String> + Send + Sync + 'static) -> Self {
        self.recipient = Some(Arc::new(recipient));
        self
    }

    /// Writes the email that carries the document, which the application words and attaches the file to:
    /// `mail_with(|order, invoice| Ok(Message::new().subject("Your invoice").text("It is attached.").attach(invoice)))`.
    /// The email carries the kept file, so the document is [`kept`](Self::kept).
    pub fn mail_with(
        mut self,
        mail: impl Fn(&M, Attachment) -> laravel::Result<Message> + Send + Sync + 'static,
    ) -> Self {
        self.mail = Some(Box::new(mail));
        self
    }

    /// Runs what the user does with a selection on the queue, for a selection that takes longer than a request. The
    /// user's notification offers the file. The panel needs its
    /// [`database_notifications`](halogen::Panel::database_notifications).
    pub fn queued(mut self) -> Self {
        self.is_queued = true;
        self
    }

    pub(crate) fn locale_of(&self, record: &M) -> Option<String> {
        self.locale.as_ref().and_then(|locale| locale(record))
    }
}

/// The definition of `D`.
///
/// # Panics
///
/// When the document has no view, or is emailed or pruned without being kept.
pub(crate) fn define<D: Document>() -> DocumentDefinition<D::Model> {
    let document = D::definition(DocumentDefinition::new(D::ID));
    assert!(document.view.is_some(), "the document `{}` has no `view`", D::ID);
    assert!(
        document.is_kept || document.mail.is_none(),
        "the document `{}` is emailed, and an email carries the kept file: call `kept`",
        D::ID
    );
    assert!(
        document.is_kept || document.retention.is_none(),
        "the document `{}` has a `retention` and keeps no file: call `kept`",
        D::ID
    );
    document
}

/// A document's file, and the name that it opens and downloads under.
pub(crate) struct Made {
    pub(crate) name: String,
    pub(crate) bytes: Vec<u8>,
}

/// Prints the document of `record`, in its language.
pub(crate) async fn make<D: Document>(
    document: &DocumentDefinition<D::Model>,
    record: &D::Model,
    key: &str,
) -> laravel::Result<Made> {
    in_locale(document.locale_of(record), async {
        let data = D::data(record, key).await?;
        let factory = laravel::resolve::<PdfFactory>().await?;
        let pdf = factory.view(document.view.clone().unwrap_or_default(), data);
        let pdf = match &document.pdf {
            Some(customize) => customize(pdf, record),
            None => pdf,
        };
        let name = match &document.file_name {
            Some(name) => name(record, key),
            None => {
                let (label, record) = (document.label.text(), key_of(record)?);
                [label.as_str(), record.as_str(), key]
                    .into_iter()
                    .filter(|part| !part.is_empty())
                    .collect::<Vec<_>>()
                    .join(" ")
            }
        };
        Ok(Made {
            name: file_name(&name),
            bytes: pdf.generate_pdf_content().await?,
        })
    })
    .await
}

/// Runs `work` in `locale`, and leaves the request in its own.
pub(crate) async fn in_locale<T>(locale: Option<String>, work: impl Future<Output = T> + Send) -> T {
    let Some(locale) = locale else {
        return work.await;
    };
    let own = lang::locale();
    lang::set_locale(locale);
    let done = work.await;
    lang::set_locale(own);
    done
}

/// `name` with the extension, as a file system and a download's header take it.
pub(crate) fn file_name(name: &str) -> String {
    let name: String = name
        .strip_suffix(".pdf")
        .unwrap_or(name)
        .chars()
        .map(|character| match character {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '-',
            character if character.is_control() => ' ',
            character => character,
        })
        .take(NAME_LENGTH)
        .collect();
    format!("{}.pdf", name.trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_s_name_keeps_its_words_and_loses_what_a_path_reads() {
        assert_eq!(file_name("Hóa đơn 12/2026"), "Hóa đơn 12-2026.pdf");
        assert_eq!(file_name("../../etc/passwd"), "..-..-etc-passwd.pdf");
        assert_eq!(file_name("Invoice 7.pdf"), "Invoice 7.pdf");
        assert_eq!(file_name("Invoice\r\n7"), "Invoice  7.pdf");
        assert_eq!(file_name(&"a".repeat(400)).len(), NAME_LENGTH + 4);
    }
}
