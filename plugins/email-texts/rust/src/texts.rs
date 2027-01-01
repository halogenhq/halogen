use std::marker::PhantomData;

use halogen::HasOptions;
use halogen::custom::BoxFuture;
use halogen::form::FormData;
use halogen::i18n::Label;
use halogen::rich_content::{self, fill_merge_tags};
use halogen::store::{Capability, RecordStore, Stored};
use halogen::table::{SortDirection, SourcePage, SourceQuery, TableSource};
use laravel::OrAbort;
use laravel::lang;
use laravel::time::Timestamp;
use laravel::validation::InvalidInput;
use serde::Serialize;

use crate::actions::send_test;
use crate::email::{Wording, name_of};
use crate::faults::{Faults, faults, listed};
use crate::preview::Preview;
use crate::settings::{Settings, settings};
use crate::state::State;
use crate::stored::{self, Scope, StoredText, is_locale};
use crate::text::{in_locale, outgoing};
use crate::{EmailText, EmailTextsUser};

/// An email's text in one language, as the panel lists and edits it.
#[derive(halogen::Row, Serialize, Clone)]
pub struct LanguageText {
    /// The language's tag, as `pt-BR`.
    #[row(key)]
    pub locale: String,
    /// The language's name.
    pub language: String,
    pub subject: String,
    pub body: String,
    pub state: State,
    /// When the team last changed the text, none for the default.
    pub updated_at: Option<Timestamp>,
    /// What its pages show beside it.
    #[serde(skip)]
    pub details: Details,
}

/// What the pages of a [`LanguageText`] show beside it, which no list, API or tool reads.
#[derive(Clone, Debug)]
pub struct Details {
    /// The team's text of the language, none for the default.
    pub(crate) own: Option<StoredText>,
    /// Why the text isn't sent.
    pub(crate) notice: Option<String>,
    pub(crate) default_subject: String,
    pub(crate) default_body: String,
    pub(crate) preview: Option<Preview>,
    pub(crate) send_test: fn(Vec<Scope>, String, String) -> BoxFuture<'static, ()>,
}

impl LanguageText {
    fn version(&self) -> String {
        self.details
            .own
            .as_ref()
            .map_or_else(|| "0".to_owned(), StoredText::version)
    }
}

/// The texts of the email `E`, one for each language of the panel.
pub struct Texts<E>(pub(crate) PhantomData<fn() -> E>);

impl<E> Default for Texts<E> {
    fn default() -> Self {
        Self(PhantomData)
    }
}

impl<U: EmailTextsUser, E: EmailText> TableSource<U> for Texts<E> {
    type Row = LanguageText;

    const SORTABLE: &'static [&'static str] = &["locale"];

    // In the order that the panel names the languages in, unless the user sorts them.
    async fn records(&self, query: &SourceQuery, _user: &U) -> laravel::Result<SourcePage<LanguageText>> {
        let settings = settings::<U>().await?;
        let texts = Both::cached::<E>(&settings).await?;
        let mut rows = Vec::with_capacity(settings.locales.len());
        for (locale, language) in &settings.locales {
            rows.push(row::<E>(locale, language, &texts)?);
        }
        if let Some((_, direction)) = query.sort.first() {
            rows.sort_by(|one, other| one.locale.cmp(&other.locale));
            if *direction == SortDirection::Desc {
                rows.reverse();
            }
        }
        let total = u64::try_from(rows.len())?;
        let page = rows
            .into_iter()
            .skip(usize::try_from(query.offset())?)
            .take(usize::try_from(query.per_page)?)
            .collect();
        Ok(SourcePage::new(page).total(total))
    }
}

impl<U: EmailTextsUser, E: EmailText> RecordStore<U> for Texts<E> {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find, Capability::Update, Capability::Exists];

    fn version(&self, text: &LanguageText) -> Option<String> {
        Some(text.version())
    }

    async fn find(&self, key: &str, _user: &U) -> laravel::Result<Option<LanguageText>> {
        let Some(mut text) = read::<U, E>(key).await? else {
            return Ok(None);
        };
        let preview = Preview::of::<E>(&text.locale, text.subject.clone(), text.body.clone()).await;
        text.details.preview = Some(preview);
        Ok(Some(text))
    }

    async fn update(
        &self,
        key: &str,
        version: Option<&str>,
        data: FormData<LanguageText>,
        _user: &U,
    ) -> laravel::Result<Stored<LanguageText>> {
        let current = read::<U, E>(key).await?.or_abort(404)?;
        if version.is_some_and(|version| version != current.version()) {
            return Ok(Stored::Stale(current));
        }
        let wording = Wording {
            subject: data
                .get(LanguageText::subject)
                .unwrap_or_else(|| current.subject.clone()),
            body: data.get(LanguageText::body).unwrap_or_else(|| current.body.clone()),
        };
        refuse(&faults::<E>(&wording)?)?;
        let scope = settings::<U>().await?.scope()?;
        let own = current.details.own.as_ref();
        let saved = stored::save(&scope, E::NAME, &current.locale, &wording, own).await?;
        let text = read::<U, E>(key).await?.or_abort(404)?;
        Ok(if saved {
            Stored::Saved(text)
        } else {
            Stored::Stale(text)
        })
    }

    async fn exists(&self, key: &str) -> laravel::Result<bool> {
        Ok(settings::<U>().await?.locale(key).is_some())
    }
}

// The form's rules refuse an unknown tag of the subject, and the editor drops one of the body.
fn refuse(faults: &Faults) -> laravel::Result<()> {
    if faults.is_empty() {
        return Ok(());
    }
    let mut invalid = InvalidInput::new();
    for (field, unknown) in [
        ("subject", &faults.unknown_in_subject),
        ("body", &faults.unknown_in_body),
    ] {
        if !unknown.is_empty() {
            invalid.add(field, lang::get!("The email has no :tags.", tags = listed(unknown)));
        }
    }
    if !faults.missing.is_empty() {
        invalid.add(
            "body",
            lang::get!(
                "Keep :tags in the text, since the email needs it.",
                tags = listed(&faults.missing)
            ),
        );
    }
    Err(invalid.into())
}

/// The text of the language `key` from the table.
async fn read<U: EmailTextsUser, E: EmailText>(key: &str) -> laravel::Result<Option<LanguageText>> {
    let settings = settings::<U>().await?;
    let Some((locale, language)) = settings.locale(key) else {
        return Ok(None);
    };
    row::<E>(locale, language, &Both::fresh::<E>(&settings).await?).map(Some)
}

/// How many of the email's texts aren't sent.
pub(crate) async fn needing_attention<U: EmailTextsUser, E: EmailText>() -> laravel::Result<usize> {
    let settings = settings::<U>().await?;
    let mut count = 0;
    for text in Both::cached::<E>(&settings).await?.own {
        if settings.locale(&text.locale).is_some() && !faults::<E>(&text.wording())?.is_empty() {
            count += 1;
        }
    }
    Ok(count)
}

/// The team's texts of an email: those that the panel writes, and under a tenant the application's.
struct Both {
    own: Vec<StoredText>,
    application: Vec<StoredText>,
}

impl Both {
    async fn cached<E: EmailText>(settings: &Settings) -> laravel::Result<Self> {
        Ok(Self {
            own: cached::<E>(settings.scope()?).await?,
            application: if settings.tenant_texts {
                cached::<E>(Scope::application()).await?
            } else {
                Vec::new()
            },
        })
    }

    async fn fresh<E: EmailText>(settings: &Settings) -> laravel::Result<Self> {
        Ok(Self {
            own: stored::fresh(&settings.scope()?, E::NAME).await?,
            application: if settings.tenant_texts {
                stored::fresh(&Scope::application(), E::NAME).await?
            } else {
                Vec::new()
            },
        })
    }
}

async fn cached<E: EmailText>(scope: Scope) -> laravel::Result<Vec<StoredText>> {
    let mut texts = stored::texts(&scope).await?;
    texts.retain(|text| text.email == E::NAME);
    Ok(texts)
}

fn row<E: EmailText>(locale: &str, language: &Label, texts: &Both) -> laravel::Result<LanguageText> {
    let all = texts.own.iter().cloned();
    let (own, mut others): (Vec<_>, Vec<_>) = all.partition(|text| is_locale(&text.locale, locale));
    others.extend(texts.application.iter().cloned());
    let own = own.into_iter().next();
    // What goes out without a text of this language, as a send finds it.
    let default = in_locale(locale, || outgoing::<E>(&others, |_, _| {}))?;
    let faults = match &own {
        Some(text) => faults::<E>(&text.wording())?,
        None => Faults::default(),
    };
    let labels = labels::<E>()?;
    let wording = own.as_ref().map_or_else(|| default.clone(), StoredText::wording);
    Ok(LanguageText {
        locale: locale.to_owned(),
        language: language.text(),
        subject: wording.subject,
        body: wording.body,
        state: match &own {
            None => State::Default,
            Some(_) if faults.is_empty() => State::Changed,
            Some(_) => State::NeedsAttention,
        },
        updated_at: own.as_ref().and_then(|text| text.updated_at),
        details: Details {
            notice: faults.notice(),
            default_subject: fill_merge_tags(&default.subject, |name: String| shown(&labels, &name)),
            default_body: rich_content::render(&default.body)
                .merge_tags_with(|name: String| shown(&labels, &name))
                .to_html_sync()?
                .into_string(),
            preview: None,
            send_test: send_test::<E>,
            own,
        },
    })
}

fn labels<E: EmailText>() -> laravel::Result<Vec<(String, String)>> {
    E::Tag::options()
        .into_iter()
        .map(|(tag, label)| Ok((name_of::<E>(&tag)?, label.text())))
        .collect()
}

// A tag of the default by its label, as the editor shows it.
fn shown(labels: &[(String, String)], name: &str) -> String {
    let label = labels
        .iter()
        .find(|(tag, _)| tag == name)
        .map_or(name, |(_, label)| label.as_str());
    format!("{{{{ {label} }}}}")
}
