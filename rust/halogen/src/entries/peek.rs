use std::any::{TypeId, type_name};
use std::marker::PhantomData;

use super::InfolistSpec;
use crate::model_column::{HasRelation, ModelColumn};

/// The entries of the infolist of the related model `N`'s resource that a peek shows, in their order,
/// which `peek_with` chooses:
///
/// ```ignore
/// TextColumn::relationship(Comment::post, Post::title).peek_with(|peek| {
///     peek.entry(Post::title).entry(Post::status).relationship(Post::user, User::name)
/// })
/// ```
///
/// Each keeps the label, the look and the access that the infolist gives it. The panel fails to boot
/// when the infolist has no such entry.
pub struct Peek<N> {
    entries: Vec<PeekEntry>,
    model: PhantomData<fn() -> N>,
}

#[derive(Debug, Clone, Copy)]
enum PeekEntry {
    Named(&'static str),
    Relationship { relation: TypeId, column: &'static str },
}

impl<N> std::fmt::Debug for Peek<N> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Peek").field("entries", &self.entries).finish()
    }
}

impl<N: 'static> Peek<N> {
    /// Shows the entry of `column`.
    pub fn entry<C: ModelColumn<N>>(self, column: C) -> Self {
        self.named(column.name())
    }

    /// Shows the relationship entry of `column` of the records that `relation` relates, as
    /// `TextEntry::relationship(relation, column)` declares it.
    pub fn relationship<R, Q, C>(mut self, _relation: R, column: C) -> Self
    where
        R: Fn(&N) -> Q + 'static,
        N: HasRelation<R>,
        C: ModelColumn<<N as HasRelation<R>>::Related>,
    {
        self.entries.push(PeekEntry::Relationship {
            relation: TypeId::of::<R>(),
            column: column.name(),
        });
        self
    }

    /// Shows the entry named `name`, for one that no column names: a computed entry, or an aggregate
    /// such as `comments_count`.
    pub fn named(mut self, name: &'static str) -> Self {
        self.entries.push(PeekEntry::Named(name));
        self
    }
}

/// What a column or an entry of a relationship peeks at: every entry of the related resource's infolist
/// outside its lazy sections, or those that a [`Peek`] chooses.
#[derive(Debug, Clone, Default)]
pub struct PeekSpec {
    chosen: Option<Chosen>,
}

#[derive(Debug, Clone)]
struct Chosen {
    model: TypeId,
    model_name: &'static str,
    entries: Vec<PeekEntry>,
}

impl PeekSpec {
    pub(crate) fn choosing<N: 'static>(choose: impl FnOnce(Peek<N>) -> Peek<N>) -> Self {
        let peek = choose(Peek {
            entries: Vec::new(),
            model: PhantomData,
        });
        Self {
            chosen: Some(Chosen {
                model: TypeId::of::<N>(),
                model_name: type_name::<N>(),
                entries: peek.entries,
            }),
        }
    }

    /// `page`, the URL that answers the peek of a record, for the entries of `infolist` that this shows.
    pub(crate) fn url(&self, page: &str, infolist: &InfolistSpec) -> String {
        let Some(chosen) = &self.chosen else {
            return page.to_owned();
        };
        let names = chosen.entries.iter().filter_map(|entry| entry.name(infolist));
        let mut query = form_urlencoded::Serializer::new(String::new());
        for name in names {
            query.append_pair("entries[]", name);
        }
        format!("{page}?{}", query.finish())
    }

    /// What keeps this from showing a record of `model`, whose resource `resource` has `infolist`.
    pub(crate) fn problems(&self, model: TypeId, resource: &str, infolist: &InfolistSpec) -> Vec<String> {
        let Some(chosen) = &self.chosen else {
            return Vec::new();
        };
        if chosen.model != model {
            return vec![format!(
                "its `peek_with` chooses entries of `{}`, which isn't the related model: choose entries of the \
                 related model's infolist",
                chosen.model_name
            )];
        }
        if chosen.entries.is_empty() {
            return vec!["its `peek_with` chooses no entry: choose one, or take `peek()`".to_owned()];
        }
        let missing = chosen.entries.iter().filter(|entry| entry.name(infolist).is_none());
        missing
            .map(|entry| {
                let name = entry.words();
                format!("the infolist of the `{resource}` resource has no entry of `{name}`: add it there, or choose another")
            })
            .collect()
    }
}

impl PeekEntry {
    fn name(&self, infolist: &InfolistSpec) -> Option<&'static str> {
        infolist.all_entries().map(|shown| shown.entry).find_map(|entry| {
            let name = entry.base().name();
            let is_chosen = match self {
                Self::Named(chosen) => name == *chosen,
                // A relationship entry is named after its relation and its column, joined by `__`.
                Self::Relationship { relation, column } => {
                    entry.relation() == Some(*relation)
                        && name
                            .strip_suffix(column)
                            .is_some_and(|relation| relation.ends_with("__"))
                }
            };
            is_chosen.then_some(name)
        })
    }

    fn words(&self) -> &'static str {
        match self {
            Self::Named(name) => name,
            Self::Relationship { column, .. } => column,
        }
    }
}
