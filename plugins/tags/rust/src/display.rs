use halogen::entries::TextEntry;
use halogen::form::TagsInput;
use halogen::table::{ByQuery, Loaded, SelectFilter, TextColumn};
use laravel::db::Builder;
use spatie_tags::{HasTags, TagQuery};

use crate::Tags;

impl<M: HasTags + Send + Sync + 'static> Tags<M> {
    /// The field that writes these tags, under `name`, whose value is their names. It takes only the tags that exist,
    /// unless its [`new_tags_for`](TagsInput::new_tags_for) lets the user create others.
    #[track_caller]
    pub fn input(self, name: &'static str) -> TagsInput<M> {
        TagsInput::related(name, self).without_new_tags()
    }

    /// A column of the names of these tags that each record carries, as badges in the reader's locale, read for a
    /// page's records at once, under `name`, which also gives its label.
    #[track_caller]
    pub fn column(&self, name: &'static str) -> TextColumn<M, Vec<String>, Loaded> {
        let tags = self.clone();
        TextColumn::loaded(
            name,
            |record: &M| *M::META.key.get(record),
            move |keys| {
                let tags = tags.clone();
                async move { tags.names(&keys, &halogen::i18n::locale()).await }
            },
        )
        .badge()
    }

    /// An entry of the names of these tags that the record carries, as badges in the reader's locale, under `name`.
    #[track_caller]
    pub fn entry(&self, name: &'static str) -> TextEntry<M, Vec<String>, Loaded> {
        let tags = self.clone();
        TextEntry::loaded(
            name,
            |record: &M| *M::META.key.get(record),
            move |keys| {
                let tags = tags.clone();
                async move { tags.names(&keys, &halogen::i18n::locale()).await }
            },
        )
        .badge()
    }

    /// A filter of the records that carry any of the chosen tags of this type, as Spatie's `with_any_tags` keeps them,
    /// under `name`, in a panel whose users are `U`s: `topics().filter::<User>("topics")`. It offers this type's tags,
    /// found as the user types and named in the reader's locale, and a tag of another type in the URL filters by
    /// nothing.
    pub fn filter<U: Send + Sync + 'static>(&self, name: &'static str) -> SelectFilter<M, ByQuery> {
        self.filter_of::<U>(name, false)
    }

    /// A filter of the records that carry every one of the chosen tags of this type, as Spatie's `with_all_tags` keeps
    /// them, under `name`, in a panel whose users are `U`s, as [`filter`](Self::filter) offers them.
    pub fn filter_matching_all<U: Send + Sync + 'static>(&self, name: &'static str) -> SelectFilter<M, ByQuery> {
        self.filter_of::<U>(name, true)
    }

    fn filter_of<U: Send + Sync + 'static>(&self, name: &'static str, all: bool) -> SelectFilter<M, ByQuery> {
        let (found, labelled) = (self.clone(), self.clone());
        SelectFilter::query(name)
            .multiple()
            .search_results_with(move |search: String| {
                let tags = found.clone();
                async move { tags.found(&search, &halogen::i18n::locale()).await }
            })
            .option_labels_with(move |keys: Vec<String>| {
                let tags = labelled.clone();
                async move { tags.labelled(&keys, &halogen::i18n::locale()).await }
            })
            .query_with(move |query: Builder<M>, _user: &U, values: &[String]| {
                let ids: Vec<i64> = values.iter().filter_map(|value| value.parse().ok()).collect();
                if all {
                    query.with_all_tags(&ids)
                } else {
                    query.with_any_tags(&ids)
                }
            })
    }
}
