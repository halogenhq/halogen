use std::any::{TypeId, type_name};
use std::fmt;

use laravel::db::Builder;
use laravel::model::{IntoKeys, JoinItem, ManyToMany, Model};
use serde_json::{Map, Value};

use super::finders::finds_every_key;
use super::related_values::{RelatedFiles, RelatedValue, RelatedWrite, Taken};
use super::writer::Writer;
use super::writes::EditForm;
use crate::events::FieldChange;
use crate::form::ItemKeys;
use crate::form::field::JoinRowValues;
use crate::form::fields::relation::{RelatedKeys, invalid_choice};
use crate::form::input::FormInput;
use crate::form::spec::FormSpec;
use crate::resource::writes::linked_change;
use crate::resource::{BoxFuture, ErasedRecord, parse_key};

/// A `#[belongs_to_many]` field of a resource's form, which links the record to the related records
/// that it chooses.
pub struct LinkFact {
    name: &'static str,
    link: Box<dyn Link>,
}

impl LinkFact {
    /// The field `name`, which links through `relation`, whose related records `query` reads.
    pub fn new<M, N, J>(name: &'static str, relation: fn(&M) -> ManyToMany<M, N, J>, query: fn() -> Builder<N>) -> Self
    where
        M: Model,
        N: Model,
        J: JoinItem<N>,
        Vec<N::Key>: IntoKeys<N, J::Values>,
        Vec<(N::Key, J::Values)>: IntoKeys<N, J::Values>,
    {
        Self {
            name,
            link: Box::new(LinkOf { relation, query }),
        }
    }

    /// Why the field of `form` that writes the link can't write its `pivot_data`, for `owner`'s boot check.
    pub(crate) fn pivot_problem(&self, owner: &str, form: &FormSpec) -> Option<String> {
        let name = self.name;
        let pivot = form.fields().find(|field| field.name() == name)?.pivot_data()?;
        if self.link.takes(pivot) {
            return None;
        }
        let given = short_name(pivot.row);
        Some(match self.link.join_row() {
            None => format!(
                "{owner}'s field `{name}` writes the join row `{given}` with `pivot_data`, and the `{name}` relation has \
                 none: declare the relation as `BelongsToMany<_, {given}>`, or remove `pivot_data`"
            ),
            Some(row) => format!(
                "{owner}'s field `{name}` writes the join row `{given}` with `pivot_data`, and the `{name}` relation's \
                 is `{}`: give it `joined!({} {{ .. }})`",
                short_name(row),
                short_name(row)
            ),
        })
    }
}

fn short_name(name: &str) -> &str {
    name.rsplit("::").next().unwrap_or(name)
}

// The keys of the records that the field links, as text in their order. The records that a save links must exist, so
// that a bad key is the field's error rather than a foreign key's violation.
impl RelatedValue for LinkFact {
    fn name(&self) -> &'static str {
        self.name
    }

    fn load<'a>(
        &'a self,
        edit: &'a EditForm<'a>,
        record: &'a ErasedRecord<'a>,
        _: bool,
    ) -> BoxFuture<'a, Option<Value>> {
        Box::pin(async move {
            if !edit.form.fields().any(|field| field.name() == self.name) {
                return Ok(None);
            }
            let keys = self.link.linked(record).await?;
            Ok(Some(Value::Array(keys.into_iter().map(Value::String).collect())))
        })
    }

    fn moves_version(&self) -> bool {
        true
    }

    fn check<'a>(
        &'a self,
        form: &'a FormSpec,
        writer: &'a dyn Writer,
        input: &'a FormInput,
        _: Option<&'a ErasedRecord<'a>>,
        stored: Option<&'a Map<String, Value>>,
        _: &'a RelatedFiles,
    ) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            if writer.has_related(self.name) {
                return Ok(());
            }
            let keys = input.attached(self.name, stored).unwrap_or_default();
            if self.link.finds_every_key(&keys).await? {
                Ok(())
            } else {
                Err(invalid_choice(form, self.name, &crate::form::Wording::current().await))
            }
        })
    }

    fn take(&self, _: &EditForm<'_>, form: &mut FormInput, _: &ItemKeys) -> Option<Taken> {
        form.take::<RelatedKeys>(self.name).map(|keys| Box::new(keys) as Taken)
    }

    fn write<'a>(&'a self, write: RelatedWrite<'a>, taken: Taken) -> BoxFuture<'a, Option<FieldChange>> {
        Box::pin(async move {
            let keys = *taken
                .downcast::<Vec<String>>()
                .map_err(|_| laravel::Error::msg("a link takes the keys of its records"))?;
            let pivot = write
                .edit
                .form
                .fields()
                .find(|field| field.name() == self.name)
                .and_then(|field| field.pivot_data());
            self.link
                .sync(self.name, write.record, keys, pivot, write.created)
                .await
        })
    }
}

impl fmt::Debug for LinkFact {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("LinkFact")
            .field("name", &self.name)
            .finish_non_exhaustive()
    }
}

trait Link: Send + Sync {
    fn linked<'a>(&'a self, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, Vec<String>>;

    fn sync<'a>(
        &'a self,
        name: &'a str,
        record: &'a ErasedRecord<'a>,
        keys: Vec<String>,
        pivot: Option<&'a JoinRowValues>,
        created: bool,
    ) -> BoxFuture<'a, Option<FieldChange>>;

    fn finds_every_key<'a>(&'a self, keys: &'a [String]) -> BoxFuture<'a, bool>;

    // Whether `pivot` holds the values of the relation's join row.
    fn takes(&self, pivot: &JoinRowValues) -> bool;

    // The type of the relation's join row, if it has one.
    fn join_row(&self) -> Option<&'static str>;
}

struct LinkOf<M: Model, N: Model, J> {
    relation: fn(&M) -> ManyToMany<M, N, J>,
    query: fn() -> Builder<N>,
}

impl<M, N, J> Link for LinkOf<M, N, J>
where
    M: Model,
    N: Model,
    J: JoinItem<N>,
    Vec<N::Key>: IntoKeys<N, J::Values>,
    Vec<(N::Key, J::Values)>: IntoKeys<N, J::Values>,
{
    fn linked<'a>(&'a self, record: &'a ErasedRecord<'a>) -> BoxFuture<'a, Vec<String>> {
        Box::pin(async move {
            let key = N::META.key;
            let keys = (self.relation)(record.downcast_ref()?)
                .query()
                .order_by(key)
                .pluck(key)
                .await?;
            Ok(keys.iter().map(ToString::to_string).collect())
        })
    }

    fn sync<'a>(
        &'a self,
        name: &'a str,
        record: &'a ErasedRecord<'a>,
        keys: Vec<String>,
        pivot: Option<&'a JoinRowValues>,
        created: bool,
    ) -> BoxFuture<'a, Option<FieldChange>> {
        Box::pin(async move {
            let record = record.downcast_ref()?;
            let before = if created {
                None
            } else {
                let keys = (self.relation)(record).query().pluck(N::META.key).await?;
                Some(keys.iter().map(ToString::to_string).collect())
            };
            let keys = keys
                .iter()
                .map(|key| parse_key::<N::Key>(key))
                .collect::<laravel::Result<Vec<_>>>()?;
            let synced = match pivot {
                None => (self.relation)(record).sync(keys).await?,
                Some(pivot) => {
                    let values = pivot.values.downcast_ref::<J::Values>().ok_or_else(|| {
                        laravel::Error::msg(format!(
                            "the `{name}` field's `pivot_data` isn't its relation's join row"
                        ))
                    })?;
                    let rows: Vec<_> = keys.into_iter().map(|key| (key, values.clone())).collect();
                    (self.relation)(record).sync(rows).await?
                }
            };
            Ok(linked_change(name, before, &synced))
        })
    }

    fn finds_every_key<'a>(&'a self, keys: &'a [String]) -> BoxFuture<'a, bool> {
        Box::pin(finds_every_key((self.query)(), keys))
    }

    fn takes(&self, pivot: &JoinRowValues) -> bool {
        pivot.values.is::<J::Values>()
    }

    fn join_row(&self) -> Option<&'static str> {
        (TypeId::of::<J>() != TypeId::of::<()>()).then(type_name::<J>)
    }
}

#[cfg(test)]
#[expect(
    dead_code,
    reason = "the join rows' column constants, whose columns the tests write and never query"
)]
mod tests {
    use laravel::model::{BelongsToMany, join_row, joined, model};

    use super::*;
    use crate::form::{Form, Select};

    #[model]
    pub(in crate::resource) struct Label {
        pub id: i64,
        pub name: String,
    }

    /// An issue's label, pinned to the top of its list or not.
    #[join_row(table = "issue_label")]
    pub(in crate::resource) struct Pinned {
        pub pinned: bool,
    }

    #[join_row(table = "issue_label")]
    pub(in crate::resource) struct Ordered {
        pub position: i64,
    }

    #[model]
    pub(in crate::resource) struct Issue {
        pub id: i64,

        #[belongs_to_many]
        pub labels: BelongsToMany<Label, Pinned>,
        #[belongs_to_many(table = "issue_label")]
        pub plain_labels: BelongsToMany<Label>,
    }

    fn form(select: Select<Issue, RelatedKeys, Label>) -> FormSpec {
        Form::new().components((select,)).into()
    }

    #[test]
    fn a_selects_join_row_values_are_its_relations() {
        let labels = LinkFact::new("labels", Issue::labels, Label::query);
        let pinned = Select::belongs_to_many(Issue::labels, Label::name).pivot_data(joined!(Pinned { pinned: true }));
        assert_eq!(labels.pivot_problem("Issues", &form(pinned)), None);
        assert_eq!(
            labels.pivot_problem("Issues", &form(Select::belongs_to_many(Issue::labels, Label::name))),
            None,
            "a select without join-row values syncs the keys alone"
        );
        let ordered = Select::belongs_to_many(Issue::labels, Label::name).pivot_data(joined!(Ordered { position: 1 }));
        assert_eq!(
            labels.pivot_problem("Issues", &form(ordered)).as_deref(),
            Some(
                "Issues's field `labels` writes the join row `Ordered` with `pivot_data`, and the `labels` relation's \
                 is `Pinned`: give it `joined!(Pinned { .. })`"
            )
        );
    }

    #[test]
    fn a_relation_without_a_join_row_takes_no_join_row_values() {
        let plain = LinkFact::new("plain_labels", Issue::plain_labels, Label::query);
        let pinned =
            Select::belongs_to_many(Issue::plain_labels, Label::name).pivot_data(joined!(Pinned { pinned: true }));
        assert_eq!(
            plain.pivot_problem("Issues", &form(pinned)).as_deref(),
            Some(
                "Issues's field `plain_labels` writes the join row `Pinned` with `pivot_data`, and the `plain_labels` \
                 relation has none: declare the relation as `BelongsToMany<_, Pinned>`, or remove `pivot_data`"
            )
        );
    }
}
