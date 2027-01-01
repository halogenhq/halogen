//! Assertions over the files that the plugin keeps, for the application's tests. Without a browser, print with
//! [`FakeDriver`](spatie_pdf::testing::FakeDriver).

use crate::kept::of_record;
use crate::{Document, DocumentSend, KeptDocument};

/// Asserts that the plugin keeps `record`'s document `D` under `key`, "" for a document without keys, and that its file
/// is on its disk. Returns the newest version, of whichever tenant: a test is in none.
///
/// # Panics
///
/// When there is none, or the database or the disk fails.
pub async fn assert_document_kept<D: Document>(record: &D::Model, key: &str) -> KeptDocument {
    let newest = of_record::<D>(KeptDocument::query(), record, key)
        .expect("the record has no key")
        .order_by(KeptDocument::id.desc())
        .first()
        .await
        .expect("the kept documents can't be read")
        .unwrap_or_else(|| panic!("the record has no kept `{}`", D::ID));
    let contents = newest.contents().await.expect("the kept file can't be read");
    assert!(!contents.is_empty(), "the kept `{}` is an empty file", D::ID);
    newest
}

/// Asserts that the newest version of `record`'s document `D` under `key` went to the address `to`. Returns the email's
/// row.
///
/// # Panics
///
/// When it went to none such, or as [`assert_document_kept`] does.
pub async fn assert_document_sent<D: Document>(record: &D::Model, key: &str, to: &str) -> DocumentSend {
    let newest = assert_document_kept::<D>(record, key).await;
    DocumentSend::query()
        .filter(DocumentSend::document_id.eq(newest.id))
        .filter(DocumentSend::recipient.eq(to))
        .order_by(DocumentSend::id.desc())
        .first()
        .await
        .expect("the sent documents can't be read")
        .unwrap_or_else(|| panic!("the newest `{}` of the record didn't go to `{to}`", D::ID))
}
