use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::fmt;
use std::marker::PhantomData;
use std::sync::{Arc, LazyLock, PoisonError, RwLock};

use laravel::db::{Decode, IntoExpr};
use laravel::model::Model;
use laravel::routing::RouteModel;
use serde::Serialize;
use serde_json::{Map, Value};

use super::records::Records;
use crate::form::input::to_wire;
use crate::resource::attributes::{attribute_of, attributes_of};
use crate::resource::{ErasedRecord, decode_key};
use crate::table::{Row, option_text};

/// What the engine knows of a resource's records, whatever holds them: their type, their key, the key that URLs name
/// them by, and how they read as the wire holds them.
#[derive(Clone)]
pub struct RecordFacts {
    pub(crate) record: TypeId,
    pub(crate) name: &'static str,
    pub(crate) key: &'static str,
    pub(crate) route_key: &'static str,
    pub(crate) morph: Option<&'static str>,
    read: Arc<dyn ReadsRecords>,
}

trait ReadsRecords: Send + Sync {
    fn no_records(&self) -> Records;

    fn key_text(&self, value: &Value) -> Option<String>;

    fn json(&self, record: &ErasedRecord<'_>) -> laravel::Result<Value>;

    fn attributes(
        &self,
        record: &ErasedRecord<'_>,
        names: &[&str],
        beside: Map<String, Value>,
    ) -> laravel::Result<Map<String, Value>>;

    fn attribute(&self, record: &ErasedRecord<'_>, name: &str) -> laravel::Result<Value>;

    fn copy(&self, record: &ErasedRecord<'_>) -> laravel::Result<ErasedRecord<'static>>;
}

struct Of<M>(PhantomData<fn() -> M>);

impl<M: Model + Serialize + RouteModel<Key: IntoExpr + Decode + Serialize>> ReadsRecords for Of<M> {
    fn no_records(&self) -> Records {
        Records::new(Vec::<M>::new())
    }

    fn key_text(&self, value: &Value) -> Option<String> {
        decode_key::<<M as Model>::Key>(value).map(|key| key.to_string())
    }

    fn json(&self, record: &ErasedRecord<'_>) -> laravel::Result<Value> {
        Ok(to_wire(serde_json::to_value(record.downcast_ref::<M>()?)?))
    }

    fn attributes(
        &self,
        record: &ErasedRecord<'_>,
        names: &[&str],
        beside: Map<String, Value>,
    ) -> laravel::Result<Map<String, Value>> {
        attributes_of(record.downcast_ref::<M>()?, names, beside)
    }

    fn attribute(&self, record: &ErasedRecord<'_>, name: &str) -> laravel::Result<Value> {
        attribute_of(record.downcast_ref::<M>()?, name)
    }

    fn copy(&self, record: &ErasedRecord<'_>) -> laravel::Result<ErasedRecord<'static>> {
        Ok(ErasedRecord::owned(
            record.resource(),
            record.downcast_ref::<M>()?.clone(),
        ))
    }
}

struct OfRow<R>(PhantomData<fn() -> R>);

impl<R: Row + Clone> ReadsRecords for OfRow<R> {
    fn no_records(&self) -> Records {
        Records::new(Vec::<R>::new())
    }

    fn key_text(&self, value: &Value) -> Option<String> {
        option_text(value)
    }

    fn json(&self, record: &ErasedRecord<'_>) -> laravel::Result<Value> {
        Ok(to_wire(serde_json::to_value(record.downcast_ref::<R>()?)?))
    }

    fn attributes(
        &self,
        record: &ErasedRecord<'_>,
        names: &[&str],
        beside: Map<String, Value>,
    ) -> laravel::Result<Map<String, Value>> {
        attributes_of(record.downcast_ref::<R>()?, names, beside)
    }

    fn attribute(&self, record: &ErasedRecord<'_>, name: &str) -> laravel::Result<Value> {
        attribute_of(record.downcast_ref::<R>()?, name)
    }

    fn copy(&self, record: &ErasedRecord<'_>) -> laravel::Result<ErasedRecord<'static>> {
        Ok(ErasedRecord::owned(
            record.resource(),
            record.downcast_ref::<R>()?.clone(),
        ))
    }
}

impl RecordFacts {
    /// Those of the records of the model `M`.
    pub(crate) fn model<M: Model + Serialize + RouteModel<Key: IntoExpr + Decode + Serialize>>() -> Self {
        let meta = M::META;
        Self {
            record: TypeId::of::<M>(),
            name: meta.name,
            key: meta.key.name(),
            route_key: meta.route_key,
            morph: Some(meta.morph),
            read: Arc::new(Of::<M>(PhantomData)),
        }
    }

    /// Those of the rows `R` of a record store, which URLs name by their key.
    pub(crate) fn row<R: Row + Clone>() -> Self {
        Self {
            record: TypeId::of::<R>(),
            name: R::NAME,
            key: R::KEY,
            route_key: R::KEY,
            morph: None,
            read: Arc::new(OfRow::<R>(PhantomData)),
        }
    }

    pub(crate) fn no_records(&self) -> Records {
        self.read.no_records()
    }

    // The key of `value` as a text that tells it from every other key, or `None` for a value that isn't one.
    pub(crate) fn key_text(&self, value: &Value) -> Option<String> {
        self.read.key_text(value)
    }

    // `record` as the wire holds it.
    pub(crate) fn json(&self, record: &ErasedRecord<'_>) -> laravel::Result<Value> {
        self.read.json(record)
    }

    pub(crate) fn attributes(
        &self,
        record: &ErasedRecord<'_>,
        names: &[&str],
        beside: Map<String, Value>,
    ) -> laravel::Result<Map<String, Value>> {
        self.read.attributes(record, names, beside)
    }

    pub(crate) fn attribute(&self, record: &ErasedRecord<'_>, name: &str) -> laravel::Result<Value> {
        self.read.attribute(record, name)
    }

    pub(crate) fn key_of(&self, record: &ErasedRecord<'_>) -> laravel::Result<Value> {
        self.attribute(record, self.key)
    }

    // A copy of `record` that the engine keeps.
    pub(crate) fn copy(&self, record: &ErasedRecord<'_>) -> laravel::Result<ErasedRecord<'static>> {
        self.read.copy(record)
    }

    // The text that URLs and a bulk action's selection name `record` by.
    pub(crate) fn route_key_of(&self, record: &ErasedRecord<'_>) -> laravel::Result<String> {
        self.route_key_text(&self.attribute(record, self.route_key)?)
    }

    // As `route_key_of`, of a record's attributes.
    pub(crate) fn route_key_in(&self, record: &Value) -> laravel::Result<String> {
        self.route_key_text(&record[self.route_key])
    }

    pub(crate) fn route_key_text(&self, key: &Value) -> laravel::Result<String> {
        option_text(key).ok_or_else(|| {
            let (name, route_key) = (self.name, self.route_key);
            laravel::Error::msg(format!("a `{name}` record serializes no route key `{route_key}`"))
        })
    }
}

impl fmt::Debug for RecordFacts {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RecordFacts")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

type KeptFacts = dyn Any + Send + Sync;

/// The facts that `build` gives a resource generic over its model, built once for each model `M` that the resource
/// takes and kept for the process, since a static in a generic function is one for every model. `K` is a type of the
/// resource's own, which keeps two resources over one model apart.
pub fn facts_of<K: 'static, M: 'static, F: Send + Sync + 'static>(build: impl FnOnce() -> F) -> &'static F {
    // A resource's facts derive from its declaration and its model's type alone, so they are the same in every
    // application of the process.
    static FACTS: LazyLock<RwLock<HashMap<(TypeId, TypeId), &'static KeptFacts>>> = LazyLock::new(RwLock::default);
    let key = (TypeId::of::<K>(), TypeId::of::<M>());
    let kept = FACTS.read().unwrap_or_else(PoisonError::into_inner).get(&key).copied();
    let facts = match kept {
        Some(facts) => facts,
        // Built outside the lock, since building one resource's facts may read another's. Two threads that build at
        // once keep the first.
        None => {
            let built: &'static KeptFacts = Box::leak(Box::new(build()));
            *FACTS
                .write()
                .unwrap_or_else(PoisonError::into_inner)
                .entry(key)
                .or_insert(built)
        }
    };
    facts.downcast_ref().expect("a resource's facts are of one type")
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::facts_of;

    #[test]
    fn a_resources_facts_are_built_once_for_each_model() {
        struct Resource;
        struct Other;
        static BUILT: AtomicUsize = AtomicUsize::new(0);
        let build = |facts: &'static str| {
            move || {
                BUILT.fetch_add(1, Ordering::SeqCst);
                facts
            }
        };

        let label = facts_of::<Resource, u8, _>(build("labels"));
        assert!(std::ptr::eq(label, facts_of::<Resource, u8, _>(build("again"))));
        assert_eq!(*label, "labels");
        assert_eq!(*facts_of::<Resource, u16, _>(build("topics")), "topics");
        assert_eq!(*facts_of::<Other, u8, _>(build("other")), "other");
        assert_eq!(BUILT.load(Ordering::SeqCst), 3);
    }
}
