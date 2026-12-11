use std::any::{Any, TypeId};
use std::collections::BTreeMap;

use serde_json::{Map, Value};

use super::{Entry, EntryRelation, SuffixAction, entry_states, resolve_states};
use crate::ModelResource;
use crate::action::Actions;
use crate::form::{IntoComponents, LayoutChild, tuples};
use crate::schema::{self, Operation, Responsive, Visibility};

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

impl<'a, M> std::fmt::Debug for InfolistEntry<'a, M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("InfolistEntry").finish_non_exhaustive()
    }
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
/// groups, fieldsets and tabs. Without one, the View page shows each field of the form read-only.
///
/// ```ignore
/// Infolist::new().components((
///     TextEntry::new(Post::title),
///     TextEntry::new(Post::fee).money("VND").visible_for(PostPolicy::view_fee),
///     Section::new("Activity").lazy().schema((TextEntry::computed("comments", |post: &Post| post.comment_count()),)),
/// ))
/// ```
///
/// The page receives the states of its entries with the record, except a lazy section's, which it
/// loads once the section shows (see [`Section::lazy`](crate::form::Section::lazy)). An entry that
/// its `visible_for` or `visible` hides from the user or the record is left out of both the page's
/// infolist and its states (see [`InfolistAccess`]).
///
/// A relationship entry, as in `TextEntry::relationship(Post::user, User::name)`, shows a relation
/// that the page loads with the record. Its relation's name comes from its path in the `infolist()`
/// of a `#[halogen::resource]`, which builds the infolist with [`with_relations`](Self::with_relations).
pub struct Infolist<M> {
    columns: Responsive<u8>,
    relations: Vec<EntryRelation<M>>,
    components: Vec<Box<dyn InfolistComponent<M>>>,
}

impl<M> std::fmt::Debug for Infolist<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Infolist").finish_non_exhaustive()
    }
}

/// What one user may see of an infolist, on one record or on every record, as
/// [`Infolist::access`] and [`Infolist::access_on`] find it: the entries that their `visible_for`
/// and `visible` hide, and on a record, its entries' suffix actions with their states.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct InfolistAccess {
    hidden: Vec<&'static str>,
    actions: BTreeMap<&'static str, schema::EntryAction>,
}

impl InfolistAccess {
    /// Whether the page leaves out the entry named `entry`, with its value.
    pub fn is_hidden(&self, entry: &str) -> bool {
        self.hidden.contains(&entry)
    }
}

impl<M: 'static> Infolist<M> {
    /// An infolist with no entries.
    pub fn new() -> Self {
        Self {
            columns: schema::Columns::from(2).into_responsive(),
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
    pub fn columns(mut self, columns: impl Into<crate::schema::Columns>) -> Self {
        self.columns = columns.into().into_responsive();
        self
    }

    /// The infolist's schema, with every entry.
    pub fn to_schema(&self) -> schema::Infolist {
        schema::Infolist {
            columns: self.columns,
            components: self.components.iter().map(|component| component.to_schema()).collect(),
        }
    }

    /// The infolist as one user may see it, by their `access`: without the entries that it hides,
    /// and without a layout that it empties, with the suffix actions of the others.
    pub fn to_schema_for(&self, access: &InfolistAccess) -> schema::Infolist {
        let components = self.to_schema().components.into_iter().filter_map(|component| {
            let mut props = component.props;
            shown(&mut props, access).then_some(schema::Component {
                component: component.component,
                props,
            })
        });
        schema::Infolist {
            columns: self.columns,
            components: components.collect(),
        }
    }

    /// What `user`, or a guest when `user` is `None`, may see of the infolist on every record, as the
    /// pages without a record receive it: the entries that their `visible_for` hides. A `visible`
    /// closure needs a record, so this leaves its entry in.
    ///
    /// # Errors
    ///
    /// When a policy method fails, or checks another user type than the panel's.
    pub async fn access<U: Send + Sync + 'static>(&self, user: Option<&U>) -> laravel::Result<InfolistAccess> {
        let user = user.map(|user| -> &(dyn Any + Send + Sync) { user });
        let mut access = InfolistAccess::default();
        for shown in self.all_entries() {
            if !shown.entry.is_visible_for(user).await? {
                access.hidden.push(shown.entry.name());
            }
        }
        Ok(access)
    }

    /// What `user`, or a guest when `user` is `None`, may see of the infolist on `record`: the entries
    /// that their `visible_for` or `visible` hide, without the suffix actions of the others, as an
    /// action's modal, a lazy section and a guest's View page receive it.
    ///
    /// # Errors
    ///
    /// When a policy method fails, or checks another user type than the panel's.
    pub async fn access_to<U: Send + Sync + 'static>(
        &self,
        user: Option<&U>,
        record: &M,
    ) -> laravel::Result<InfolistAccess> {
        let mut access = self.access(user).await?;
        for shown in self.all_entries() {
            if !access.is_hidden(shown.entry.name()) && !shown.entry.is_visible_on(record) {
                access.hidden.push(shown.entry.name());
            }
        }
        Ok(access)
    }

    /// What `user` may see of the infolist on `record`: the entries that their `visible_for` or
    /// `visible` hide, and the suffix actions of the others, as `record` offers them to the user. An
    /// entry's [`suffix_action`](super::TextEntry::suffix_action) is the action of its name among
    /// `actions`, the places of the resource's record actions, such as its rows' and its View
    /// page's header's, whichever has it first. Its state carries `version`, the record's version
    /// token, when the action requires it, as a row's and the header's do.
    ///
    /// # Errors
    ///
    /// When a policy method or an action's `authorize` fails, and a `500` when no place of
    /// `actions` has a suffix action.
    pub async fn access_on<R: ModelResource<Model = M>>(
        &self,
        user: &R::User,
        record: &M,
        actions: &[&Actions<R>],
        version: Option<&Value>,
    ) -> laravel::Result<InfolistAccess> {
        let mut access = self.access_to(Some(user), record).await?;
        let mut places = None;
        for shown in self.all_entries() {
            let name = shown.entry.name();
            if access.is_hidden(name) {
                continue;
            }
            let action = match shown.entry.suffix_action(user, record).await? {
                Some(SuffixAction::Shown(action)) => *action,
                Some(SuffixAction::Named(action)) => {
                    if places.is_none() {
                        places = Some(resource_actions(user, record, actions, version).await?);
                    }
                    let found = places.iter().flatten().find(|(schema, _)| schema.name == action);
                    let Some((schema, state)) = found else {
                        return Err(laravel::abort_with(
                            500,
                            format!(
                                "the `{name}` entry's suffix action `{action}` isn't one of the resource's record \
                                 actions: add it to `record_actions` or `view_header_actions`"
                            ),
                        ));
                    };
                    schema::EntryAction {
                        action: schema.clone(),
                        state: state.clone(),
                    }
                }
                None => continue,
            };
            access.actions.insert(name, action);
        }
        Ok(access)
    }

    /// What the View page receives with `record`: the states of the entries it shows outside lazy
    /// sections, without those that `access` hides. `attributes` is the record as its model
    /// serializes it, and `record` holds the relations that the relationship entries show.
    ///
    /// # Errors
    ///
    /// When a repeatable entry holds more items than it processes, which is a `413`, or a disk
    /// can't give an image's URL.
    pub async fn entry_states(
        &self,
        record: &M,
        attributes: &Map<String, Value>,
        access: &InfolistAccess,
    ) -> laravel::Result<schema::EntryStates> {
        self.states_of(None, record, attributes, access).await
    }

    /// The states of the entries of the lazy section whose key is `section`, which the View page
    /// loads once the section shows, without those that `access` hides.
    ///
    /// # Errors
    ///
    /// As [`entry_states`](Self::entry_states).
    pub async fn lazy_entry_states(
        &self,
        section: &str,
        record: &M,
        attributes: &Map<String, Value>,
        access: &InfolistAccess,
    ) -> laravel::Result<schema::EntryStates> {
        self.states_of(Some(section), record, attributes, access).await
    }

    /// Whether an entry shows `relation`, a relation method of the model, among those that the View
    /// page receives with the record, or with `section` when it is the key of a lazy section. The page
    /// loads the relation for them.
    pub fn shows_relation<R: 'static>(&self, _relation: R, section: Option<&str>) -> bool {
        let relation = Some(TypeId::of::<R>());
        self.all_entries()
            .any(|shown| shown.lazy == section && shown.entry.relation() == relation)
    }

    fn all_entries(&self) -> impl Iterator<Item = InfolistEntry<'_, M>> {
        self.components.iter().flat_map(|component| component.entries())
    }

    async fn states_of(
        &self,
        lazy: Option<&str>,
        record: &M,
        attributes: &Map<String, Value>,
        access: &InfolistAccess,
    ) -> laravel::Result<schema::EntryStates> {
        let entries: Vec<_> = self
            .all_entries()
            .filter(|shown| shown.lazy == lazy && !access.is_hidden(shown.entry.name()))
            .map(|shown| shown.entry)
            .collect();
        let mut states = entry_states(entries.iter().copied(), Operation::View, record, attributes)?;
        resolve_states(entries, &mut states).await?;
        Ok(states)
    }
}

/// The record actions of `places`, by their schemas as `user` may see them, with their states on
/// `record`, which carry `version` for the actions that require it: `None` for an action that the
/// record hides from the user.
async fn resource_actions<R: ModelResource>(
    user: &R::User,
    record: &R::Model,
    places: &[&Actions<R>],
    version: Option<&Value>,
) -> laravel::Result<Vec<(schema::Action, Option<schema::RecordActionState>)>> {
    let mut found = Vec::new();
    for place in places {
        let mut states = place.states(user, record).await?;
        if let Some(version) = version {
            place.with_version(&mut states, version);
        }
        for item in place.to_schema_for(user).await? {
            for action in item.actions() {
                found.push((action.clone(), states.remove(&action.name)));
            }
        }
    }
    Ok(found)
}

/// Whether the component whose `props` these are shows by `access`: an entry that it doesn't hide,
/// given its suffix action, or a layout that keeps a component. The layout keeps only the components
/// that show. A repeatable entry's children are its items' entries, which `access` doesn't name.
fn shown(props: &mut Map<String, Value>, access: &InfolistAccess) -> bool {
    if let Some(Value::String(name)) = props.get("name") {
        if access.is_hidden(name) {
            return false;
        }
        if let Some(action) = access.actions.get(name.as_str()) {
            let action = serde_json::to_value(action).unwrap_or(Value::Null);
            props.insert("suffixAction".into(), action);
        }
        return true;
    }
    let Some(Value::Array(children)) = props.get_mut("children") else {
        return true;
    };
    let had = !children.is_empty();
    children.retain_mut(|child| child.as_object_mut().is_none_or(|props| shown(props, access)));
    !had || !children.is_empty()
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
            TextEntry::new(Post::TITLE).url_with(|_: &Post| "/blog/hello".to_owned()),
            TextEntry::computed("secret", |_: &Post| "hush").hidden_on(Operation::View),
            Grid::new().schema((TextEntry::new(Post::VIEWS),)),
            Group::new()
                .hidden_on(Operation::View)
                .schema((TextEntry::computed("hidden", |_: &Post| 1),)),
            Section::new("Activity").lazy().schema((
                TextEntry::new(Post::CREATED_AT),
                Fieldset::new("Inner").schema((TextEntry::computed("words", |_: &Post| 3),)),
                Section::new("Deeper")
                    .lazy()
                    .schema((TextEntry::computed("deep", |_: &Post| true),)),
            )),
            Tabs::new().tab(Tab::new("More").schema((TextEntry::computed("tabbed", |_: &Post| "yes"),))),
        ))
    }

    fn everything() -> InfolistAccess {
        InfolistAccess::default()
    }

    #[test]
    fn a_guest_sees_the_entries_whose_ability_takes_one() {
        struct Reader;
        fn staff(_reader: &Reader) -> bool {
            true
        }
        fn anyone(_reader: Option<&Reader>) -> bool {
            true
        }
        let infolist = Infolist::new().components((
            TextEntry::new(Post::TITLE).visible_for(anyone),
            TextEntry::new(Post::VIEWS).visible_for(staff),
        ));
        let guest = ready(infolist.access_to(None::<&Reader>, &Post)).unwrap();
        assert!(!guest.is_hidden("title") && guest.is_hidden("views"));
        let reader = ready(infolist.access_to(Some(&Reader), &Post)).unwrap();
        assert!(!reader.is_hidden("title") && !reader.is_hidden("views"));
    }

    #[test]
    fn the_page_receives_the_states_it_shows_outside_lazy_sections() {
        let states = ready(infolist().entry_states(&Post, &attributes(), &everything())).unwrap();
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
        let activity = ready(infolist.lazy_entry_states("activity", &Post, &attributes(), &everything())).unwrap();
        assert_eq!(
            Value::Object(activity.values),
            json!({ "created_at": "2026-12-02T10:00:00Z", "words": 3 })
        );
        let deeper = ready(infolist.lazy_entry_states("deeper", &Post, &attributes(), &everything())).unwrap();
        assert_eq!(Value::Object(deeper.values), json!({ "deep": true }));
        let missing = ready(infolist.lazy_entry_states("missing", &Post, &attributes(), &everything())).unwrap();
        assert!(missing.values.is_empty());
    }

    #[test]
    fn an_infolist_serializes_its_layouts_and_entries() {
        let schema = serde_json::to_value(infolist().to_schema()).unwrap();
        assert_eq!(schema["columns"], json!({ "default": 1, "md": 2, "2xl": 3 }));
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

    #[test]
    fn a_hidden_entry_leaves_the_schema_and_the_states_with_a_layout_it_empties() {
        let infolist = infolist();
        let access = InfolistAccess {
            hidden: vec!["views", "title", "tabbed"],
            ..InfolistAccess::default()
        };
        let states = ready(infolist.entry_states(&Post, &attributes(), &access)).unwrap();
        assert!(states.values.is_empty() && states.urls.is_empty());
        let schema = serde_json::to_value(infolist.to_schema_for(&access)).unwrap();
        let components = schema["components"].as_array().unwrap();
        assert_eq!(
            components
                .iter()
                .map(|component| component["component"].as_str().unwrap())
                .collect::<Vec<_>>(),
            ["TextEntry", "Group", "Section"],
            "the grid and the tabs empty out, and the group's entry stays for its page"
        );
        assert_eq!(components[0]["name"], json!("secret"));
    }
}
