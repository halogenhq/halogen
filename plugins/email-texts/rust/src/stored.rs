use std::fmt::Display;

use laravel::cache;
use laravel::db::{self, Builder, FromRow, col};
use laravel::time::{Timestamp, ToSpan};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::email::Wording;

const TABLE: &str = "halogen_email_texts";

/// Whose texts: the application's, or a tenant's by its key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Scope(String);

impl Scope {
    pub(crate) fn application() -> Self {
        Self(String::new())
    }

    pub(crate) fn tenant(key: impl Display) -> Self {
        Self(key.to_string())
    }

    /// The tenant of the panel's request.
    pub(crate) fn current_tenant() -> laravel::Result<Self> {
        match halogen::tenancy::key_as::<Value>() {
            Some(Value::String(key)) => Ok(Self(key)),
            Some(key) => Ok(Self(key.to_string())),
            None => Err(laravel::Error::msg(
                "the plugin keeps the texts of each tenant, and the request has none",
            )),
        }
    }

    fn cache_key(&self) -> String {
        format!("halogen-email-texts:{}", self.0)
    }
}

/// A text that the team wrote.
#[derive(Clone, Debug, Serialize, Deserialize, FromRow)]
pub(crate) struct StoredText {
    pub(crate) email: String,
    pub(crate) locale: String,
    subject: String,
    body: String,
    pub(crate) revision: i64,
    pub(crate) updated_at: Option<Timestamp>,
}

impl StoredText {
    pub(crate) fn wording(&self) -> Wording {
        Wording {
            subject: self.subject.clone(),
            body: self.body.clone(),
        }
    }
}

/// Whether two spellings name one language, as `pt-BR` and `pt_BR` do.
pub(crate) fn is_locale(one: &str, other: &str) -> bool {
    one.replace('_', "-").eq_ignore_ascii_case(&other.replace('_', "-"))
}

fn of_scope(scope: &Scope) -> Builder {
    db::table(TABLE).filter(col("tenant").eq(scope.0.clone()))
}

fn of_text(scope: &Scope, email: &str, locale: &str) -> Builder {
    of_scope(scope)
        .filter(col("email").eq(email.to_owned()))
        .filter(col("locale").eq(locale.to_owned()))
}

async fn read(scope: &Scope) -> laravel::Result<Vec<StoredText>> {
    of_scope(scope)
        .select(["email", "locale", "subject", "body", "revision", "updated_at"])
        .order_by("id")
        .get::<StoredText>()
        .await
}

/// The scope's texts of every email, as the cache keeps them. They are few, and a page counts those of each email.
pub(crate) async fn texts(scope: &Scope) -> laravel::Result<Vec<StoredText>> {
    let cache = cache::memo()?;
    let key = scope.cache_key();
    if let Some(texts) = cache.get::<Vec<StoredText>>(&key).await? {
        return Ok(texts);
    }
    let texts = read(scope).await?;
    // `add` keeps what a save put after this read began, where `put` would bring the old texts back.
    cache.add(&key, &texts, 1.hours()).await?;
    Ok(texts)
}

/// The text as the table has it, whatever the cache keeps.
pub(crate) async fn find(scope: &Scope, email: &str, locale: &str) -> laravel::Result<Option<StoredText>> {
    of_text(scope, email, locale)
        .select(["email", "locale", "subject", "body", "revision", "updated_at"])
        .first::<StoredText>()
        .await
}

/// Writes the text over the one whose revision is `revision`, or 0 for none yet, and says whether it did.
pub(crate) async fn save(
    scope: &Scope,
    email: &str,
    locale: &str,
    wording: &Wording,
    revision: i64,
) -> laravel::Result<bool> {
    let now = laravel::now().timestamp();
    let written = if revision == 0 {
        db::table(TABLE)
            .insert_or_ignore(db::values! {
                email: email,
                tenant: scope.0.clone(),
                locale: locale,
                subject: wording.subject.clone(),
                body: wording.body.clone(),
                revision: 1,
                created_at: now,
                updated_at: now,
            })
            .await?
    } else {
        of_text(scope, email, locale)
            .filter(col("revision").eq(revision))
            .update(db::values! {
                subject: wording.subject.clone(),
                body: wording.body.clone(),
                revision: revision + 1,
                updated_at: now,
            })
            .await?
    };
    if written > 0 {
        refresh(scope.clone()).await?;
    }
    Ok(written > 0)
}

/// Takes the team's text away, so that the default goes out.
pub(crate) async fn reset(scope: &Scope, email: &str, locale: &str) -> laravel::Result<()> {
    of_text(scope, email, locale).delete().await?;
    refresh(scope.clone()).await
}

async fn refresh(scope: Scope) -> laravel::Result<()> {
    db::after_commit(move || async move {
        // The save has committed, so a cache that refuses the texts is reported rather than failing it.
        let put = async {
            let texts = read(&scope).await?;
            cache::memo()?.put(&scope.cache_key(), &texts, 1.hours()).await
        };
        if let Err(error) = put.await {
            laravel::report(error);
        }
        Ok(())
    })
    .await
}
