use std::any::{Any, type_name};
use std::fmt;

use crate::resource::ErasedRecord;

/// The records that a [`RecordSource`](super::source::RecordSource) reads, with their type erased.
pub struct Records(Box<dyn RecordList>);

trait RecordList: Send + Sync {
    fn len(&self) -> usize;

    fn get<'a>(&'a self, resource: &'a str, index: usize) -> ErasedRecord<'a>;

    fn append(&mut self, records: Box<dyn RecordList>);

    fn truncate(&mut self, len: usize);

    fn reverse(&mut self);

    fn arranged(self: Box<Self>, order: &[usize]) -> Box<dyn RecordList>;

    fn into_owned(self: Box<Self>, resource: &str) -> Vec<ErasedRecord<'static>>;

    fn as_any(&self) -> &dyn Any;

    fn as_any_mut(&mut self) -> &mut dyn Any;

    fn into_any(self: Box<Self>) -> Box<dyn Any>;

    fn type_name(&self) -> &'static str;
}

impl<M: Send + Sync + 'static> RecordList for Vec<M> {
    fn len(&self) -> usize {
        self.len()
    }

    fn get<'a>(&'a self, resource: &'a str, index: usize) -> ErasedRecord<'a> {
        ErasedRecord::new(resource, &self[index])
    }

    fn append(&mut self, records: Box<dyn RecordList>) {
        if let Ok(records) = records.into_any().downcast::<Self>() {
            self.extend(*records);
        }
    }

    fn truncate(&mut self, len: usize) {
        self.truncate(len);
    }

    fn reverse(&mut self) {
        self.as_mut_slice().reverse();
    }

    fn arranged(self: Box<Self>, order: &[usize]) -> Box<dyn RecordList> {
        let mut records: Vec<Option<M>> = self.into_iter().map(Some).collect();
        let arranged: Self = order.iter().filter_map(|&index| records[index].take()).collect();
        Box::new(arranged)
    }

    fn into_owned(self: Box<Self>, resource: &str) -> Vec<ErasedRecord<'static>> {
        self.into_iter()
            .map(|record| ErasedRecord::owned(resource, record))
            .collect()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }

    fn into_any(self: Box<Self>) -> Box<dyn Any> {
        self
    }

    fn type_name(&self) -> &'static str {
        type_name::<M>()
    }
}

impl Records {
    pub(crate) fn new<M: Send + Sync + 'static>(records: Vec<M>) -> Self {
        Self(Box::new(records))
    }

    pub(crate) fn len(&self) -> usize {
        self.0.len()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.len() == 0
    }

    // As records of the resource at `resource`.
    pub(crate) fn iter<'a>(&'a self, resource: &'a str) -> impl ExactSizeIterator<Item = ErasedRecord<'a>> {
        (0..self.len()).map(move |index| self.get(resource, index))
    }

    pub(crate) fn get<'a>(&'a self, resource: &'a str, index: usize) -> ErasedRecord<'a> {
        self.0.get(resource, index)
    }

    // `records`, which are of the same model, after these.
    pub(crate) fn append(&mut self, records: Self) {
        self.0.append(records.0);
    }

    pub(crate) fn truncate(&mut self, len: usize) {
        self.0.truncate(len);
    }

    pub(crate) fn reverse(&mut self) {
        self.0.reverse();
    }

    // The records at the indexes of `order` alone, in its order.
    pub(crate) fn arranged(self, order: &[usize]) -> Self {
        Self(self.0.arranged(order))
    }

    // Each record, which it keeps, as a record of the resource whose slug is `resource`.
    pub(crate) fn into_owned(self, resource: &str) -> Vec<ErasedRecord<'static>> {
        self.0.into_owned(resource)
    }

    // None for those of another model.
    pub(crate) fn of_mut<M: 'static>(&mut self) -> Option<&mut [M]> {
        self.0.as_any_mut().downcast_mut::<Vec<M>>().map(Vec::as_mut_slice)
    }

    /// The records, as records of `M`.
    ///
    /// # Errors
    ///
    /// A `500` that names both types when they are records of another model.
    pub fn of<M: 'static>(&self) -> laravel::Result<&[M]> {
        self.0
            .as_any()
            .downcast_ref::<Vec<M>>()
            .map(Vec::as_slice)
            .ok_or_else(|| {
                laravel::Error::msg(format!(
                    "records of `{}` were read as records of `{}`",
                    self.0.type_name(),
                    type_name::<M>(),
                ))
            })
    }
}

impl fmt::Debug for Records {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("Records")
            .field("type_name", &self.0.type_name())
            .field("len", &self.len())
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq)]
    struct Post(u32);

    #[test]
    fn records_read_back_as_their_type_alone() {
        let mut records = Records::new(vec![Post(1), Post(2), Post(3)]);
        records.reverse();
        records.truncate(2);
        assert_eq!(records.of::<Post>().unwrap(), [Post(3), Post(2)]);
        let read: Vec<_> = records
            .iter("posts")
            .map(|record| record.downcast_ref::<Post>().unwrap().0)
            .collect();
        assert_eq!(read, [3, 2]);

        let records = records.arranged(&[1, 0]);
        assert_eq!(records.of::<Post>().unwrap(), [Post(2), Post(3)]);

        let error = records.of::<String>().unwrap_err();
        assert_eq!(error.status(), 500);
        assert!(
            error.to_string().contains("Post") && error.to_string().contains("String"),
            "{error}"
        );
    }
}
