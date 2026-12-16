use std::any::{Any, type_name};
use std::borrow::Cow;
use std::fmt;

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
        }
    }

    /// `record`, a record of the resource whose slug is `resource`, which it keeps.
    pub fn owned<M: Any + Send + Sync>(resource: impl Into<String>, record: M) -> ErasedRecord<'static> {
        ErasedRecord {
            record: Held::Owned(Box::new(record)),
            type_name: type_name::<M>(),
            resource: Cow::Owned(resource.into()),
        }
    }

    /// The slug of the resource whose record it is.
    pub fn resource(&self) -> &str {
        &self.resource
    }

    /// The record's type, as [`std::any::type_name`] spells it.
    pub fn type_name(&self) -> &'static str {
        self.type_name
    }

    /// The same record, borrowed.
    pub fn reborrow(&self) -> ErasedRecord<'_> {
        ErasedRecord {
            record: Held::Borrowed(self.as_any()),
            type_name: self.type_name,
            resource: Cow::Borrowed(&self.resource),
        }
    }

    /// The record as `M`.
    ///
    /// # Errors
    ///
    /// A `500` that names the resource and the record's type when the record isn't an `M`.
    pub fn downcast_ref<M: Any>(&self) -> laravel::Result<&M> {
        self.as_any().downcast_ref().ok_or_else(|| self.mismatch::<M>())
    }

    /// The record as `M`, moved out of an owned record, as [`owned`](Self::owned) holds it.
    ///
    /// # Errors
    ///
    /// A `500` that names the resource and the record's type when the record isn't an `M`, or when it
    /// is borrowed, which nothing can move out of.
    pub fn downcast<M: Any>(self) -> laravel::Result<M> {
        let error = self.mismatch::<M>();
        match self.record {
            Held::Owned(record) => record.downcast().map(|record| *record).map_err(|_| error),
            Held::Borrowed(_) => Err(laravel::Error::msg(format!(
                "the resource `{}` lent a record of `{}`, which can't be taken as an owned `{}`",
                self.resource,
                self.type_name,
                type_name::<M>(),
            ))),
        }
    }

    // Where the record is for as long as this holds it.
    pub(super) fn address(&self) -> usize {
        std::ptr::from_ref(self.as_any()).cast::<()>().addr()
    }

    fn as_any(&self) -> &(dyn Any + Send + Sync) {
        match &self.record {
            Held::Borrowed(record) => *record,
            Held::Owned(record) => &**record,
        }
    }

    fn mismatch<M>(&self) -> laravel::Error {
        laravel::Error::msg(format!(
            "the resource `{}` handed over a record of `{}`, which was read as a `{}`",
            self.resource,
            self.type_name,
            type_name::<M>(),
        ))
    }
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
        assert_eq!(borrowed.reborrow().downcast_ref::<Post>().unwrap(), &post);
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
