use std::any::TypeId;
use std::marker::PhantomData;

use serde_json::Value;

use super::relation::aggregate_key;
use super::{EntryBase, EntryRelationSpec, EntrySpec, entry, entry_component, form_entry};
use crate::model_column::{HasRelation, Marker, ModelColumn, Numeric, RelationValue};
use crate::progress::{Bar, bar};
use crate::resource::ErasedRecord;
use crate::schema;
use crate::table::{Aggregated, Stored};

/// Shows the record's number as a bar that fills as it nears a maximum, beside both as text, as a
/// [`ProgressColumn`](crate::table::ProgressColumn) does: a column's value, or on the View page a
/// count or a sum of a relation's records. It takes its maximum with [`max`](Self::max),
/// [`max_value`](Self::max_value) or [`max_with`](Self::max_with), and the panel fails to boot
/// without one.
///
/// ```ignore
/// ProgressEntry::new(Meetup::reserved_seats).max(Meetup::capacity).lower_is_better()
/// ProgressEntry::count(Issue::deliveries).max_with(|issue: &Issue| issue.readers)
/// ```
pub struct ProgressEntry<M, V, S = Stored> {
    spec: ProgressEntrySpec,
    model: Marker<(M, V, S)>,
}

struct ProgressEntrySpec {
    entry: EntryBase,
    bar: Bar,
    aggregate: Option<(TypeId, RelationValue)>,
}

impl<M, V, S> std::fmt::Debug for ProgressEntry<M, V, S> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("ProgressEntry").finish_non_exhaustive()
    }
}

impl<M, V: Numeric> ProgressEntry<M, V> {
    /// A bar of `column`'s value, labelled from the column's name unless `label` sets another.
    #[track_caller]
    pub fn new<C: ModelColumn<M, Value = V>>(column: C) -> Self {
        Self::of(EntryBase::new(column.name()), None)
    }
}

impl<M> ProgressEntry<M, i64, Aggregated> {
    /// A bar of how many records `relation` relates to the record, as
    /// [`TextEntry::count`](super::TextEntry::count) counts them on the View page.
    #[track_caller]
    pub fn count<R, Q>(_relation: R) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
    {
        Self::of(EntryBase::new(""), Some((TypeId::of::<R>(), RelationValue::Count)))
    }
}

impl<M, V> ProgressEntry<M, V, Aggregated> {
    /// A bar of the sum of `column` over the records that `relation` relates to the record, as
    /// [`TextEntry::sum`](super::TextEntry::sum) adds them up on the View page.
    #[track_caller]
    pub fn sum<R, Q, C>(_relation: R, column: C) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
        C: ModelColumn<<M as HasRelation<R>>::Related>,
        C::Value: Numeric<Number = V>,
    {
        let sum = RelationValue::Sum(column.name());
        Self::of(EntryBase::new(""), Some((TypeId::of::<R>(), sum)))
    }
}

impl<M, V, S> ProgressEntry<M, V, S> {
    fn of(entry: EntryBase, aggregate: Option<(TypeId, RelationValue)>) -> Self {
        Self {
            spec: ProgressEntrySpec {
                entry,
                bar: Bar::default(),
                aggregate,
            },
            model: PhantomData,
        }
    }
}

impl EntrySpec for ProgressEntrySpec {
    fn base(&self) -> &EntryBase {
        &self.entry
    }

    fn base_mut(&mut self) -> &mut EntryBase {
        &mut self.entry
    }

    fn to_builtin(&self) -> schema::Component {
        schema::ProgressEntry {
            entry: self.entry.to_schema(),
            max_value: self.bar.fixed(self.entry.name()),
            color: self.bar.color,
            thresholds: self.bar.thresholds.clone(),
        }
        .into()
    }

    fn max_value(&self, record: &ErasedRecord<'_>, is_withheld: &dyn Fn(&str) -> bool) -> Option<Value> {
        self.bar.max_value(record, is_withheld)
    }

    fn max_column(&self) -> Option<&'static str> {
        self.bar.column()
    }

    fn bind(&mut self, relations: &[EntryRelationSpec]) {
        let Some((relation, value)) = self.aggregate else {
            return;
        };
        let Some(key) = aggregate_key(relations, relation, value) else {
            panic!(
                "an infolist can't name a progress entry of a relation: write its relation as a path, as in \
                 `ProgressEntry::count(Post::comments)`, in the `infolist()` of a `#[halogen::resource]`"
            );
        };
        self.entry.set_name(key);
    }

    fn aggregate(&self) -> Option<(TypeId, RelationValue)> {
        self.aggregate
    }
}

entry!([V, S] ProgressEntry<M, V, S>);
bar!([V, S] ProgressEntry<M, V, S>, entry);
entry_component!([V, S] ProgressEntry<M, V, S>);
form_entry!([V] ProgressEntry<M, V, Stored>);

#[cfg(test)]
mod tests {
    use serde_json::{Map, json};

    use super::*;
    use crate::entries::{Infolist, TextEntry};
    use crate::form::{Form, TextInput};
    use crate::ready::ready;
    use crate::schema::{MAX_VALUES, Operation};

    #[derive(serde::Serialize)]
    struct Meetup {
        reserved_seats: i32,
        capacity: i32,
    }

    struct Seats(&'static str);

    impl ModelColumn<Meetup> for Seats {
        type Value = i32;

        fn name(&self) -> &'static str {
            self.0
        }
    }

    struct Reader {
        is_staff: bool,
    }

    fn staff(reader: &Reader) -> bool {
        reader.is_staff
    }

    const MEETUP: Meetup = Meetup {
        reserved_seats: 6,
        capacity: 80,
    };

    fn attributes() -> Map<String, Value> {
        Map::from_iter([
            ("reserved_seats".to_owned(), json!(6)),
            ("capacity".to_owned(), json!(80)),
        ])
    }

    fn seats() -> ProgressEntry<Meetup, i32> {
        ProgressEntry::new(Seats("reserved_seats")).max(Seats("capacity"))
    }

    #[test]
    fn an_infolist_keeps_the_maximum_of_an_entry_that_the_user_may_not_see() {
        let infolist = Infolist::new().components((seats(), TextEntry::new(Seats("capacity")).visible_for(staff)));
        let record = ErasedRecord::new("meetups", &MEETUP);
        let states = |is_staff| {
            let access = ready(infolist.spec.access_to(Some(&Reader { is_staff }), &record)).unwrap();
            Value::Object(
                ready(infolist.spec.entry_states(&record, &attributes(), &access))
                    .unwrap()
                    .values,
            )
        };
        assert_eq!(
            states(true),
            json!({ "reserved_seats": 6, "capacity": 80, "$maxValues": { "reserved_seats": 80 } })
        );
        assert_eq!(states(false), json!({ "reserved_seats": 6 }));
    }

    #[test]
    fn an_infolist_sends_the_currency_of_a_records_own_amount() {
        let infolist = Infolist::new().components((
            TextEntry::new(Seats("capacity")).money_with(|_: &Meetup| "jpy".to_owned()),
            TextEntry::new(Seats("reserved_seats")).money_with(|_: &Meetup| None::<String>),
        ));
        let record = ErasedRecord::new("meetups", &MEETUP);
        let access = ready(infolist.spec.access_to(Some(&Reader { is_staff: true }), &record)).unwrap();
        let states = ready(infolist.spec.entry_states(&record, &attributes(), &access)).unwrap();
        assert_eq!(states.values["$currencies"], json!({ "capacity": "JPY" }));
    }

    #[test]
    fn a_form_keeps_the_maximum_of_a_field_that_the_user_may_not_see() {
        let form = Form::<Meetup>::new().components((TextInput::new(Seats("capacity")).visible_for(staff), seats()));
        let record = ErasedRecord::new("meetups", &MEETUP);
        let shown = |is_staff| {
            let access = ready(form.spec.access(&Reader { is_staff })).unwrap();
            let attributes = attributes();
            let states = form
                .spec
                .entry_states(Operation::Edit, &record, &attributes, &access, true);
            let mut shown = ready(states).unwrap().values;
            access.unseen().leave_out_of(&mut shown);
            shown[MAX_VALUES].clone()
        };
        assert_eq!(shown(true), json!({ "reserved_seats": 80 }));
        assert_eq!(shown(false), json!({}));
    }
}
