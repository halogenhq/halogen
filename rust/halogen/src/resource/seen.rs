use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use serde_json::{Map, Value};

use super::decisions::ReadRecord;
use super::results::FormRecord;
use super::unseen::Unseen;
use super::{ErasedRecord, PageForm};
use crate::action::ActionBadges;
use crate::entries::InfolistAccess;
use crate::form::{FieldAccess, ViewableFiles};
use crate::schema;

mod sealed {
    pub trait Sealed {}
}

/// Who reads a record, which decides what of it they see: a [`PageReader`] or a [`ProgramReader`].
pub trait Reader: sealed::Sealed + Send + Sync + 'static {
    /// What the reader reads of a record beside its values.
    type Parts: fmt::Debug + Clone + Send + Sync;
}

/// A page of the panel, which shows a record through its form or its infolist, as the record's own access lets the
/// user see them.
#[derive(Debug)]
pub enum PageReader {}

/// The application's code, the HTTP API, the MCP server or the assistant, which read a record without what their
/// access keeps out.
#[derive(Debug)]
pub enum ProgramReader {}

impl sealed::Sealed for PageReader {}
impl sealed::Sealed for ProgramReader {}

impl Reader for PageReader {
    type Parts = PageParts;
}

impl Reader for ProgramReader {
    type Parts = ();
}

/// A record as its reader `R` sees it, which the engine returns: nothing that `R` may not see is left in its values.
#[derive(Debug, Clone)]
pub struct Seen<R: Reader> {
    read: ReadRecord,
    values: Value,
    parts: R::Parts,
}

/// What a page shows of a record beside its values.
#[derive(Debug, Clone)]
pub struct PageParts {
    key: Value,
    // The form, as the resource's or the record's own, with what the user may do with its fields. A guest's page with
    // an infolist has none.
    form: Option<(PageForm, Arc<FieldAccess>)>,
    infolist: Option<InfolistAccess>,
    lazy_sections: Vec<String>,
    entry_urls: BTreeMap<String, String>,
    header: RecordHeader,
    can_view: bool,
    files: Arc<ViewableFiles>,
}

/// The actions in a record page's header, what each is on the record, and the badges of those that run on no record.
#[derive(Debug, Clone, Default)]
pub(crate) struct RecordHeader {
    pub(crate) actions: Vec<schema::ActionItem>,
    pub(crate) states: BTreeMap<String, schema::RecordActionState>,
    pub(crate) badges: ActionBadges,
}

impl<R: Reader> Seen<R> {
    /// The record, with what the policies said of it to the reader as it was read.
    pub fn read(&self) -> &ReadRecord {
        &self.read
    }

    /// The record's values that the reader sees, by name.
    pub fn values(&self) -> &Value {
        &self.values
    }

    pub(crate) fn record(&self) -> &ErasedRecord<'static> {
        self.read.record()
    }

    pub(crate) fn into_read(self) -> ReadRecord {
        self.read
    }
}

impl Seen<PageReader> {
    pub(crate) fn set_title(&mut self, title: String) {
        if let Value::Object(values) = &mut self.values {
            values.insert(schema::RECORD_TITLE.into(), Value::String(title));
        }
    }

    /// `record` as a page shows it, through its infolist or else through its form: its own, which it locks or whose
    /// related records a policy withholds, or else the resource's, which `access` gives. The values leave without the
    /// fields that the form hides.
    pub(crate) fn page(record: FormRecord, access: Option<Arc<FieldAccess>>) -> Self {
        let FormRecord {
            model,
            key,
            mut record,
            mut entry_urls,
            header_actions,
            action_states,
            action_badges,
            can_view,
            locked_form,
            infolist,
            lazy_sections,
        } = record;
        let form = match locked_form {
            Some((form, access)) => Some((PageForm::OfRecord(form), Arc::new(access))),
            None => access.map(|access| (PageForm::Seen(Box::new(FieldAccess::clone(&access))), access)),
        };
        if let (None, Some((_, access)), Value::Object(values)) = (&infolist, &form, &mut record) {
            access.unseen().leave_out_of(values);
            access.unseen().leave_out_of_urls(&mut entry_urls);
        }
        Self {
            read: model,
            values: record,
            parts: PageParts {
                key,
                form,
                infolist,
                lazy_sections,
                entry_urls,
                header: RecordHeader {
                    actions: header_actions,
                    states: action_states,
                    badges: action_badges,
                },
                can_view,
                files: Arc::new(ViewableFiles::new(can_view, BTreeMap::new())),
            },
        }
    }

    /// The record's primary key, as the write events carry it, which names its broadcast channel.
    pub(crate) fn key(&self) -> &Value {
        &self.parts.key
    }

    /// What the user may see of the infolist on the record, when the page shows it.
    pub(crate) fn infolist(&self) -> Option<&InfolistAccess> {
        self.parts.infolist.as_ref()
    }

    /// The form of the page's schema, which a guest's page with an infolist has none of.
    pub(crate) fn form(&self) -> Option<&PageForm> {
        self.parts.form.as_ref().map(|(form, _)| form)
    }

    /// What the user may do with the fields of the page's form, when it shows one.
    pub(crate) fn access(&self) -> Option<&FieldAccess> {
        self.parts.form.as_ref().map(|(_, access)| &**access)
    }

    /// The record's own form, which it locks or whose related records a policy withholds.
    pub(crate) fn own_form(&self) -> Option<&schema::Form> {
        match &self.parts.form {
            Some((PageForm::OfRecord(form), _)) => Some(form),
            _ => None,
        }
    }

    /// Whether the policy lets the user `view` the record, which the previews of its private files require.
    pub(crate) fn can_view(&self) -> bool {
        self.parts.can_view
    }

    /// Whose private files the page's form shows.
    pub(crate) fn files(&self) -> &Arc<ViewableFiles> {
        &self.parts.files
    }

    pub(crate) fn set_files(&mut self, files: ViewableFiles) {
        self.parts.files = Arc::new(files);
    }

    /// The keys of the infolist's lazy sections, which the page loads as they show.
    pub(crate) fn lazy_sections(&self) -> &[String] {
        &self.parts.lazy_sections
    }

    /// Takes the values out, for a page that sends them.
    pub(crate) fn take_values(&mut self) -> Value {
        std::mem::take(&mut self.values)
    }

    /// Takes the URLs of the entries that link out, by name, for a page that sends them.
    pub(crate) fn take_entry_urls(&mut self) -> BTreeMap<String, String> {
        std::mem::take(&mut self.parts.entry_urls)
    }

    /// Takes the page's header out, for a page that sends it.
    pub(crate) fn take_header(&mut self) -> RecordHeader {
        std::mem::take(&mut self.parts.header)
    }
}

impl Seen<ProgramReader> {
    /// `values`, those of `read`, as a program reads them: without what `unseen`, what its access keeps out, holds.
    pub(crate) fn program(read: ReadRecord, mut values: Value, unseen: &Unseen) -> Self {
        if let Value::Object(values) = &mut values {
            unseen.leave_out_of(values);
        }
        Self {
            read,
            values,
            parts: (),
        }
    }

    pub(crate) fn into_values(self) -> Map<String, Value> {
        match self.values {
            Value::Object(values) => values,
            _ => Map::new(),
        }
    }
}
