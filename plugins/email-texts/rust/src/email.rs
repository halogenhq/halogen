use halogen::HasOptions;
use halogen::i18n::Label;
use halogen::rich_content::{MergeTagValue, fill_merge_tags};
use laravel::mail::Mailable;
use laravel::view::{data, view};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::Text;

/// An email whose subject and body the team words in the panel. The application's mailable implements it, and builds its
/// message from its [`Text`]:
///
/// ```ignore
/// #[derive(Clone, Copy, PartialEq, Serialize, Deserialize, HasLabel, HasOptions)]
/// #[serde(rename_all = "snake_case")]
/// pub enum OrderTag {
///     CustomerName,
///     TrackButton,
/// }
///
/// pub struct OrderShipped {
///     customer: String,
///     tracking_url: String,
///     text: Text<Self>,
/// }
///
/// impl EmailText for OrderShipped {
///     type Tag = OrderTag;
///     const NAME: &'static str = "order-shipped";
///     const REQUIRED_TAGS: &'static [OrderTag] = &[OrderTag::TrackButton];
///     const HTML_TAGS: &'static [OrderTag] = &[OrderTag::TrackButton];
///
///     fn label() -> Label {
///         "Order shipped".into()
///     }
///
///     fn default_text() -> DefaultText {
///         DefaultText::new(
///             lang::get!("Your order is on its way"),
///             lang::get!("<p>Hi {{ customer_name }},</p><p>{{ track_button }}</p>"),
///         )
///     }
///
///     fn value(&self, tag: OrderTag) -> laravel::Result<MergeTagValue> {
///         match tag {
///             OrderTag::CustomerName => Ok(self.customer.as_str().into()),
///             OrderTag::TrackButton => button(&lang::get!("Track your order"), &self.tracking_url),
///         }
///     }
///
///     async fn sample(text: Text<Self>) -> laravel::Result<Self> {
///         Ok(Self { customer: "Ada".into(), tracking_url: "https://example.com".into(), text })
///     }
/// }
///
/// impl Mailable for OrderShipped {
///     fn build(&self) -> laravel::Result<Message> {
///         self.text.message(self)
///     }
/// }
/// ```
pub trait EmailText: Mailable + Sized {
    /// The tags that a text may name, an enum whose serde names are the tags', as `{{ customer_name }}`.
    type Tag: HasOptions + Serialize + DeserializeOwned + PartialEq + Send + Sync;

    /// What the table and the URL call the email, in kebab case. A text of another name is another email's.
    const NAME: &'static str;

    /// The tags that a text keeps, such as the link that the email is for.
    const REQUIRED_TAGS: &'static [Self::Tag] = &[];

    /// The tags whose value is HTML, such as a button or a table, which the body alone takes.
    const HTML_TAGS: &'static [Self::Tag] = &[];

    /// The view around the body, which gets the `subject` and the `body`, HTML that it writes with `|safe`. Laravel's
    /// mail layout unless the email names one of the application's.
    const VIEW: &'static str = "halogen-email-texts::message";

    /// What the team calls the email, such as "Order shipped".
    fn label() -> Label;

    /// When the email goes out, a line under the heading of its page.
    fn description() -> Option<Label> {
        None
    }

    /// The text that goes out until the team changes it, in the language that `lang::locale()` names.
    fn default_text() -> DefaultText;

    /// What `tag` says in this email: text, which the body escapes, or HTML for a tag of
    /// [`HTML_TAGS`](Self::HTML_TAGS).
    ///
    /// # Errors
    ///
    /// When the value doesn't render, which fails the email.
    fn value(&self, tag: Self::Tag) -> laravel::Result<MergeTagValue>;

    /// An email with made-up values, which holds `text`, for the preview and the test. Name no customer: whoever may
    /// see the texts sees the values.
    ///
    /// # Errors
    ///
    /// When there is none to show, which the preview says in its place.
    fn sample(text: Text<Self>) -> impl Future<Output = laravel::Result<Self>> + Send;
}

/// An email's text as the code has it: a subject, and a body in HTML, both with their tags as `{{ name }}`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DefaultText {
    pub(crate) subject: String,
    pub(crate) body: String,
}

impl DefaultText {
    /// The text of `subject` and `body`, as in `DefaultText::new("Welcome", "<p>Hi {{ first_name }},</p>")`.
    pub fn new(subject: impl Into<String>, body: impl Into<String>) -> Self {
        Self {
            subject: subject.into(),
            body: body.into(),
        }
    }

    /// The text as the editor stores one, where a tag of the body is an element.
    pub(crate) fn into_stored(self) -> Wording {
        Wording {
            subject: self.subject,
            body: fill_merge_tags(&self.body, |name: String| {
                format!(r#"<span data-type="mergeTag" data-id="{name}">{{{{ {name} }}}}</span>"#)
            }),
        }
    }
}

/// A subject with its tags as `{{ name }}`, and a body as the rich editor stores it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Wording {
    pub(crate) subject: String,
    pub(crate) body: String,
}

/// A button of Laravel's mail components, as the value of a tag that [`EmailText::HTML_TAGS`] names.
///
/// # Errors
///
/// When the view doesn't render.
pub fn button(label: &str, url: &str) -> laravel::Result<MergeTagValue> {
    Ok(view("halogen-email-texts::button", data! { label, url })
        .render()?
        .into())
}

/// The name of `tag`, its serde form.
pub(crate) fn name_of<E: EmailText>(tag: &E::Tag) -> laravel::Result<String> {
    match serde_json::to_value(tag)? {
        Value::String(name) => Ok(name),
        _ => Err(laravel::Error::msg(format!(
            "a tag of the email `{}` serializes to no string",
            E::NAME
        ))),
    }
}

pub(crate) fn tag_named<E: EmailText>(name: &str) -> Option<E::Tag> {
    serde_json::from_value(Value::String(name.to_owned())).ok()
}

/// The tags that the subject takes, those whose value is text.
pub(crate) fn subject_tags<E: EmailText>() -> Vec<(E::Tag, Label)> {
    E::Tag::options()
        .into_iter()
        .filter(|(tag, _)| !E::HTML_TAGS.contains(tag))
        .collect()
}
