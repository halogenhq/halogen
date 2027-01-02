use super::wizard::StepSpec;
use super::{
    Layout, LayoutChild, LayoutChildSpec, Shown, bind_children, children_actions, children_entries, children_fields,
    children_restrictions, children_schema, children_steps, children_visibilities, hide_children, infolist_entries,
    infolist_layouts, infolist_schema, infolist_schema_for, lock_children, visibility,
};
use crate::action::form_action::FormActionEntry;
use crate::entries::{
    EntryRelationSpec, EntrySpec, InfolistAccess, InfolistComponent, InfolistComponentSpec, InfolistEntry,
    InfolistLayout,
};
use crate::form::{
    Field, FieldAccess, FormComponent, FormComponentSpec, IntoComponents, Lock, Restriction, relation_name,
};
use crate::i18n::Label;
use crate::model_column::HasRelation;
use crate::schema::{self, Color, ColumnSpan, Icon, Responsive, Visibility, names};

/// Tabs that show one tab's components at a time. The page keeps the open tab in the `tab` query
/// string, by its label's key, the label in kebab case by the contract's naming rule, and marks each
/// tab that holds a field with an error, so that a failed save shows where its errors are.
///
/// ```ignore
/// Tabs::new()
///     .tab(Tab::new("Details").icon(Icon::Info).schema([TextInput::new(Post::title)]))
///     .tab(Tab::new("SEO").schema([TextInput::new(Post::slug)]))
/// ```
///
/// It holds its tabs' components as boxed `C`s: [`dyn FormComponent<M>`](crate::form::FormComponent) in a
/// `Form<M>`, and [`dyn InfolistComponent<M>`](crate::entries::InfolistComponent) in an `Infolist<M>`, which Rust
/// infers from where the tabs are.
pub struct Tabs<C: LayoutChild + ?Sized> {
    spec: TabsSpec<C::Spec>,
}

pub(super) struct TabsSpec<C: LayoutChildSpec + ?Sized> {
    vertical: bool,
    active_tab: Option<usize>,
    contained: bool,
    persist_tab: bool,
    column_span: Responsive<ColumnSpan>,
    column_start: Responsive<u8>,
    column_order: Responsive<i16>,
    inline_label: bool,
    shown: Shown,
    tabs: Vec<TabSpec<C>>,
}

impl<C: LayoutChild + ?Sized> std::fmt::Debug for Tabs<C> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Tabs")
            .field("vertical", &self.spec.vertical)
            .field("active_tab", &self.spec.active_tab)
            .field("contained", &self.spec.contained)
            .field("persist_tab", &self.spec.persist_tab)
            .field("inline_label", &self.spec.inline_label)
            .finish_non_exhaustive()
    }
}

impl<C: LayoutChild + ?Sized> Tabs<C> {
    /// A set of tabs with no tabs.
    pub fn new() -> Self {
        Self {
            spec: TabsSpec {
                vertical: false,
                active_tab: None,
                contained: true,
                persist_tab: false,
                column_span: Responsive::default(),
                column_start: Responsive::default(),
                column_order: Responsive::default(),
                inline_label: false,
                shown: Shown::default(),
                tabs: Vec::new(),
            },
        }
    }

    /// Lists the tabs beside their components rather than above them, from the window's `md`
    /// breakpoint up. Below it, they read across in a strip that scrolls.
    pub fn vertical(mut self) -> Self {
        self.spec.vertical = true;
        self
    }

    /// Opens the tab at `position`, counted from one, when the URL names none, as in
    /// `active_tab(2)` for the second. It opens the first otherwise, and when no tab is at
    /// `position` or the user may not see it.
    pub fn active_tab(mut self, position: usize) -> Self {
        self.spec.active_tab = Some(position);
        self
    }

    /// Leaves out the box around the tabs and their content, for tabs that a section or a card
    /// already holds.
    pub fn without_container(mut self) -> Self {
        self.spec.contained = false;
        self
    }

    /// Has the browser remember the tab that the user opened, which opens on their next visit
    /// when the URL names none.
    pub fn persist_tab(mut self) -> Self {
        self.spec.persist_tab = true;
        self
    }

    /// Sets how many of its parent's grid columns the tabs spans: a number at every
    /// container size, or [`Responsive`] of numbers or `ColumnSpan`s.
    pub fn column_span(mut self, span: impl Into<Responsive<ColumnSpan>>) -> Self {
        self.spec.column_span = span.into();
        self
    }

    /// Spans every column of its parent's grid, on every screen.
    pub fn column_span_full(mut self) -> Self {
        self.spec.column_span = Responsive::all(ColumnSpan::Full);
        self
    }

    /// Puts the labels of the fields inside beside their inputs rather than above them, from the
    /// `sm` container size up, as each field's own `inline_label` does.
    pub fn inline_label(mut self) -> Self {
        self.spec.inline_label = true;
        self
    }

    /// Starts the tabs at a column of its parent's grid: a number at every container size,
    /// or [`Responsive`] of them.
    pub fn column_start(mut self, start: impl Into<Responsive<u8>>) -> Self {
        self.spec.column_start = start.into().map(|n| n.max(1));
        self
    }

    /// Places it in its grid's order at every size, before the components without one below zero and
    /// after them above it, or at each size of a [`Responsive`](crate::schema::Responsive), as in
    /// `column_order(Responsive::new(-1).from(ContainerSize::Xl2, 0))`.
    pub fn column_order(mut self, order: impl Into<Responsive<i16>>) -> Self {
        self.spec.column_order = order.into();
        self
    }
}

impl<C: LayoutChild + ?Sized> Tabs<C> {
    /// Adds a tab after the ones the tabs already have.
    pub fn tab(mut self, mut tab: Tab<C>) -> Self {
        tab.spec.hide_children(&self.spec.shown.visibility);
        tab.spec.lock_children(&self.spec.shown.lock);
        self.spec.tabs.push(tab.spec);
        self
    }
}

impl<C: LayoutChildSpec + ?Sized> Layout for TabsSpec<C> {
    fn shown(&mut self) -> &mut Shown {
        &mut self.shown
    }

    fn hide_children(&mut self, layout: &Visibility) {
        for tab in &mut self.tabs {
            tab.hide_children(layout);
        }
    }

    fn lock_children(&mut self, layout: &Lock) {
        for tab in &mut self.tabs {
            tab.lock_children(layout);
        }
    }
}

visibility!(Tabs, "tabs", infolist);

impl<C: LayoutChildSpec + ?Sized> TabsSpec<C> {
    fn with_children(&self, tabs: Vec<(usize, schema::Tab)>) -> schema::Component {
        let active = self.active_tab.and_then(|position| {
            tabs.iter()
                .find(|(index, _)| index + 1 == position)
                .map(|(_, tab)| tab.key.clone())
        });
        schema::Tabs {
            vertical: self.vertical,
            active_tab: active,
            contained: self.contained,
            persist_tab: self.persist_tab,
            column_span: self.column_span,
            column_start: self.column_start,
            column_order: self.column_order,
            visibility: self.shown.visibility.clone(),
            inline_label: self.inline_label,
            children: tabs.into_iter().map(|(_, tab)| tab.into()).collect(),
        }
        .into()
    }
}

impl<C: LayoutChild + ?Sized> Default for Tabs<C> {
    fn default() -> Self {
        Self::new()
    }
}

/// One tab of [`Tabs`], whose components are laid out in the form's columns unless it sets its own.
pub struct Tab<C: LayoutChild + ?Sized> {
    spec: TabSpec<C::Spec>,
}

pub(super) struct TabSpec<C: LayoutChildSpec + ?Sized> {
    label: Label,
    // The label in `en`, which keys it in the query string.
    name: String,
    icon: Option<Icon>,
    badge: Option<Label>,
    badge_count: Option<&'static str>,
    badge_color: Option<Color>,
    columns: Responsive<u8>,
    shown: Shown,
    components: Vec<Box<C>>,
}

impl<C: LayoutChild + ?Sized> std::fmt::Debug for Tab<C> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Tab")
            .field("label", &self.spec.label)
            .field("badge", &self.spec.badge)
            .field("badge_count", &self.spec.badge_count)
            .finish_non_exhaustive()
    }
}

impl<C: LayoutChild + ?Sized> Tab<C> {
    /// A tab labelled `label`, which reads in the request's locale. Its key
    /// in the `tab` query string is the label in `en` in kebab case, as `Search engines` is
    /// `search-engines`.
    pub fn new(label: impl Into<Label>) -> Self {
        let label = label.into();
        Self {
            spec: TabSpec {
                name: label.english(),
                label,
                icon: None,
                badge: None,
                badge_count: None,
                badge_color: None,
                columns: Responsive::default(),
                shown: Shown::default(),
                components: Vec::new(),
            },
        }
    }

    /// Shows `icon` before the label.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.spec.icon = Some(icon);
        self
    }

    /// Shows `badge`, after the label, such as "New".
    pub fn badge(mut self, badge: impl Into<Label>) -> Self {
        self.spec.badge = Some(badge.into());
        self
    }

    /// Colors the badge. It is gray unless set.
    pub fn badge_color(mut self, color: Color) -> Self {
        self.spec.badge_color = Some(color);
        self
    }

    /// Lays the tab's components out in columns of its own: a number, of which the container
    /// shows as many as keep 14rem each, or [`Responsive`] of them, each at least one. Each component
    /// then spans one column unless it sets its `column_span`.
    pub fn columns(mut self, columns: impl Into<crate::schema::Columns>) -> Self {
        self.spec.columns = columns.into().into_responsive();
        self
    }
}

impl<C: LayoutChild + ?Sized> Tab<C> {
    /// Adds components after the ones the tab already has, as [`Form::components`](crate::form::Form::components) does.
    pub fn schema(mut self, components: impl IntoComponents<C>) -> Self {
        let mut components = components.into_components();
        self.spec.shown.cover(&mut components);
        self.spec.components.extend(components);
        self
    }
}

impl<C: LayoutChildSpec + ?Sized> Layout for TabSpec<C> {
    fn shown(&mut self) -> &mut Shown {
        &mut self.shown
    }

    fn hide_children(&mut self, layout: &Visibility) {
        hide_children(&mut self.components, layout);
    }

    fn lock_children(&mut self, layout: &Lock) {
        lock_children(&mut self.components, layout);
    }
}

visibility!(Tab, "tab", infolist);

impl<M: 'static> Tab<dyn FormComponent<M>> {
    /// Shows after the label how many items the relationship field of `relation` holds, as the
    /// user picks them, such as a writer's beats.
    pub fn badge_count<Rel, Q>(mut self, _relation: Rel) -> Self
    where
        Rel: Fn(&M) -> Q + 'static,
        M: HasRelation<Rel>,
    {
        self.spec.badge_count = Some(relation_name::<Rel>());
        self
    }
}

impl<C: LayoutChildSpec + ?Sized> TabSpec<C> {
    fn with_children(&self, children: Vec<schema::Component>) -> schema::Tab {
        schema::Tab {
            key: names::kebab(&self.name),
            label: self.label.text(),
            icon: self.icon,
            badge: self.badge.as_ref().map(Label::text),
            badge_count: self.badge_count.map(Into::into),
            badge_color: self.badge_color,
            columns: self.columns,
            visibility: self.shown.visibility.clone(),
            children,
        }
    }
}

impl TabSpec<dyn FormComponentSpec> {
    fn restrictions(&self) -> Vec<Restriction<'_>> {
        let own = self
            .shown
            .restriction(children_fields(&self.components), children_entries(&self.components));
        own.into_iter().chain(children_restrictions(&self.components)).collect()
    }

    fn to_schema_for(&self, access: &FieldAccess) -> Option<schema::Tab> {
        if self.shown.is_denied(access) {
            return None;
        }
        children_schema(&self.components, access).map(|children| self.with_children(children))
    }
}

impl<M: 'static> FormComponent<M> for Tabs<dyn FormComponent<M>> {
    fn into_spec(self: Box<Self>) -> Box<dyn FormComponentSpec> {
        Box::new(self.spec)
    }
}

impl FormComponentSpec for TabsSpec<dyn FormComponentSpec> {
    fn to_schema(&self) -> schema::Component {
        self.to_schema_for(&FieldAccess::default())
            .unwrap_or_else(|| self.with_children(Vec::new()))
    }

    /// The tabs without those that the user's `access` hides. `None` when it hides every tab, or the
    /// tabs themselves.
    fn to_schema_for(&self, access: &FieldAccess) -> Option<schema::Component> {
        if self.shown.is_denied(access) {
            return None;
        }
        let tabs: Vec<_> = self
            .tabs
            .iter()
            .enumerate()
            .filter_map(|(index, tab)| tab.to_schema_for(access).map(|tab| (index, tab)))
            .collect();
        (!tabs.is_empty() || self.tabs.is_empty()).then(|| self.with_children(tabs))
    }

    fn fields(&self) -> Vec<&Field> {
        self.tabs
            .iter()
            .flat_map(|tab| children_fields(&tab.components))
            .collect()
    }

    fn hide_with(&mut self, layout: &Visibility) {
        self.hide(layout);
    }

    fn lock_with(&mut self, layout: &Lock) {
        self.lock(layout);
    }

    fn entries(&self) -> Vec<&dyn EntrySpec> {
        self.tabs
            .iter()
            .flat_map(|tab| children_entries(&tab.components))
            .collect()
    }

    fn visibilities(&self) -> Vec<&Visibility> {
        let tabs = self.tabs.iter().flat_map(|tab| {
            let own = &tab.shown.visibility;
            [own].into_iter().chain(children_visibilities(&tab.components))
        });
        [&self.shown.visibility].into_iter().chain(tabs).collect()
    }

    fn form_actions(&self) -> Vec<&FormActionEntry> {
        self.tabs
            .iter()
            .flat_map(|tab| children_actions(&tab.components))
            .collect()
    }

    fn restrictions(&self) -> Vec<Restriction<'_>> {
        let own = self.shown.restriction(self.fields(), self.entries());
        own.into_iter()
            .chain(self.tabs.iter().flat_map(TabSpec::restrictions))
            .collect()
    }

    fn steps(&self) -> Vec<&StepSpec> {
        self.tabs
            .iter()
            .flat_map(|tab| children_steps(&tab.components))
            .collect()
    }
}

impl<M: 'static> InfolistComponent<M> for Tabs<dyn InfolistComponent<M>> {
    fn into_spec(self: Box<Self>) -> Box<dyn InfolistComponentSpec> {
        Box::new(self.spec)
    }
}

impl InfolistComponentSpec for TabsSpec<dyn InfolistComponentSpec> {
    fn to_schema(&self) -> schema::Component {
        let tabs = self.tabs.iter().enumerate();
        self.with_children(
            tabs.map(|(index, tab)| (index, tab.with_children(infolist_schema(&tab.components))))
                .collect(),
        )
    }

    /// The tabs without those that the user's `access` hides on the record. `None` when it hides
    /// every tab, or the tabs themselves.
    fn to_schema_for(&self, access: &InfolistAccess) -> Option<schema::Component> {
        if access.hides(&self.shown) {
            return None;
        }
        let tabs: Vec<_> = self
            .tabs
            .iter()
            .enumerate()
            .filter_map(|(index, tab)| {
                infolist_schema_for(&tab.shown, &tab.components, access)
                    .map(|children| (index, tab.with_children(children)))
            })
            .collect();
        (!tabs.is_empty() || self.tabs.is_empty()).then(|| self.with_children(tabs))
    }

    fn layouts(&self) -> Vec<InfolistLayout<'_>> {
        let own = InfolistLayout::new(&self.shown, self.entries(), None);
        let tabs = self
            .tabs
            .iter()
            .flat_map(|tab| infolist_layouts(&tab.shown, &tab.components, None));
        std::iter::once(own).chain(tabs).collect()
    }

    fn hide_with(&mut self, layout: &Visibility) {
        self.hide(layout);
    }

    fn bind_relations(&mut self, relations: &[EntryRelationSpec]) {
        for tab in &mut self.tabs {
            bind_children(&mut tab.components, relations);
        }
    }

    fn entries(&self) -> Vec<InfolistEntry<'_>> {
        self.tabs
            .iter()
            .flat_map(|tab| infolist_entries(&tab.components))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::form::{Form, Operation, TextInput, Textarea, Toggle, field};
    use crate::model_column::fixtures::Post;
    use crate::ready::ready;

    fn never(_: &()) -> bool {
        false
    }

    #[test]
    fn tabs_hold_fields_that_the_form_writes() {
        let form = Form::<Post>::new().components((Tabs::new()
            .vertical()
            .column_span(1)
            .tab(
                Tab::new("Details")
                    .icon(Icon::Info)
                    .schema((TextInput::new(Post::TITLE).required(), Textarea::new(Post::BODY))),
            )
            .tab(Tab::new("Search engines").schema((Toggle::new(Post::PUBLISHED),))),));
        assert_eq!(form.spec.writable(Operation::Edit), ["title", "body", "published"]);

        let schema = serde_json::to_value(form.to_schema()).unwrap();
        let tabs = &schema["components"][0];
        assert_eq!(tabs["component"], json!("Tabs"));
        assert_eq!(tabs["vertical"], json!(true));
        assert_eq!(tabs["columnSpan"], json!({ "default": 1 }));
        assert_eq!(
            (&tabs["children"][0]["component"], &tabs["children"][0]["key"]),
            (&json!("Tab"), &json!("details"))
        );
        assert_eq!(tabs["children"][0]["icon"], json!("info"));
        assert_eq!(tabs["children"][0]["children"][1]["name"], json!("body"));
        assert_eq!(tabs["children"][1]["key"], json!("search-engines"));
        assert!(tabs["children"][1].get("icon").is_none());
    }

    #[test]
    fn a_tabs_key_is_its_label_by_the_contracts_naming_rule() {
        let tab = Tab::<dyn FormComponent<Post>>::new("Editor's notes on GitHub");
        assert_eq!(tab.spec.with_children(Vec::new()).key, "editor-s-notes-on-git-hub");
    }

    #[test]
    fn a_tab_whose_every_field_is_hidden_is_left_out() {
        let form = Form::<Post>::new().components((
            Tabs::new()
                .tab(Tab::new("Details").schema((TextInput::new(Post::TITLE),)))
                .tab(Tab::new("Admin").schema((Toggle::new(Post::PUBLISHED).visible_for(never),))),
            Tabs::new().tab(Tab::new("Secret").schema((Textarea::new(Post::BODY).visible_for(never),))),
        ));
        let access = ready(form.spec.access(&())).unwrap();
        let schema = serde_json::to_value(form.spec.to_schema_for(&access)).unwrap();
        let components = schema["components"].as_array().unwrap();
        assert_eq!(components.len(), 1, "tabs whose every tab is hidden are left out");
        assert_eq!(components[0]["children"].as_array().unwrap().len(), 1);
        assert_eq!(components[0]["children"][0]["label"], json!("Details"));
        assert_eq!(
            serde_json::to_value(Tabs::<dyn FormComponent<Post>>::new().spec.to_schema()).unwrap(),
            json!({ "component": "Tabs", "children": [] })
        );
    }

    #[test]
    fn a_tab_that_the_user_may_not_see_is_left_out_with_its_fields() {
        let form = Form::<Post>::new().components((Tabs::new()
            .active_tab(2)
            .tab(Tab::new("Details").schema((TextInput::new(Post::TITLE),)))
            .tab(
                Tab::new("Admin")
                    .visible_for(never)
                    .schema((Toggle::new(Post::PUBLISHED),)),
            ),));
        let access = ready(form.spec.access(&())).unwrap();
        assert!(access.is_hidden("published") && !access.is_hidden("title"));
        let schema = serde_json::to_value(form.spec.to_schema_for(&access)).unwrap();
        let tabs = &schema["components"][0];
        assert_eq!(tabs["children"].as_array().unwrap().len(), 1);
        assert!(tabs.get("activeTab").is_none(), "the user may not see the active tab");
        let everyone = serde_json::to_value(form.to_schema()).unwrap();
        assert_eq!(everyone["components"][0]["activeTab"], json!("admin"));
    }

    #[test]
    fn tabs_take_their_options_and_each_tab_its_badge_columns_and_visibility() {
        let tabs = Tabs::<dyn FormComponent<Post>>::new()
            .without_container()
            .persist_tab()
            .hidden_on(Operation::View)
            .tab(
                Tab::new("Search")
                    .badge("New")
                    .badge_color(Color::Primary)
                    .columns(2)
                    .visible_when(field(Post::PUBLISHED).is_true())
                    .schema((TextInput::new(Post::TITLE),)),
            );
        let schema = serde_json::to_value(tabs.spec.to_schema()).unwrap();
        assert_eq!(
            (&schema["contained"], &schema["persistTab"], &schema["hiddenOn"]),
            (&json!(false), &json!(true), &json!(["view"]))
        );
        let tab = &schema["children"][0];
        assert_eq!((&tab["badge"], &tab["badgeColor"]), (&json!("New"), &json!("primary")));
        assert_eq!(tab["columns"], json!({ "default": 1, "md": 2 }));
        assert_eq!(tab["visibleWhen"], json!({ "op": "isTrue", "field": "published" }));
        let title = &tab["children"][0];
        assert_eq!(title["hiddenOn"], json!(["view"]));
        assert_eq!(title["visibleWhen"], json!({ "op": "isTrue", "field": "published" }));
    }
}
