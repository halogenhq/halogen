use laravel::str::Str;

use super::{
    bind_children, children_entries, children_fields, children_schema, hide_children, infolist_entries, infolist_schema,
};
use crate::entries::{Entry, EntryRelation, InfolistComponent, InfolistEntry};
use crate::form::{Field, FieldAccess, FormComponent, IntoComponents};
use crate::schema::{self, Breakpoints, ColumnSpan, Icon, Visibility};

/// Tabs that show one tab's components at a time. The page keeps the open tab in the `tab` query
/// string, by the slug of its label, and marks each tab that holds a field with an error, so that
/// a failed save shows where its errors are.
///
/// ```ignore
/// Tabs::new()
///     .tab(Tab::new("Details").icon(Icon::Info).schema((TextInput::new(Post::title),)))
///     .tab(Tab::new("SEO").schema((TextInput::new(Post::slug),)))
/// ```
///
/// It holds its tabs' components as boxed `C`s: [`dyn FormComponent<M>`](FormComponent) in a
/// `Form<M>`, and [`dyn InfolistComponent<M>`](InfolistComponent) in an `Infolist<M>`, which Rust
/// infers from where the tabs are.
pub struct Tabs<C: ?Sized> {
    vertical: bool,
    column_span: Breakpoints<ColumnSpan>,
    column_start: Breakpoints<u8>,
    inline_label: bool,
    tabs: Vec<Tab<C>>,
}

impl<C: ?Sized> Tabs<C> {
    /// A set of tabs with no tabs.
    pub fn new() -> Self {
        Self {
            vertical: false,
            column_span: Breakpoints::default(),
            column_start: Breakpoints::default(),
            inline_label: false,
            tabs: Vec::new(),
        }
    }

    /// Adds a tab after the ones the tabs already have.
    pub fn tab(mut self, tab: Tab<C>) -> Self {
        self.tabs.push(tab);
        self
    }

    /// Lists the tabs beside their components rather than above them.
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// Sets how many of its parent's grid columns the tabs spans: a number from the `sm`
    /// breakpoint up, or [`Breakpoints`] of numbers or `ColumnSpan`s.
    pub fn column_span(mut self, span: impl Into<Breakpoints<ColumnSpan>>) -> Self {
        self.column_span = span.into();
        self
    }

    /// Spans every column of its parent's grid, on every screen.
    pub fn column_span_full(mut self) -> Self {
        self.column_span = Breakpoints::all(ColumnSpan::Full);
        self
    }

    /// Puts the labels of the fields inside beside their inputs rather than above them, from the
    /// `sm` breakpoint up, as each field's own `inline_label` does.
    pub fn inline_label(mut self) -> Self {
        self.inline_label = true;
        self
    }

    /// Starts the tabs at a column of its parent's grid: a number from the `sm` breakpoint up,
    /// or [`Breakpoints`] of them.
    pub fn column_start(mut self, start: impl Into<Breakpoints<u8>>) -> Self {
        self.column_start = start.into();
        self
    }
}

impl<C: ?Sized> Default for Tabs<C> {
    fn default() -> Self {
        Self::new()
    }
}

/// One tab of [`Tabs`], whose components are laid out in the form's columns.
pub struct Tab<C: ?Sized> {
    label: String,
    icon: Option<Icon>,
    components: Vec<Box<C>>,
}

impl<C: ?Sized> Tab<C> {
    /// A tab labelled `label`, whose key in the `tab` query string is the label's slug.
    pub fn new(label: impl Into<String>) -> Self {
        Self {
            label: label.into(),
            icon: None,
            components: Vec::new(),
        }
    }

    /// Shows `icon` before the label.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Adds components after the ones the tab already has, as [`Form::components`](crate::form::Form::components) does.
    pub fn schema(mut self, components: impl IntoComponents<C>) -> Self {
        self.components.extend(components.into_components());
        self
    }
}

impl<M: 'static> Tab<dyn FormComponent<M>> {
    /// The tab as one user may see it, by their `access`. `None` when it hides every component of
    /// the tab, so that no empty tab is shown.
    fn to_schema_for(&self, access: &FieldAccess) -> Option<schema::Component> {
        children_schema(&self.components, access).map(|children| self.with_children(children))
    }
}

impl<C: ?Sized> Tab<C> {
    fn with_children(&self, children: Vec<schema::Component>) -> schema::Component {
        schema::Tab {
            key: self.label.slug(),
            label: self.label.clone(),
            icon: self.icon,
            children,
        }
        .into()
    }
}

impl<C: ?Sized> Tabs<C> {
    fn with_children(&self, children: Vec<schema::Component>) -> schema::Component {
        schema::Tabs {
            vertical: self.vertical,
            column_span: self.column_span,
            column_start: self.column_start,
            inline_label: self.inline_label,
            children,
        }
        .into()
    }
}

impl<M: 'static> FormComponent<M> for Tabs<dyn FormComponent<M>> {
    fn to_schema(&self) -> schema::Component {
        self.to_schema_for(&FieldAccess::default())
            .unwrap_or_else(|| self.with_children(Vec::new()))
    }

    /// The tabs without those whose every component the user's `access` hides. `None` when it
    /// hides every tab.
    fn to_schema_for(&self, access: &FieldAccess) -> Option<schema::Component> {
        let children: Vec<_> = self.tabs.iter().filter_map(|tab| tab.to_schema_for(access)).collect();
        (!children.is_empty() || self.tabs.is_empty()).then(|| self.with_children(children))
    }

    fn fields(&self) -> Vec<&Field> {
        self.tabs
            .iter()
            .flat_map(|tab| children_fields(&tab.components))
            .collect()
    }

    fn hide_with(&mut self, layout: &Visibility) {
        for tab in &mut self.tabs {
            hide_children(&mut tab.components, layout);
        }
    }

    fn entries(&self) -> Vec<&dyn Entry<M>> {
        self.tabs
            .iter()
            .flat_map(|tab| children_entries(&tab.components))
            .collect()
    }

    fn form_actions(&self) -> Vec<&crate::action::form_action::FormActionEntry> {
        self.tabs
            .iter()
            .flat_map(|tab| super::children_actions(&tab.components))
            .collect()
    }
}

impl<M: 'static> InfolistComponent<M> for Tabs<dyn InfolistComponent<M>> {
    fn to_schema(&self) -> schema::Component {
        let tabs = self.tabs.iter();
        self.with_children(
            tabs.map(|tab| tab.with_children(infolist_schema(&tab.components)))
                .collect(),
        )
    }

    fn hide_with(&mut self, layout: &Visibility) {
        for tab in &mut self.tabs {
            hide_children(&mut tab.components, layout);
        }
    }

    fn bind_relations(&mut self, relations: &[EntryRelation<M>]) {
        for tab in &mut self.tabs {
            bind_children(&mut tab.components, relations);
        }
    }

    fn entries(&self) -> Vec<InfolistEntry<'_, M>> {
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
    use crate::form::{Form, Operation, TextInput, Textarea, Toggle};
    use crate::model_column::fixtures::Post;

    fn never(_: &()) -> bool {
        false
    }

    fn ready<F: Future>(future: F) -> F::Output {
        let mut future = std::pin::pin!(future);
        match future
            .as_mut()
            .poll(&mut std::task::Context::from_waker(std::task::Waker::noop()))
        {
            std::task::Poll::Ready(output) => output,
            std::task::Poll::Pending => panic!("the future waited"),
        }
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
        assert_eq!(form.writable(Operation::Edit), ["title", "body", "published"]);

        let schema = serde_json::to_value(form.to_schema()).unwrap();
        let tabs = &schema["components"][0];
        assert_eq!(tabs["component"], json!("Tabs"));
        assert_eq!(tabs["vertical"], json!(true));
        assert_eq!(tabs["columnSpan"], json!({ "sm": 1 }));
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
    fn a_tab_whose_every_field_is_hidden_is_left_out() {
        let form = Form::<Post>::new().components((
            Tabs::new()
                .tab(Tab::new("Details").schema((TextInput::new(Post::TITLE),)))
                .tab(Tab::new("Admin").schema((Toggle::new(Post::PUBLISHED).visible_to(never),))),
            Tabs::new().tab(Tab::new("Secret").schema((Textarea::new(Post::BODY).visible_to(never),))),
        ));
        let access = ready(form.access(&())).unwrap();
        let schema = serde_json::to_value(form.to_schema_for(&access)).unwrap();
        let components = schema["components"].as_array().unwrap();
        assert_eq!(components.len(), 1, "tabs whose every tab is hidden are left out");
        assert_eq!(components[0]["children"].as_array().unwrap().len(), 1);
        assert_eq!(components[0]["children"][0]["label"], json!("Details"));
        assert_eq!(
            serde_json::to_value(Tabs::<dyn FormComponent<Post>>::new().to_schema()).unwrap(),
            json!({ "component": "Tabs", "children": [] })
        );
    }
}
