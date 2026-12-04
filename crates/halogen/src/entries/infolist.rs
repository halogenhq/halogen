use std::any::TypeId;

use serde_json::{Map, Value};

use super::{Entry, EntryRelation, entry_states, resolve_states};
use crate::form::{IntoComponents, LayoutChild, tuples};
use crate::schema::{self, Breakpoints, Operation, Visibility};

/// A component of an `Infolist<M>`: an entry, or a layout that holds entries.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a component of an `Infolist<{M}>`",
    label = "an infolist holds entries and layouts of them, such as `TextEntry::new(Post::title)`",
    note = "an infolist shows the record and writes nothing, so it holds no fields"
)]
pub trait InfolistComponent<M>: Send + Sync + 'static {
    /// The entry's or layout's schema.
    fn to_schema(&self) -> schema::Component;

    /// Hides the component wherever `layout`, the visibility of a layout that holds it, hides that
    /// layout.
    fn hide_with(&mut self, layout: &Visibility);

    /// Gives the component's relationship entries the names and values of their relations.
    ///
    /// # Panics
    ///
    /// When `relations` miss a relationship entry's relation, which `#[halogen::resource]` reads from
    /// its path in `infolist()`, so that the panel fails to boot.
    fn bind_relations(&mut self, relations: &[EntryRelation<M>]);

    /// The entries the component shows: the entry itself, or a layout's entries.
    fn entries(&self) -> Vec<InfolistEntry<'_, M>>;
}

/// An entry of an infolist, with the key of the lazy section that loads its state, if any.
pub struct InfolistEntry<'a, M> {
    /// The key of the innermost lazy section that holds the entry. `None` when the View page
    /// receives the entry's state with the record.
    pub lazy: Option<&'a str>,
    /// The entry.
    pub entry: &'a dyn Entry<M>,
}

impl<M: 'static> InfolistComponent<M> for Box<dyn InfolistComponent<M>> {
    fn to_schema(&self) -> schema::Component {
        (**self).to_schema()
    }

    fn hide_with(&mut self, layout: &Visibility) {
        (**self).hide_with(layout);
    }

    fn bind_relations(&mut self, relations: &[EntryRelation<M>]) {
        (**self).bind_relations(relations);
    }

    fn entries(&self) -> Vec<InfolistEntry<'_, M>> {
        (**self).entries()
    }
}

impl<M: 'static> LayoutChild for dyn InfolistComponent<M> {
    fn hide_with(&mut self, layout: &Visibility) {
        InfolistComponent::hide_with(self, layout);
    }
}

/// What the View page of the model `M` shows of a record: entries, laid out in sections, grids,
/// groups, fieldsets and tabs. Without one, the View page shows the form, read-only.
///
/// ```ignore
/// Infolist::new().components((
///     TextEntry::new(Post::title),
///     Section::new("Activity").lazy().schema((TextEntry::state("comments", |post: &Post| post.comment_count()),)),
/// ))
/// ```
///
/// The page receives the states of its entries with the record, except a lazy section's, which it
/// loads once the section shows (see [`Section::lazy`](crate::form::Section::lazy)).
///
/// A relationship entry, as in `TextEntry::relationship(Post::user, User::name)`, shows a relation
/// that the page loads with the record. Its relation's name comes from its path in the `infolist()`
/// of a `#[halogen::resource]`, which builds the infolist with [`with_relations`](Self::with_relations).
pub struct Infolist<M> {
    columns: Breakpoints<u8>,
    relations: Vec<EntryRelation<M>>,
    components: Vec<Box<dyn InfolistComponent<M>>>,
}

impl<M: 'static> Infolist<M> {
    /// An infolist with no entries.
    pub fn new() -> Self {
        Self {
            columns: 2.into(),
            relations: Vec::new(),
            components: Vec::new(),
        }
    }

    /// An infolist whose relationship entries show `relations`.
    pub fn with_relations(relations: impl IntoIterator<Item = EntryRelation<M>>) -> Self {
        Self {
            relations: relations.into_iter().collect(),
            ..Self::new()
        }
    }

    /// Adds components after the ones the infolist already has. Pass a tuple of up to 32 to mix
    /// component types, or an array or `Vec` of one type.
    ///
    /// # Panics
    ///
    /// When a relationship entry's relation has no name, because the infolist isn't a
    /// `#[halogen::resource]`'s, or its `infolist()` doesn't write the relation as a path.
    pub fn components(mut self, components: impl IntoComponents<dyn InfolistComponent<M>>) -> Self {
        for mut component in components.into_components() {
            component.bind_relations(&self.relations);
            self.components.push(component);
        }
        self
    }

    /// Sets the columns that the infolist lays its components out in, as
    /// [`Form::columns`](crate::form::Form::columns) does.
    pub fn columns(mut self, columns: impl Into<Breakpoints<u8>>) -> Self {
        self.columns = columns.into().map(|columns| columns.max(1));
        self
    }

    /// The infolist's schema.
    pub fn to_schema(&self) -> schema::Infolist {
        schema::Infolist {
            columns: self.columns,
            components: self.components.iter().map(|component| component.to_schema()).collect(),
        }
    }

    /// What the View page receives with `record`: the states of the entries it shows outside lazy
    /// sections. `attributes` is the record as its model serializes it, and `record` holds the
    /// relations that the relationship entries show.
    ///
    /// # Errors
    ///
    /// When a repeatable entry holds more items than it processes, which is a `413`, or a disk
    /// can't give an image's URL.
    pub async fn entry_states(
        &self,
        record: &M,
        attributes: &Map<String, Value>,
    ) -> laravel::Result<schema::EntryStates> {
        self.states_of(None, record, attributes).await
    }

    /// The states of the entries of the lazy section whose key is `section`, which the View page
    /// loads once the section shows.
    ///
    /// # Errors
    ///
    /// As [`entry_states`](Self::entry_states).
    pub async fn lazy_entry_states(
        &self,
        section: &str,
        record: &M,
        attributes: &Map<String, Value>,
    ) -> laravel::Result<schema::EntryStates> {
        self.states_of(Some(section), record, attributes).await
    }

    /// Whether an entry shows `relation`, a relation method of the model, among those that the View
    /// page receives with the record, or with `section` when it is the key of a lazy section. The page
    /// loads the relation for them.
    pub fn shows_relation<R: 'static>(&self, _relation: R, section: Option<&str>) -> bool {
        let relation = Some(TypeId::of::<R>());
        self.components
            .iter()
            .flat_map(|component| component.entries())
            .any(|shown| shown.lazy == section && shown.entry.relation() == relation)
    }

    async fn states_of(
        &self,
        lazy: Option<&str>,
        record: &M,
        attributes: &Map<String, Value>,
    ) -> laravel::Result<schema::EntryStates> {
        let entries = self.components.iter().flat_map(|component| component.entries());
        let entries: Vec<_> = entries
            .filter(|shown| shown.lazy == lazy)
            .map(|shown| shown.entry)
            .collect();
        let mut states = entry_states(entries.iter().copied(), Operation::View, record, attributes)?;
        resolve_states(entries, &mut states).await?;
        Ok(states)
    }
}

impl<M: 'static> Default for Infolist<M> {
    fn default() -> Self {
        Self::new()
    }
}

impl<M: 'static, C: InfolistComponent<M>, const N: usize> IntoComponents<dyn InfolistComponent<M>> for [C; N] {
    fn into_components(self) -> Vec<Box<dyn InfolistComponent<M>>> {
        Vec::from(self).into_components()
    }
}

impl<M: 'static, C: InfolistComponent<M>> IntoComponents<dyn InfolistComponent<M>> for Vec<C> {
    fn into_components(self) -> Vec<Box<dyn InfolistComponent<M>>> {
        self.into_iter()
            .map(|component| Box::new(component) as Box<dyn InfolistComponent<M>>)
            .collect()
    }
}

macro_rules! tuple_components {
    ($($c:ident),+) => {
        impl<M: 'static, $($c: InfolistComponent<M>),+> IntoComponents<dyn InfolistComponent<M>> for ($($c,)+) {
            fn into_components(self) -> Vec<Box<dyn InfolistComponent<M>>> {
                #[expect(non_snake_case, reason = "the bindings reuse the type parameters' names")]
                let ($($c,)+) = self;
                vec![$(Box::new($c)),+]
            }
        }
    };
}

tuples!(tuple_components);

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::entries::TextEntry;
    use crate::entries::tests::ready;
    use crate::form::{Fieldset, Grid, Group, Section, Tab, Tabs};
    use crate::model_column::fixtures::Post;

    fn attributes() -> Map<String, Value> {
        let Value::Object(attributes) = json!({ "title": "Hello", "created_at": "2026-12-02T10:00:00Z", "views": 7 })
        else {
            unreachable!()
        };
        attributes
    }

    fn infolist() -> Infolist<Post> {
        Infolist::new().columns(3).components((
            TextEntry::new(Post::TITLE).url(|_: &Post| "/blog/hello".to_owned()),
            TextEntry::state("secret", |_: &Post| "hush").hidden_on(Operation::View),
            Grid::new().schema((TextEntry::new(Post::VIEWS),)),
            Group::new()
                .hidden_on(Operation::View)
                .schema((TextEntry::state("hidden", |_: &Post| 1),)),
            Section::new("Activity").lazy().schema((
                TextEntry::new(Post::CREATED_AT),
                Fieldset::new("Inner").schema((TextEntry::state("words", |_: &Post| 3),)),
                Section::new("Deeper")
                    .lazy()
                    .schema((TextEntry::state("deep", |_: &Post| true),)),
            )),
            Tabs::new().tab(Tab::new("More").schema((TextEntry::state("tabbed", |_: &Post| "yes"),))),
        ))
    }

    #[test]
    fn the_page_receives_the_states_it_shows_outside_lazy_sections() {
        let states = ready(infolist().entry_states(&Post, &attributes())).unwrap();
        assert_eq!(
            Value::Object(states.values),
            json!({ "title": "Hello", "views": 7, "tabbed": "yes" }),
            "hidden entries send nothing, and lazy sections' entries wait"
        );
        assert_eq!(states.urls, [("title".to_owned(), "/blog/hello".to_owned())].into());
    }

    #[test]
    fn a_lazy_section_loads_its_own_entries_but_not_a_nested_lazy_sections() {
        let infolist = infolist();
        let activity = ready(infolist.lazy_entry_states("activity", &Post, &attributes())).unwrap();
        assert_eq!(
            Value::Object(activity.values),
            json!({ "created_at": "2026-12-02T10:00:00Z", "words": 3 })
        );
        let deeper = ready(infolist.lazy_entry_states("deeper", &Post, &attributes())).unwrap();
        assert_eq!(Value::Object(deeper.values), json!({ "deep": true }));
        let missing = ready(infolist.lazy_entry_states("missing", &Post, &attributes())).unwrap();
        assert!(missing.values.is_empty());
    }

    #[test]
    fn an_infolist_serializes_its_layouts_and_entries() {
        let schema = serde_json::to_value(infolist().to_schema()).unwrap();
        assert_eq!(schema["columns"], json!({ "sm": 3 }));
        let components = &schema["components"];
        assert_eq!(
            components[0],
            json!({ "component": "TextEntry", "name": "title", "label": "Title" })
        );
        assert_eq!(components[3]["hiddenOn"], json!(["view"]));
        assert_eq!(components[3]["children"][0]["hiddenOn"], json!(["view"]));
        let activity = &components[4];
        assert_eq!(
            (&activity["component"], &activity["lazy"]),
            (&json!("Section"), &json!("activity"))
        );
        assert_eq!(activity["children"][1]["component"], json!("Fieldset"));
        assert_eq!(activity["children"][2]["lazy"], json!("deeper"));
        assert_eq!(components[5]["children"][0]["children"][0]["name"], json!("tabbed"));
    }
}
