use std::any::{Any, TypeId, type_name};
use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use serde_json::{Map, Value};

/// A record of a resource's model with its type erased, as the panel hands records between a
/// resource's capabilities, which read it back as their model with
/// [`downcast_ref`](Self::downcast_ref): borrowed for a call, or owned, as a relation manager's owner
/// record and a nested resource's parent record are.
///
/// It knows the resource it came from and its type, so that reading it as another model fails with
/// an error that names both.
pub struct ErasedRecord<'a> {
    record: Held<'a>,
    type_name: &'static str,
    resource: Cow<'a, str>,
    // The values of the View page's sparkline entries, which queries of their own read beside the record.
    trends: Option<Arc<Map<String, Value>>>,
    // The URLs of the peeks of the View page's relationship entries, by name.
    peeks: Option<Arc<BTreeMap<&'static str, String>>>,
    // Whether the entries show the URLs of its private files.
    private_files: bool,
    // Whether they show those of each related record that a repeatable entry repeats, by the entry's name.
    item_files: Option<Arc<BTreeMap<&'static str, Vec<bool>>>>,
}

enum Held<'a> {
    Borrowed(&'a (dyn Any + Send + Sync)),
    Owned(Box<dyn Any + Send + Sync>),
}

impl<'a> ErasedRecord<'a> {
    /// `record`, a record of the resource whose slug is `resource`.
    pub fn new<M: Any + Send + Sync>(resource: &'a str, record: &'a M) -> Self {
        Self {
            record: Held::Borrowed(record),
            type_name: type_name::<M>(),
            resource: Cow::Borrowed(resource),
            trends: None,
            peeks: None,
            private_files: true,
            item_files: None,
        }
    }

    /// `record`, a record of the resource whose slug is `resource`, which it keeps.
    pub fn owned<M: Any + Send + Sync>(resource: impl Into<String>, record: M) -> ErasedRecord<'static> {
        ErasedRecord {
            record: Held::Owned(Box::new(record)),
            type_name: type_name::<M>(),
            resource: Cow::Owned(resource.into()),
            trends: None,
            peeks: None,
            private_files: true,
            item_files: None,
        }
    }

    // What the closures of an action that runs on no record read.
    pub(crate) fn none() -> ErasedRecord<'static> {
        ErasedRecord::new("", &())
    }

    /// The slug of the resource whose record it is.
    pub fn resource(&self) -> &str {
        &self.resource
    }

    /// The record's type, as [`std::any::type_name`] spells it.
    pub fn type_name(&self) -> &'static str {
        self.type_name
    }

    pub(crate) fn model(&self) -> TypeId {
        self.as_any().type_id()
    }

    /// The record as `M`.
    ///
    /// # Errors
    ///
    /// A `500` that names the resource and the record's type when the record isn't an `M`.
    pub fn downcast_ref<M: Any>(&self) -> laravel::Result<&M> {
        self.as_any()
            .downcast_ref()
            .ok_or_else(|| mismatch(&self.resource, self.type_name, type_name::<M>()))
    }

    /// The record as `M`, to change, as [`owned`](Self::owned) holds it.
    ///
    /// # Errors
    ///
    /// A `500` that names the resource and the record's type when the record isn't an `M`, or when it
    /// is borrowed, which nothing can change.
    pub fn downcast_mut<M: Any>(&mut self) -> laravel::Result<&mut M> {
        let Self {
            record,
            type_name: held,
            resource,
            ..
        } = self;
        match record {
            Held::Owned(record) => (**record)
                .downcast_mut()
                .ok_or_else(|| mismatch(resource, held, type_name::<M>())),
            Held::Borrowed(_) => Err(laravel::Error::msg(format!(
                "the resource `{resource}` lent a record of `{held}`, which can't be changed as a `{}`",
                type_name::<M>(),
            ))),
        }
    }

    /// The record as `M`, moved out of an owned record, as [`owned`](Self::owned) holds it.
    ///
    /// # Errors
    ///
    /// A `500` that names the resource and the record's type when the record isn't an `M`, or when it
    /// is borrowed, which nothing can move out of.
    pub fn downcast<M: Any>(self) -> laravel::Result<M> {
        let Self {
            record,
            type_name: held,
            resource,
            ..
        } = self;
        match record {
            Held::Owned(record) => record
                .downcast()
                .map(|record| *record)
                .map_err(|_| mismatch(&resource, held, type_name::<M>())),
            Held::Borrowed(_) => Err(laravel::Error::msg(format!(
                "the resource `{resource}` lent a record of `{held}`, which can't be taken as an owned `{}`",
                type_name::<M>(),
            ))),
        }
    }

    // Where a declaration's closure reads the record as the model that the declaration is of.
    #[track_caller]
    pub(crate) fn typed<M: Any>(&self) -> &M {
        self.as_any()
            .downcast_ref()
            .unwrap_or_else(|| panic!("{}", mismatch(&self.resource, self.type_name, type_name::<M>())))
    }

    // Where the record is for as long as this holds it.
    pub(super) fn address(&self) -> usize {
        std::ptr::from_ref(self.as_any()).cast::<()>().addr()
    }

    pub(crate) fn with_trends(mut self, trends: Map<String, Value>) -> Self {
        self.trends = (!trends.is_empty()).then(|| Arc::new(trends));
        self
    }

    // The values of the sparkline entry `name`, or `null` where the user may not list the records that it draws.
    pub(crate) fn trend(&self, name: &str) -> Value {
        let value = self.trends.as_ref().and_then(|trends| trends.get(name));
        value.cloned().unwrap_or(Value::Null)
    }

    pub(crate) fn with_peeks(mut self, peeks: BTreeMap<&'static str, String>) -> Self {
        self.peeks = (!peeks.is_empty()).then(|| Arc::new(peeks));
        self
    }

    // The record as the entries show it to a user who may not view it.
    pub(crate) fn without_private_files(mut self) -> Self {
        self.private_files = false;
        self
    }

    pub(crate) fn shows_private_files(&self) -> bool {
        self.private_files
    }

    pub(crate) fn with_item_files(mut self, item_files: BTreeMap<&'static str, Vec<bool>>) -> Self {
        self.item_files = (!item_files.is_empty()).then(|| Arc::new(item_files));
        self
    }

    // What the related records' own policy says of each item of the entry `name`, where a resource has one.
    pub(crate) fn item_files(&self, name: &str) -> Option<&[bool]> {
        self.item_files.as_ref()?.get(name).map(Vec::as_slice)
    }

    // The URL of the peek of the entry `name`.
    pub(crate) fn peek(&self, name: &str) -> Option<&str> {
        self.peeks.as_ref()?.get(name).map(String::as_str)
    }

    // The same record, as a record of the resource whose slug is `resource`.
    pub(crate) fn of_resource<'b>(&'b self, resource: &'b str) -> ErasedRecord<'b> {
        ErasedRecord {
            record: Held::Borrowed(self.as_any()),
            type_name: self.type_name,
            resource: Cow::Borrowed(resource),
            trends: self.trends.clone(),
            peeks: self.peeks.clone(),
            private_files: self.private_files,
            item_files: self.item_files.clone(),
        }
    }

    pub(crate) fn as_any(&self) -> &(dyn Any + Send + Sync) {
        match &self.record {
            Held::Borrowed(record) => *record,
            Held::Owned(record) => &**record,
        }
    }
}

fn mismatch(resource: &str, held: &str, read_as: &str) -> laravel::Error {
    laravel::Error::msg(format!(
        "the resource `{resource}` handed over a record of `{held}`, which was read as a `{read_as}`"
    ))
}

impl fmt::Debug for ErasedRecord<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("ErasedRecord")
            .field("resource", &self.resource)
            .field("type_name", &self.type_name)
            .finish_non_exhaustive()
    }
}

/// A closure over a record that a declaration of the record's model was given.
pub struct RecordFn<T>(Arc<dyn Fn(&ErasedRecord<'_>) -> T + Send + Sync>);

impl<T> RecordFn<T> {
    pub(crate) fn new<M: Any>(call: impl Fn(&M) -> T + Send + Sync + 'static) -> Self {
        Self(Arc::new(move |record| call(record.typed())))
    }

    pub(crate) fn map<R>(self, change: impl Fn(T) -> R + Send + Sync + 'static) -> RecordFn<R>
    where
        T: 'static,
    {
        RecordFn(Arc::new(move |record| change(self.call(record))))
    }

    pub(crate) fn call(&self, record: &ErasedRecord<'_>) -> T {
        (self.0)(record)
    }
}

impl RecordFn<bool> {
    pub(crate) fn and(self, other: Self) -> Self {
        Self(Arc::new(move |record| self.call(record) && other.call(record)))
    }
}

impl<T> Clone for RecordFn<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

// By the closure, not by what it gives.
impl<T> PartialEq for RecordFn<T> {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl<T> fmt::Debug for RecordFn<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_struct("RecordFn").finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq)]
    struct Post(u32);

    #[test]
    fn a_record_reads_back_as_its_type() {
        let post = Post(1);
        let borrowed = ErasedRecord::new("posts", &post);
        assert_eq!(borrowed.downcast_ref::<Post>().unwrap(), &post);
        assert_eq!(borrowed.downcast::<Post>().unwrap_err().status(), 500);

        let owned = ErasedRecord::owned("posts", Post(2));
        assert_eq!(owned.resource(), "posts");
        assert_eq!(owned.downcast::<Post>().unwrap(), Post(2));
    }

    #[test]
    fn reading_a_record_as_another_type_names_the_resource_and_both_types() {
        let record = ErasedRecord::owned("posts", Post(1));
        let error = record.downcast_ref::<String>().unwrap_err();
        assert_eq!(error.status(), 500);
        assert_eq!(
            error.to_string(),
            format!(
                "the resource `posts` handed over a record of `{}`, which was read as a `alloc::string::String`",
                type_name::<Post>()
            )
        );
        assert!(record.downcast::<u32>().is_err());
    }
}
