use std::fmt::Display;
use std::future::poll_fn;
use std::marker::PhantomData;
use std::pin::pin;
use std::sync::{Arc, Mutex, PoisonError};

use halogen::rich_content::{self, MergeTagValue, fill_merge_tags};
use laravel::lang;
use laravel::mail::Message;
use laravel::view::{data, view};

use crate::EmailText;
use crate::email::Wording;
use crate::faults::{Faults, faults};
use crate::stored::{self, Scope, StoredText, is_locale};

/// Where the preview's element writes the draft into the email.
pub(crate) const SUBJECT_SLOT: &str = "halogen-email-subject";
pub(crate) const BODY_SLOT: &str = "<!--halogen-email-body-->";

/// The words of an email `E`: what the team wrote, over the code's default. Load them before the mailable is sent, and
/// build its message from them, in the language that Laravel builds the email in:
///
/// ```ignore
/// let text = Text::load().await?;
/// mail::to(&customer).queue(OrderShipped { order, text }).await?;
/// ```
pub struct Text<E> {
    // Of every language, a tenant's before the application's.
    changed: Arc<[StoredText]>,
    mode: Mode,
    email: PhantomData<fn() -> E>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Send,
    Test,
    Preview,
}

impl<E> Clone for Text<E> {
    fn clone(&self) -> Self {
        Self {
            changed: Arc::clone(&self.changed),
            mode: self.mode,
            email: PhantomData,
        }
    }
}

impl<E> std::fmt::Debug for Text<E> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Text")
            .field("mode", &self.mode)
            .finish_non_exhaustive()
    }
}

impl<E: EmailText> Text<E> {
    /// The application's texts, from the cache.
    ///
    /// # Errors
    ///
    /// When neither the cache nor the table answers.
    pub async fn load() -> laravel::Result<Self> {
        Self::of(&[Scope::application()]).await
    }

    /// The texts of the tenant whose key is `key`, and the application's where the tenant has none, as in
    /// `Text::load_tenant(order.shop_id).await?`. An email names its tenant itself, since many go out where no request
    /// has one.
    ///
    /// # Errors
    ///
    /// As [`load`](Self::load)'s.
    pub async fn load_tenant(key: impl Display) -> laravel::Result<Self> {
        Self::of(&[Scope::tenant(key), Scope::application()]).await
    }

    pub(crate) async fn of(scopes: &[Scope]) -> laravel::Result<Self> {
        let mut changed = Vec::new();
        for scope in scopes {
            let texts = stored::texts(scope).await?;
            changed.extend(texts.into_iter().filter(|text| text.email == E::NAME));
        }
        Ok(Self {
            changed: changed.into(),
            mode: Mode::Send,
            email: PhantomData,
        })
    }

    /// The texts with a mark before the subject.
    pub(crate) fn for_test(self) -> Self {
        Self {
            mode: Mode::Test,
            ..self
        }
    }

    /// The places of a subject and a body, which the preview fills in the browser.
    pub(crate) fn preview() -> Self {
        Self {
            changed: Arc::default(),
            mode: Mode::Preview,
            email: PhantomData,
        }
    }

    /// The message of `email`, with its subject and its body, to which the mailable adds its attachments and headers.
    ///
    /// A text that names a tag that the email hasn't, or that lacks one it needs, isn't sent: the next one is, in the
    /// end the code's, and the error is reported.
    ///
    /// # Errors
    ///
    /// When the value of a tag doesn't render.
    pub fn message(&self, email: &E) -> laravel::Result<Message> {
        let (subject, body) = match self.mode {
            Mode::Preview => (SUBJECT_SLOT.to_owned(), BODY_SLOT.to_owned()),
            Mode::Send | Mode::Test => {
                let wording = outgoing::<E>(&self.changed, report_refused::<E>)?;
                (subject_of(email, &wording.subject)?, body_of(email, &wording.body)?)
            }
        };
        let subject = match self.mode {
            Mode::Test => format!("[{}] {subject}", lang::get!("Test")),
            Mode::Send | Mode::Preview => subject,
        };
        Ok(Message::new()
            .subject(subject.as_str())
            .view(view(E::VIEW, data! { subject, body })))
    }
}

/// The words that go out in the current language, out of the team's texts `changed`, the nearest scope's first: the
/// team's in the language or in the one without its region, then the code's where the code has the language, then the
/// team's in the fallback language, then the code's. `refused` hears of each text that is passed over.
pub(crate) fn outgoing<E: EmailText>(
    changed: &[StoredText],
    refused: fn(&StoredText, &Faults),
) -> laravel::Result<Wording> {
    let locale = lang::locale();
    for tag in chain(&locale) {
        if let Some(wording) = changed_in::<E>(changed, &tag, refused)? {
            return Ok(wording);
        }
    }
    let default = E::default_text();
    let fallback = laravel::config().app.fallback_locale.clone();
    if !is_locale(&locale, &fallback)
        && in_locale(&fallback, E::default_text) == default
        && let Some(wording) = changed_in::<E>(changed, &fallback, refused)?
    {
        return Ok(wording);
    }
    Ok(default.into_stored())
}

fn changed_in<E: EmailText>(
    changed: &[StoredText],
    locale: &str,
    refused: fn(&StoredText, &Faults),
) -> laravel::Result<Option<Wording>> {
    for text in changed.iter().filter(|text| is_locale(&text.locale, locale)) {
        let wording = text.wording();
        let faults = faults::<E>(&wording)?;
        if faults.is_empty() {
            return Ok(Some(wording));
        }
        refused(text, &faults);
    }
    Ok(None)
}

fn report_refused<E: EmailText>(text: &StoredText, faults: &Faults) {
    laravel::report(laravel::Error::msg(format!(
        "the text of the email `{}` in `{}` isn't sent: {}",
        E::NAME,
        text.locale,
        faults.reason()
    )));
}

/// `locale`, and the language without its region, but for Chinese, whose regions write two scripts.
fn chain(locale: &str) -> Vec<String> {
    let mut chain = vec![locale.to_owned()];
    if let Some((language, _)) = locale.split_once(['-', '_'])
        && !language.eq_ignore_ascii_case("zh")
    {
        chain.push(language.to_owned());
    }
    chain
}

/// What `read` gives in `locale`. It runs at once, so nothing else of the request sees the language.
pub(crate) fn in_locale<T>(locale: &str, read: impl FnOnce() -> T) -> T {
    let before = lang::locale();
    lang::set_locale(locale);
    let read = read();
    lang::set_locale(before);
    read
}

/// What `work` gives in `locale`. Each poll puts the request's language back, which the rest of the request reads.
pub(crate) async fn within<T>(locale: &str, work: impl Future<Output = T>) -> T {
    let mut work = pin!(work);
    poll_fn(|context| in_locale(locale, || work.as_mut().poll(context))).await
}

fn subject_of<E: EmailText>(email: &E, subject: &str) -> laravel::Result<String> {
    let failed = Mutex::new(None);
    let filled = fill_merge_tags(subject, |tag: E::Tag| match email.value(tag) {
        Ok(MergeTagValue::Text(text)) => text,
        Ok(_) => keep(
            &failed,
            laravel::Error::msg(format!(
                "a tag of the email `{}` gives HTML to its subject: name it in `HTML_TAGS`",
                E::NAME
            )),
        ),
        Err(error) => keep(&failed, error),
    });
    first(failed)?;
    // A header is one line.
    Ok(filled.split_whitespace().collect::<Vec<_>>().join(" "))
}

fn body_of<E: EmailText>(email: &E, body: &str) -> laravel::Result<String> {
    let (failed, blocks) = (Mutex::new(None), Mutex::new(Vec::new()));
    let filled = rich_content::render(body)
        .merge_tags_with(|tag: E::Tag| match email.value(tag) {
            Ok(MergeTagValue::Html(html)) => {
                let mut blocks = blocks.lock().unwrap_or_else(PoisonError::into_inner);
                blocks.push(html.into_string());
                place(blocks.len() - 1)
            }
            Ok(MergeTagValue::Text(text)) => text,
            Ok(_) => String::new(),
            Err(error) => keep(&failed, error),
        })
        .to_html_sync()?
        .into_string();
    first(failed)?;
    let blocks = blocks.into_inner().unwrap_or_else(PoisonError::into_inner);
    Ok(blocks.iter().enumerate().fold(filled, |body, (at, html)| {
        // A paragraph holds no table, which a button is, so one that holds the tag alone gives way to it.
        body.replace(&format!("<p>{}</p>", place(at)), html)
            .replace(&place(at), html)
    }))
}

// Private use, which no one types and nothing escapes.
fn place(at: usize) -> String {
    format!("\u{E000}{at}\u{E001}")
}

fn keep(failed: &Mutex<Option<laravel::Error>>, error: laravel::Error) -> String {
    failed
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get_or_insert(error);
    String::new()
}

fn first(failed: Mutex<Option<laravel::Error>>) -> laravel::Result<()> {
    match failed.into_inner().unwrap_or_else(PoisonError::into_inner) {
        Some(error) => Err(error),
        None => Ok(()),
    }
}
