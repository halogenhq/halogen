use std::collections::BTreeMap;

use halogen::HasOptions;
use halogen::custom::CustomEntry;
use halogen::i18n::Label;
use halogen::rich_content::MergeTagValue;
use laravel::mail;
use serde::Serialize;

use crate::email::name_of;
use crate::text::{BODY_SLOT, SUBJECT_SLOT, in_locale};
use crate::{EmailText, PREVIEW, Text};

/// The sample email, which the element fills with the words of the open form.
#[derive(Clone, Debug, Serialize)]
pub(crate) struct Preview {
    /// The email's HTML with the slots in place of its words, none when the sample fails.
    frame: Option<String>,
    values: BTreeMap<String, TagPreview>,
    pub(crate) subject: String,
    pub(crate) body: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
enum TagPreview {
    Text(String),
    Html(String),
}

impl Preview {
    /// The sample of `E` in the language `locale`, around the saved `subject` and `body`.
    pub(crate) async fn of<E: EmailText>(locale: &str, subject: String, body: String) -> Self {
        let drawn = match E::sample(Text::preview()).await {
            Ok(sample) => in_locale(locale, || draw(sample)),
            Err(error) => Err(error),
        };
        let (frame, values) = match drawn {
            Ok((frame, values)) => (Some(frame), values),
            Err(error) => {
                laravel::report(error);
                (None, BTreeMap::new())
            }
        };
        Self {
            frame,
            values,
            subject,
            body,
        }
    }
}

fn draw<E: EmailText>(sample: E) -> laravel::Result<(String, BTreeMap<String, TagPreview>)> {
    let mut values = BTreeMap::new();
    for (tag, _) in E::Tag::options() {
        let name = name_of::<E>(&tag)?;
        let value = match sample.value(tag)? {
            MergeTagValue::Html(html) => TagPreview::Html(html.into_string()),
            MergeTagValue::Text(text) => TagPreview::Text(text),
            _ => continue,
        };
        values.insert(name, value);
    }
    let email = mail::render(sample)?;
    let frame = email.html().unwrap_or_default().to_owned();
    if !frame.contains(BODY_SLOT) {
        return Err(laravel::Error::msg(format!(
            "the email `{}` shows no `body` in its view `{}`: write it with `{{{{ body|safe }}}}`, and build the message \
             with `Text::message`",
            E::NAME,
            E::VIEW
        )));
    }
    Ok((frame, values))
}

pub(crate) struct EmailTextsPreview;

impl CustomEntry for EmailTextsPreview {
    const COMPONENT: &'static str = PREVIEW;
    type Props = PreviewProps;
    type Value = Preview;
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct PreviewProps {
    subject_slot: &'static str,
    body_slot: &'static str,
    labels: PreviewLabels,
}

#[derive(Serialize)]
struct PreviewLabels {
    subject: Label,
    width: Label,
    desktop: Label,
    phone: Label,
    failed: Label,
}

impl PreviewProps {
    pub(crate) fn new() -> Self {
        Self {
            subject_slot: SUBJECT_SLOT,
            body_slot: BODY_SLOT,
            labels: PreviewLabels {
                subject: "Subject".into(),
                width: "Width of the preview".into(),
                desktop: "Desktop".into(),
                phone: "Phone".into(),
                failed: "The preview can't be drawn. The application's log says why.".into(),
            },
        }
    }
}
