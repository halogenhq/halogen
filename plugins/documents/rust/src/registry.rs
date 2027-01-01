use std::marker::PhantomData;
use std::pin::Pin;

use halogen::i18n::Label;
use laravel::time::ExactDuration;

use crate::document::{Document, DocumentDefinition};
use crate::kept::{KeptDocument, record, send};

/// What the Documents page and `halogen:prune` know of a document, whose record's type they don't.
pub(crate) trait Registered: Send + Sync {
    fn id(&self) -> &'static str;

    fn label(&self) -> &Label;

    fn retention(&self) -> Option<ExactDuration>;

    fn has_email(&self) -> bool;

    /// Emails `kept` to `recipient`, unless its record is gone.
    fn email<'a>(&'a self, kept: &'a KeptDocument, recipient: &'a str, sent_by: String) -> Sending<'a>;
}

pub(crate) type Sending<'a> = Pin<Box<dyn Future<Output = laravel::Result<bool>> + Send + 'a>>;

pub(crate) struct Entry<D: Document> {
    definition: DocumentDefinition<D::Model>,
    document: PhantomData<fn() -> D>,
}

impl<D: Document> Entry<D> {
    pub(crate) fn new(definition: DocumentDefinition<D::Model>) -> Self {
        Self {
            definition,
            document: PhantomData,
        }
    }
}

impl<D: Document> Registered for Entry<D> {
    fn id(&self) -> &'static str {
        D::ID
    }

    fn label(&self) -> &Label {
        &self.definition.label
    }

    fn retention(&self) -> Option<ExactDuration> {
        self.definition.retention
    }

    fn has_email(&self) -> bool {
        self.definition.mail.is_some()
    }

    fn email<'a>(&'a self, kept: &'a KeptDocument, recipient: &'a str, sent_by: String) -> Sending<'a> {
        Box::pin(async move {
            let Some(record) = record::<D::Model>(&kept.record_key).await? else {
                return Ok(false);
            };
            send::<D>(&self.definition, &record, kept, recipient, Some(sent_by)).await?;
            Ok(true)
        })
    }
}
