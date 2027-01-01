use std::collections::HashMap;

use halogen::entries::EntryFile;
use laravel::db::{self, Builder, col};
use laravel::mail::{self, Attachment};
use laravel::model::{Model, model};
use laravel::time::Timestamp;
use laravel::{storage, str};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::document::{Document, DocumentDefinition, define, in_locale, make};
use crate::{DocumentsConfig, PDF};

// How often a version that another user took meanwhile is counted again.
const ATTEMPTS: u32 = 5;

/// A file that the plugin keeps: one version of a record's document.
#[model(table = "halogen_documents")]
pub struct KeptDocument {
    pub id: i64,
    /// The [`ID`](Document::ID) of its document.
    pub document: String,
    /// The morph name of its record, such as `order`.
    pub record_type: String,
    pub record_key: String,
    /// The key of the tenant that it was made under, or "".
    pub tenant: String,
    /// The key that the user chose, or "".
    pub document_key: String,
    /// From 1, which the first opening makes.
    pub version: i64,
    pub disk: String,
    pub path: String,
    /// What it opens and downloads as.
    pub name: String,
    /// In bytes.
    pub size: i64,
    /// The name of the user who made it, or none for the application's own code.
    pub made_by: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

/// An email that carried a kept document.
#[model(table = "halogen_document_sends")]
pub struct DocumentSend {
    pub id: i64,
    pub document_id: i64,
    pub recipient: String,
    /// The name of the user who sent it.
    pub sent_by: Option<String>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl KeptDocument {
    /// Its contents, from its disk.
    ///
    /// # Errors
    ///
    /// Fails when the disk can't read the file.
    pub async fn contents(&self) -> laravel::Result<Vec<u8>> {
        Ok(storage::disk(&self.disk)?.get(&self.path).await?.to_vec())
    }

    /// The file as an email's attachment, which the email reads as it is sent.
    pub fn attachment(&self) -> Attachment {
        Attachment::from_storage_disk(&self.disk, &self.path)
            .name(&self.name)
            .content_type(PDF)
    }

    /// Deletes the file and its row.
    ///
    /// # Errors
    ///
    /// Fails when the disk can't delete the file, whose row then stays.
    pub async fn forget(&self) -> laravel::Result<()> {
        storage::disk(&self.disk)?.delete(&self.path).await?;
        Self::query().filter(Self::id.eq(self.id)).delete().await?;
        Ok(())
    }
}

/// The newest file that the plugin keeps of `record`'s document `D` under `key`, "" for a document without keys.
///
/// # Errors
///
/// Fails when the query does.
pub async fn kept<D: Document>(record: &D::Model, key: &str) -> laravel::Result<Option<KeptDocument>> {
    versions::<D>(record, key)?
        .order_by(KeptDocument::version.desc())
        .first()
        .await
}

/// The file that the plugin keeps of `record`'s document `D` under `key`, which it makes when there is none, such as
/// from the listener that an invoice's issue runs: `halogen_documents::keep::<Invoice>(&order, "").await?`.
///
/// # Errors
///
/// Fails when the document can't be made or written.
pub async fn keep<D: Document>(record: &D::Model, key: &str) -> laravel::Result<KeptDocument> {
    keep_by::<D>(&define::<D>(), record, key, None).await
}

/// Makes another version of `record`'s document `D` under `key`, and leaves the older ones.
///
/// # Errors
///
/// Fails when the document can't be made or written.
pub async fn remake<D: Document>(record: &D::Model, key: &str) -> laravel::Result<KeptDocument> {
    remake_by::<D>(&define::<D>(), record, key, None).await
}

/// The files that the plugin keeps of the records `keys` of `M`, newest first, for an entry on their View page:
/// `FileEntry::loaded("documents", |order: &Order| order.id, kept_files::<Order>).disk("local")`, on the disk that
/// `DOCUMENTS_DISK` names. Whoever sees the entry opens the files, so it is `visible_for` who may.
///
/// # Errors
///
/// Fails when the query does.
pub async fn kept_files<M: Model>(keys: Vec<M::Key>) -> laravel::Result<HashMap<M::Key, Vec<EntryFile>>> {
    let texts: Vec<String> = keys.iter().map(ToString::to_string).collect();
    let kept = in_tenant()
        .filter(KeptDocument::record_type.eq(M::META.morph))
        .filter(KeptDocument::record_key.is_in(texts))
        .filter(KeptDocument::disk.eq(disk()))
        .order_by(KeptDocument::id.desc())
        .get()
        .await?;
    Ok(keys
        .into_iter()
        .map(|key| {
            let text = key.to_string();
            let files = kept
                .iter()
                .filter(|file| file.record_key == text)
                .map(|file| EntryFile::new(&file.path).name(&file.name))
                .collect();
            (key, files)
        })
        .collect())
}

pub(crate) async fn keep_by<D: Document>(
    document: &DocumentDefinition<D::Model>,
    record: &D::Model,
    key: &str,
    made_by: Option<String>,
) -> laravel::Result<KeptDocument> {
    if let Some(kept) = kept::<D>(record, key).await? {
        return Ok(kept);
    }
    let printed = print::<D>(document, record, key).await?;
    match printed.keep::<D>(record, key, 1, made_by).await {
        Ok(kept) => Ok(kept),
        Err(error) => {
            printed.discard().await;
            // Another opening made the first version meanwhile, which both then open.
            if db::is_unique_violation(&error) {
                kept::<D>(record, key).await?.ok_or(error)
            } else {
                Err(error)
            }
        }
    }
}

pub(crate) async fn remake_by<D: Document>(
    document: &DocumentDefinition<D::Model>,
    record: &D::Model,
    key: &str,
    made_by: Option<String>,
) -> laravel::Result<KeptDocument> {
    let printed = print::<D>(document, record, key).await?;
    let mut attempts = ATTEMPTS;
    loop {
        attempts -= 1;
        let newest = versions::<D>(record, key)?.max(KeptDocument::version).await?;
        let version = newest.unwrap_or(0) + 1;
        match printed.keep::<D>(record, key, version, made_by.clone()).await {
            // Another user made this version meanwhile.
            Err(error) if attempts > 0 && db::is_unique_violation(&error) => {}
            Err(error) => {
                printed.discard().await;
                return Err(error);
            }
            kept => return kept,
        }
    }
}

/// A printed file on its disk, which has no row yet.
struct Printed {
    disk: String,
    path: String,
    name: String,
    size: i64,
}

async fn print<D: Document>(
    document: &DocumentDefinition<D::Model>,
    record: &D::Model,
    key: &str,
) -> laravel::Result<Printed> {
    let made = make::<D>(document, record, key).await?;
    let disk = disk();
    // No one guesses the path, and a version never writes over another's file.
    let path = format!("documents/{}/{}.pdf", D::ID, str::ulid());
    let size = i64::try_from(made.bytes.len())?;
    storage::disk(&disk)?.put(&path, made.bytes).await?;
    Ok(Printed {
        disk,
        path,
        name: made.name,
        size,
    })
}

impl Printed {
    async fn keep<D: Document>(
        &self,
        record: &D::Model,
        key: &str,
        version: i64,
        made_by: Option<String>,
    ) -> laravel::Result<KeptDocument> {
        KeptDocument::create()
            .document(D::ID.to_owned())
            .record_type(D::Model::META.morph.to_owned())
            .record_key(key_of(record)?)
            .tenant(tenant())
            .document_key(key.to_owned())
            .version(version)
            .disk(self.disk.clone())
            .path(self.path.clone())
            .name(self.name.clone())
            .size(self.size)
            .made_by(made_by)
            .await
    }

    async fn discard(&self) {
        if let Err(error) = self.delete().await {
            laravel::report(error);
        }
    }

    async fn delete(&self) -> laravel::Result<()> {
        storage::disk(&self.disk)?.delete(&self.path).await?;
        Ok(())
    }
}

/// Emails `kept` to `recipient` with the application's own words, and keeps when it went to whom.
pub(crate) async fn send<D: Document>(
    document: &DocumentDefinition<D::Model>,
    record: &D::Model,
    kept: &KeptDocument,
    recipient: &str,
    sent_by: Option<String>,
) -> laravel::Result<()> {
    let Some(write) = &document.mail else {
        return Err(laravel::Error::msg(format!(
            "the document `{}` has no `mail_with`",
            D::ID
        )));
    };
    in_locale(document.locale_of(record), async {
        let message = write(record, kept.attachment())?;
        mail::to(recipient).queue(message).await
    })
    .await?;
    DocumentSend::create()
        .document_id(kept.id)
        .recipient(recipient.to_owned())
        .sent_by(sent_by)
        .await?;
    Ok(())
}

/// Deletes the files of `document` that are older than `before`, and returns how many.
pub(crate) async fn prune(document: &'static str, before: Timestamp) -> laravel::Result<u64> {
    let mut deleted = 0;
    loop {
        let old = KeptDocument::query()
            .filter(KeptDocument::document.eq(document))
            .filter(KeptDocument::created_at.lt(before))
            .order_by(KeptDocument::id.asc())
            .limit(100)
            .get()
            .await?;
        if old.is_empty() {
            return Ok(deleted);
        }
        for kept in old {
            kept.forget().await?;
            deleted += 1;
        }
    }
}

/// The kept documents of the request's tenant, or those made outside any.
pub(crate) fn in_tenant() -> Builder<KeptDocument> {
    KeptDocument::query().filter(KeptDocument::tenant.eq(tenant()))
}

/// The record of `M` whose key reads `key`, unless it is in the trash: a model of Laravel Rust says nothing of soft
/// deletes, whose column is `deleted_at` by the framework's own `soft_deletes` of a migration.
pub(crate) async fn record<M: Model>(key: &str) -> laravel::Result<Option<M>> {
    let Some(key) = decode::<M::Key>(key) else {
        return Ok(None);
    };
    let table = match M::META.connection {
        Some(connection) => db::table(M::META.table).connection(connection),
        None => db::table(M::META.table),
    };
    let found = table.filter(col(M::META.key.name()).eq(key));
    if M::META.columns.iter().any(|column| column.name == "deleted_at") {
        found.filter(col("deleted_at").is_null()).first().await
    } else {
        found.first().await
    }
}

/// The key of `record` as the table and a file's name hold it.
pub(crate) fn key_of<M: Model + Serialize>(record: &M) -> laravel::Result<String> {
    match serde_json::to_value(record)?[M::META.key.name()].take() {
        Value::String(key) => Ok(key),
        Value::Number(key) => Ok(key.to_string()),
        _ => Err(laravel::Error::msg(format!(
            "a `{}` record serializes no key, by which the plugin keeps its documents",
            M::META.name
        ))),
    }
}

// A number reads as JSON, and a UUID or a text as a JSON string.
fn decode<K: DeserializeOwned>(key: &str) -> Option<K> {
    serde_json::from_value(Value::String(key.to_owned()))
        .or_else(|_| serde_json::from_str(key))
        .ok()
}

fn versions<D: Document>(record: &D::Model, key: &str) -> laravel::Result<Builder<KeptDocument>> {
    of_record::<D>(in_tenant(), record, key)
}

pub(crate) fn of_record<D: Document>(
    kept: Builder<KeptDocument>,
    record: &D::Model,
    key: &str,
) -> laravel::Result<Builder<KeptDocument>> {
    Ok(kept
        .filter(KeptDocument::document.eq(D::ID))
        .filter(KeptDocument::record_type.eq(D::Model::META.morph))
        .filter(KeptDocument::record_key.eq(key_of(record)?))
        .filter(KeptDocument::document_key.eq(key)))
}

fn disk() -> String {
    laravel::config().section::<DocumentsConfig>().disk.clone()
}

fn tenant() -> String {
    match halogen::tenancy::key_as::<Value>() {
        None => String::new(),
        Some(Value::String(key)) => key,
        Some(key) => key.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_record_s_key_reads_back_as_the_type_of_its_model() {
        assert_eq!(decode::<i64>("7"), Some(7));
        assert_eq!(decode::<String>("7"), Some("7".to_owned()));
        assert_eq!(decode::<String>("inv-7"), Some("inv-7".to_owned()));
        assert_eq!(decode::<i64>("inv-7"), None);
    }
}
