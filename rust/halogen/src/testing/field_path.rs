use std::borrow::Cow;
use std::fmt;
use std::marker::PhantomData;

use laravel::model::Column;

use crate::action::InputField;
use crate::action::input::InputOf;
use crate::form::{Block, BlockList, ItemList, relation_name};
use crate::{HasRelation, ModelColumn};

/// The path of a field of `M`'s form, which a form's assertions, its option requests and its uploads
/// take: a column's or an input's key gives its own, and these constructors give the others.
///
/// ```ignore
/// FieldPath::item(Meetup::speakers, Speaker::headshot); // speakers.headshot
/// FieldPath::block(Issue::sections, IssueSection::sponsor, SponsorBlock::logo); // sections.sponsor.logo
/// FieldPath::relationship(Post::tags); // tags
/// FieldPath::related(Order::customer, Customer::email); // customer.email
/// FieldPath::related_value("photos"); // photos
/// ```
pub struct FieldPath<M> {
    path: Cow<'static, str>,
    model: PhantomData<fn() -> M>,
}

impl<M> FieldPath<M> {
    fn new(path: impl Into<Cow<'static, str>>) -> Self {
        Self {
            path: path.into(),
            model: PhantomData,
        }
    }

    /// The field of `field` in each item of the repeater on `list`: `item(Meetup::speakers,
    /// Speaker::headshot)` is `speakers.headshot`.
    pub fn item<L, I, F>(list: L, field: F) -> Self
    where
        L: ModelColumn<M>,
        L::Value: ItemList<Item = I>,
        F: ModelColumn<I>,
    {
        Self::new(format!("{}.{}", list.name(), field.name()))
    }

    /// The field of `field` in each `block` of the builder on `list`: `block(Issue::sections,
    /// IssueSection::sponsor, SponsorBlock::logo)` is `sections.sponsor.logo`.
    pub fn block<L, E, B, F>(list: L, block: Block<E, B>, field: F) -> Self
    where
        L: ModelColumn<M>,
        L::Value: BlockList<Block = E>,
        F: ModelColumn<B>,
    {
        Self::new(format!("{}.{}.{}", list.name(), block.name(), field.name()))
    }

    /// The relationship select of `relation`, such as a `#[belongs_to_many]`'s: `relationship(Post::tags)`
    /// is `tags`.
    pub fn relationship<R, Q>(relation: R) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
    {
        let _ = relation;
        Self::new(relation_name::<R>())
    }

    /// The field of `field` in the layout that edits the record of `relation`: `related(Order::customer,
    /// Customer::email)` is `customer.email`.
    pub fn related<R, Q, N, F>(relation: R, field: F) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R, Related = N>,
        F: ModelColumn<N>,
    {
        let _ = relation;
        Self::new(format!("{}.{}", relation_name::<R>(), field.name()))
    }

    /// The field that [`CustomField::related`](crate::custom::CustomField::related) declares under
    /// `name`, whose related value no column of `M` holds: `related_value("photos")` is `photos`.
    pub fn related_value(name: &'static str) -> Self {
        Self::new(name)
    }

    pub(super) fn as_str(&self) -> &str {
        &self.path
    }
}

impl<M> Clone for FieldPath<M> {
    fn clone(&self) -> Self {
        Self::new(self.path.clone())
    }
}

impl<M> fmt::Debug for FieldPath<M> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("FieldPath").field(&self.path).finish()
    }
}

impl<M> fmt::Display for FieldPath<M> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.path)
    }
}

/// A field of `M`'s form: a column of `M`, a key of an input whose keys are `M`'s, or a
/// [`FieldPath<M>`].
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a field of `{M}`'s form",
    label = "expected a column of `{M}`, a key of its input or a `FieldPath<{M}>`",
    note = "a field in a repeater's items is `FieldPath::item(Meetup::speakers, Speaker::headshot)`, in a builder's \
            blocks `FieldPath::block(Issue::sections, IssueSection::sponsor, SponsorBlock::logo)`, a relationship \
            select `FieldPath::relationship(Post::tags)`, and a related value's field \
            `FieldPath::related_value(\"photos\")`"
)]
pub trait IntoFieldPath<M> {
    /// The field's path.
    fn into_field_path(self) -> FieldPath<M>;
}

impl<M, T> IntoFieldPath<M> for Column<M, T> {
    fn into_field_path(self) -> FieldPath<M> {
        FieldPath::new(self.name())
    }
}

impl<S: InputOf<M>, T: 'static, M> IntoFieldPath<M> for InputField<S, T> {
    fn into_field_path(self) -> FieldPath<M> {
        FieldPath::new(ModelColumn::<M>::name(&self))
    }
}

impl<M> IntoFieldPath<M> for FieldPath<M> {
    fn into_field_path(self) -> FieldPath<M> {
        self
    }
}

/// The name of an entry of `M`'s infolist, which the entries' assertions take: a column's or an
/// input's key gives its own, and these constructors give the others.
///
/// ```ignore
/// EntryName::relationship(Post::user, User::name); // user__name
/// EntryName::computed("word_count"); // as `TextEntry::computed("word_count", ..)` names it
/// EntryName::related_value("photos"); // photos
/// ```
pub struct EntryName<M> {
    name: Cow<'static, str>,
    model: PhantomData<fn() -> M>,
}

impl<M> EntryName<M> {
    fn new(name: impl Into<Cow<'static, str>>) -> Self {
        Self {
            name: name.into(),
            model: PhantomData,
        }
    }

    /// The entry of `column` of the records that `relation` relates: `relationship(Post::user,
    /// User::name)` is `user__name`.
    pub fn relationship<R, Q, C>(relation: R, column: C) -> Self
    where
        R: Fn(&M) -> Q + 'static,
        M: HasRelation<R>,
        C: ModelColumn<<M as HasRelation<R>>::Related>,
    {
        let _ = relation;
        Self::new(format!("{}__{}", relation_name::<R>(), column.name()))
    }

    /// The computed entry `name`, which `TextEntry::computed("name", ..)` declared, as no column of
    /// `M` does.
    pub fn computed(name: &'static str) -> Self {
        Self::new(name)
    }

    /// The entry of the related value that the form's field `name` keeps, which
    /// `TextEntry::related` or `CustomEntry::related` declared under the field's name:
    /// `related_value("photos")` is `photos`.
    pub fn related_value(name: &'static str) -> Self {
        Self::new(name)
    }

    pub(super) fn as_str(&self) -> &str {
        &self.name
    }
}

impl<M> Clone for EntryName<M> {
    fn clone(&self) -> Self {
        Self::new(self.name.clone())
    }
}

impl<M> fmt::Debug for EntryName<M> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.debug_tuple("EntryName").field(&self.name).finish()
    }
}

/// An entry of `M`'s infolist: a column of `M`, a key of an input whose keys are `M`'s, or an
/// [`EntryName<M>`].
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't an entry of `{M}`'s infolist",
    label = "expected a column of `{M}`, a key of its input or an `EntryName<{M}>`",
    note = "a relationship's entry is `EntryName::relationship(Post::user, User::name)`, a computed one \
            `EntryName::computed(\"word_count\")`, and a related value's `EntryName::related_value(\"photos\")`"
)]
pub trait IntoEntryName<M> {
    /// The entry's name.
    fn into_entry_name(self) -> EntryName<M>;
}

impl<M, T> IntoEntryName<M> for Column<M, T> {
    fn into_entry_name(self) -> EntryName<M> {
        EntryName::new(self.name())
    }
}

impl<S: InputOf<M>, T: 'static, M> IntoEntryName<M> for InputField<S, T> {
    fn into_entry_name(self) -> EntryName<M> {
        EntryName::new(ModelColumn::<M>::name(&self))
    }
}

impl<M> IntoEntryName<M> for EntryName<M> {
    fn into_entry_name(self) -> EntryName<M> {
        self
    }
}

#[cfg(test)]
mod tests {
    use laravel::db::Json;
    use serde::{Deserialize, Serialize};
    use serde_json::Value;

    use super::*;
    use crate::action::Input;
    use crate::form::{Blocks, FormValue};

    struct Meetup;

    impl Meetup {
        const TITLE: InputField<Self, String> = InputField::new("title");
        const SPEAKERS: InputField<Self, Json<Vec<Speaker>>> = InputField::new("speakers");
        const SECTIONS: InputField<Self, Json<Vec<Section>>> = InputField::new("sections");
    }

    #[derive(Serialize, Deserialize)]
    struct Speaker {
        headshot: Option<String>,
    }

    impl Speaker {
        const HEADSHOT: InputField<Self, Option<String>> = InputField::new("headshot");
    }

    #[derive(Serialize, Deserialize)]
    #[serde(tag = "type", content = "data")]
    enum Section {
        Sponsor(Sponsor),
    }

    impl Section {
        const SPONSOR: Block<Self, Sponsor> = Block::new("sponsor", "Sponsor");
    }

    impl Blocks for Section {}

    #[derive(Serialize, Deserialize)]
    struct Sponsor {
        logo: Option<String>,
    }

    impl Sponsor {
        const LOGO: InputField<Self, Option<String>> = InputField::new("logo");
    }

    impl Input for Speaker {}

    macro_rules! form_value {
        ($($ty:ident),*) => {$(
            impl FormValue for $ty {
                type Input = Self;

                fn decode(value: Value) -> Option<Self> {
                    serde_json::from_value(value).ok()
                }

                fn encode(input: Self) -> Value {
                    serde_json::to_value(input).unwrap()
                }
            }
        )*};
    }

    form_value!(Speaker, Section);

    struct Post;

    impl Post {
        fn tags(&self) -> Vec<Tag> {
            Vec::new()
        }
    }

    impl<R> HasRelation<R> for Post {
        type Related = Tag;
    }

    struct Tag;

    impl Tag {
        const NAME: InputField<Self, String> = InputField::new("name");
    }

    struct Draft;

    impl InputOf<Post> for Draft {}

    impl Draft {
        const NOTIFY: InputField<Self, bool> = InputField::new("notify");
    }

    #[test]
    fn a_column_and_an_inputs_key_are_their_own_paths() {
        let title: FieldPath<Meetup> = Meetup::TITLE.into_field_path();
        assert_eq!(title.as_str(), "title");
        let notify: FieldPath<Post> = Draft::NOTIFY.into_field_path();
        assert_eq!(notify.as_str(), "notify");
        let notify: EntryName<Post> = Draft::NOTIFY.into_entry_name();
        assert_eq!(notify.as_str(), "notify");
    }

    #[test]
    fn an_items_field_is_under_its_list() {
        let path: FieldPath<Meetup> = FieldPath::item(Meetup::SPEAKERS, Speaker::HEADSHOT);
        assert_eq!(path.as_str(), "speakers.headshot");
        assert_eq!(path.into_field_path().as_str(), "speakers.headshot");
    }

    #[test]
    fn a_blocks_field_is_under_its_list_and_its_block() {
        let path: FieldPath<Meetup> = FieldPath::block(Meetup::SECTIONS, Section::SPONSOR, Sponsor::LOGO);
        assert_eq!(path.to_string(), "sections.sponsor.logo");
    }

    #[test]
    fn a_computed_entry_and_a_related_values_are_their_declared_names() {
        assert_eq!(EntryName::<Post>::computed("word_count").as_str(), "word_count");
        assert_eq!(EntryName::<Post>::related_value("photos").as_str(), "photos");
    }

    #[test]
    fn a_related_values_field_is_its_declared_name() {
        let path: FieldPath<Meetup> = FieldPath::related_value("photos");
        assert_eq!(path.into_field_path().as_str(), "photos");
    }

    #[test]
    fn a_relationship_is_named_after_its_relation() {
        assert_eq!(FieldPath::relationship(Post::tags).as_str(), "tags");
        assert_eq!(EntryName::relationship(Post::tags, Tag::NAME).as_str(), "tags__name");
    }
}
