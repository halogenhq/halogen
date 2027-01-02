use super::wizard::StepSpec;
use super::{
    Layout, LayoutChild, LayoutChildSpec, Shown, bind_children, children_actions, children_entries, children_fields,
    children_restrictions, children_schema, children_steps, children_visibilities, hide_children, infolist_entries,
    infolist_layouts, infolist_schema, infolist_schema_for, lock_children, visibility,
};
use crate::action::SaveSectionAction;
use crate::action::form_action::FormActionEntry;
use crate::entries::{
    EntryRelationSpec, EntrySpec, InfolistAccess, InfolistActions, InfolistComponent, InfolistComponentSpec,
    InfolistEntry, InfolistLayout, ShownAction,
};
use crate::form::{
    Field, FieldAccess, FormActions, FormComponent, FormComponentSpec, IntoComponents, Lock, Restriction,
};
use crate::i18n::Label;
use crate::schema::{self, ColumnSpan, Icon, Responsive, Visibility, names};

/// A titled group of components, laid out in the form's columns unless it sets its own, that the
/// user can collapse when it is `collapsible`.
///
/// ```ignore
/// Section::new("Publishing")
///     .description("When readers see the post.")
///     .icon(Icon::Eye)
///     .collapsible()
///     .header_actions(FormActions::new().add::<PublishNow>())
///     .schema((Toggle::new(Post::published), DateTimePicker::new(Post::published_at)))
/// ```
///
/// It holds its components as boxed `C`s: [`dyn FormComponent<M>`](crate::form::FormComponent) in a `Form<M>`,
/// and [`dyn InfolistComponent<M>`](crate::entries::InfolistComponent) in an `Infolist<M>`, which Rust infers from
/// where the section is. In an infolist, a [`lazy`](Self::lazy) section loads its entries once it
/// shows, and its header shows the resource's record actions, as in
/// `header_actions(InfolistActions::new().add::<Publish>())`.
pub struct Section<C: LayoutChild + ?Sized> {
    spec: SectionSpec<C::Spec>,
}

pub(super) struct SectionSpec<C: LayoutChildSpec + ?Sized> {
    heading: Label,
    // The heading in `en`, which names the section in its keys and the boot check's reports.
    name: String,
    description: Option<Label>,
    icon: Option<Icon>,
    columns: Responsive<u8>,
    aside: bool,
    compact: bool,
    secondary: bool,
    collapsible: bool,
    collapsed: bool,
    persist_collapsed: bool,
    column_span: Responsive<ColumnSpan>,
    column_start: Responsive<u8>,
    column_order: Responsive<i16>,
    inline_label: bool,
    grow: Option<bool>,
    lazy: Option<String>,
    header_actions: C::HeaderActions,
    footer_actions: Vec<Footer>,
    shown: Shown,
    components: Vec<Box<C>>,
}

impl<C: LayoutChild + ?Sized> std::fmt::Debug for Section<C> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Section")
            .field("heading", &self.spec.heading)
            .field("description", &self.spec.description)
            .field("aside", &self.spec.aside)
            .field("compact", &self.spec.compact)
            .field("secondary", &self.spec.secondary)
            .field("collapsible", &self.spec.collapsible)
            .field("collapsed", &self.spec.collapsed)
            .field("persist_collapsed", &self.spec.persist_collapsed)
            .field("inline_label", &self.spec.inline_label)
            .field("grow", &self.spec.grow)
            .field("lazy", &self.spec.lazy)
            .finish_non_exhaustive()
    }
}

enum Footer {
    SaveSection,
    Form(Box<FormActionEntry>),
}

impl<C: LayoutChild + ?Sized> Section<C> {
    /// A section headed `heading`, which reads in the request's locale.
    pub fn new(heading: impl Into<Label>) -> Self {
        let heading = heading.into();
        Self {
            spec: SectionSpec {
                name: heading.english(),
                heading,
                description: None,
                icon: None,
                columns: Responsive::default(),
                aside: false,
                compact: false,
                secondary: false,
                collapsible: false,
                collapsed: false,
                persist_collapsed: false,
                column_span: Responsive::default(),
                column_start: Responsive::default(),
                column_order: Responsive::default(),
                inline_label: false,
                grow: None,
                lazy: None,
                header_actions: <C::Spec as LayoutChildSpec>::HeaderActions::default(),
                footer_actions: Vec::new(),
                shown: Shown::default(),
                components: Vec::new(),
            },
        }
    }

    /// Shows `description` below the heading.
    pub fn description(mut self, description: impl Into<Label>) -> Self {
        self.spec.description = Some(description.into());
        self
    }

    /// Shows `icon` before the heading.
    pub fn icon(mut self, icon: Icon) -> Self {
        self.spec.icon = Some(icon);
        self
    }

    /// Lays the section's components out in columns of its own: a number, of which the container
    /// shows as many as keep 14rem each, or [`Responsive`] of them, each at least one. Each
    /// component then spans one column unless it sets its `column_span`. Without it, the section lays them out in its form's
    /// columns, each spanning all of them.
    pub fn columns(mut self, columns: impl Into<crate::schema::Columns>) -> Self {
        self.spec.columns = columns.into().into_responsive();
        self
    }

    /// Puts the heading and the description beside the components once its container is `3xl` wide,
    /// rather than above them, as a settings page does.
    pub fn aside(mut self) -> Self {
        self.spec.aside = true;
        self
    }

    /// Draws the section tighter, as one in a narrow column needs.
    pub fn compact(mut self) -> Self {
        self.spec.compact = true;
        self
    }

    /// Draws the section with less weight than the others, on the inset surface, for what matters
    /// less than the rest of the form.
    pub fn secondary(mut self) -> Self {
        self.spec.secondary = true;
        self
    }

    /// Lets the user collapse the section. It starts expanded.
    pub fn collapsible(mut self) -> Self {
        self.spec.collapsible = true;
        self
    }

    /// Makes the section collapsible and starts it collapsed. It expands when one of its fields
    /// has an error.
    pub fn collapsed(mut self) -> Self {
        self.spec.collapsible = true;
        self.spec.collapsed = true;
        self
    }

    /// Makes the section collapsible, and has the browser remember whether the user collapsed it,
    /// for their next visit to any page that shows it.
    pub fn persist_collapsed(mut self) -> Self {
        self.spec.collapsible = true;
        self.spec.persist_collapsed = true;
        self
    }

    /// Sets how many of its parent's grid columns the section spans: a number at every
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

    /// Starts the section at a column of its parent's grid: a number at every container size,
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

    /// Keeps the section at the fixed width of an aside in its [`Flex`](crate::form::Flex) row,
    /// rather than taking the room that the row leaves.
    pub fn without_grow(mut self) -> Self {
        self.spec.grow = Some(false);
        self
    }
}

impl<C: LayoutChild + ?Sized> Section<C> {
    /// Adds components after the ones the section already has, as [`Form::components`](crate::form::Form::components) does.
    pub fn schema(mut self, components: impl IntoComponents<C>) -> Self {
        let mut components = components.into_components();
        self.spec.shown.cover(&mut components);
        self.spec.components.extend(components);
        self
    }

    /// The actions in the section's header, beside its heading. In a form, a row of [`FormActions`],
    /// which run on the form's state, as in "Publish now" beside a post's publishing fields. In an
    /// infolist, [`InfolistActions`]: the resource's record actions, which run on the record that
    /// the View page shows, each as the record offers it to the user.
    pub fn header_actions(mut self, actions: impl SectionHeader<C>) -> Self {
        self.spec.header_actions = actions.into_header();
        self.spec.hide_actions(&self.spec.shown.visibility.clone());
        self
    }
}

impl<C: LayoutChildSpec + ?Sized> Layout for SectionSpec<C> {
    fn shown(&mut self) -> &mut Shown {
        &mut self.shown
    }

    fn hide_children(&mut self, layout: &Visibility) {
        hide_children(&mut self.components, layout);
        self.hide_actions(layout);
    }

    fn lock_children(&mut self, layout: &Lock) {
        lock_children(&mut self.components, layout);
    }
}

visibility!(Section, "section", infolist);

impl<C: LayoutChildSpec + ?Sized> SectionSpec<C> {
    fn hide_actions(&mut self, layout: &Visibility) {
        C::hide_header_actions(&mut self.header_actions, layout);
        let footer = self.footer_actions.iter_mut().filter_map(|action| match action {
            Footer::Form(entry) => Some(&mut **entry),
            Footer::SaveSection => None,
        });
        for action in footer {
            hide_action(action, layout);
        }
    }

    fn with_children(
        &self,
        lazy: Option<String>,
        header_actions: Vec<schema::SectionHeaderAction>,
        children: Vec<schema::Component>,
    ) -> schema::Component {
        schema::Section {
            heading: self.heading.text(),
            description: self.description.as_ref().map(Label::text),
            icon: self.icon,
            columns: self.columns,
            aside: self.aside,
            compact: self.compact,
            secondary: self.secondary,
            collapsible: self.collapsible,
            collapsed: self.collapsed,
            persist_collapsed: self.persist_collapsed,
            column_span: self.column_span,
            column_start: self.column_start,
            column_order: self.column_order,
            inline_label: self.inline_label,
            lazy,
            header_actions,
            footer_actions: self
                .footer_actions
                .iter()
                .map(|action| match action {
                    Footer::SaveSection => schema::SectionFooterAction::Builtin(schema::SectionAction::SaveSection),
                    Footer::Form(entry) => schema::SectionFooterAction::Form(Box::new(entry.to_schema())),
                })
                .collect(),
            visibility: self.shown.visibility.clone(),
            grow: self.grow,
            children,
        }
        .into()
    }
}

impl SectionSpec<dyn FormComponentSpec> {
    fn form_header(&self) -> Vec<schema::SectionHeaderAction> {
        self.header_actions
            .iter()
            .map(|action| schema::SectionHeaderAction::Form(Box::new(action.to_schema())))
            .collect()
    }

    fn own_actions(&self) -> impl Iterator<Item = &FormActionEntry> {
        let footer = self.footer_actions.iter().filter_map(|action| match action {
            Footer::Form(entry) => Some(&**entry),
            Footer::SaveSection => None,
        });
        self.header_actions.iter().chain(footer)
    }
}

/// What a section's [`header_actions`](Section::header_actions) take: a row of [`FormActions`] in a
/// form, and [`InfolistActions`] in an infolist.
pub trait SectionHeader<C: LayoutChild + ?Sized> {
    /// The actions, in order.
    fn into_header(self) -> <C::Spec as LayoutChildSpec>::HeaderActions;
}

impl<M: Send + Sync + 'static> SectionHeader<dyn FormComponent<M>> for FormActions<M> {
    fn into_header(self) -> Vec<FormActionEntry> {
        self.into_entries()
    }
}

impl<M: 'static> SectionHeader<dyn InfolistComponent<M>> for InfolistActions<M> {
    fn into_header(self) -> Vec<ShownAction> {
        self.into_shown()
    }
}

/// What a section's [`footer_actions`](Section::footer_actions) take: a row of
/// [`FormActions`], or [`SaveSectionAction`]s, which save the section alone from the edit page.
pub trait SectionFooter<M> {
    /// The actions, in order.
    fn into_footer(self) -> Vec<FooterAction>;
}

/// One action of a section's footer, which [`SectionFooter`] makes.
pub struct FooterAction(Footer);

impl std::fmt::Debug for FooterAction {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("FooterAction").finish_non_exhaustive()
    }
}

impl<M: Send + Sync + 'static> SectionFooter<M> for FormActions<M> {
    fn into_footer(self) -> Vec<FooterAction> {
        self.into_entries()
            .into_iter()
            .map(|entry| FooterAction(Footer::Form(Box::new(entry))))
            .collect()
    }
}

impl<M, const N: usize> SectionFooter<M> for [SaveSectionAction; N] {
    fn into_footer(self) -> Vec<FooterAction> {
        self.iter().map(|_| FooterAction(Footer::SaveSection)).collect()
    }
}

impl<M: Send + Sync + 'static> Section<dyn FormComponent<M>> {
    /// The actions under the section's components: a row of [`FormActions`], which run on the form's
    /// state, or [`SaveSectionAction`], which saves the section alone from the edit page.
    pub fn footer_actions(mut self, actions: impl SectionFooter<M>) -> Self {
        self.spec
            .footer_actions
            .extend(actions.into_footer().into_iter().map(|action| action.0));
        self.spec.hide_actions(&self.spec.shown.visibility.clone());
        self
    }
}

impl<M: 'static> Section<dyn InfolistComponent<M>> {
    /// Loads the section's entries once it shows, rather than with the record: the View page
    /// receives their states as the optional prop `lazyEntries.<key>`, whose key is the heading in
    /// kebab case by the contract's naming rule, and asks for it when the section scrolls into view. A
    /// lazy section inside it loads its own entries.
    pub fn lazy(mut self) -> Self {
        self.spec.lazy = Some(names::kebab(&self.spec.name));
        self
    }
}

impl<M: 'static> FormComponent<M> for Section<dyn FormComponent<M>> {
    fn into_spec(self: Box<Self>) -> Box<dyn FormComponentSpec> {
        Box::new(self.spec)
    }
}

impl FormComponentSpec for SectionSpec<dyn FormComponentSpec> {
    fn to_schema(&self) -> schema::Component {
        self.with_children(
            None,
            self.form_header(),
            children_schema(&self.components, &FieldAccess::default()).unwrap_or_default(),
        )
    }

    fn to_schema_for(&self, access: &FieldAccess) -> Option<schema::Component> {
        if self.shown.is_denied(access) {
            return None;
        }
        children_schema(&self.components, access).map(|children| self.with_children(None, self.form_header(), children))
    }

    fn fields(&self) -> Vec<&Field> {
        children_fields(&self.components)
    }

    fn hide_with(&mut self, layout: &Visibility) {
        self.hide(layout);
    }

    fn lock_with(&mut self, layout: &Lock) {
        self.lock(layout);
    }

    fn entries(&self) -> Vec<&dyn EntrySpec> {
        children_entries(&self.components)
    }

    fn visibilities(&self) -> Vec<&Visibility> {
        let own = &self.shown.visibility;
        [own]
            .into_iter()
            .chain(children_visibilities(&self.components))
            .collect()
    }

    fn form_actions(&self) -> Vec<&FormActionEntry> {
        self.own_actions().chain(children_actions(&self.components)).collect()
    }

    fn restrictions(&self) -> Vec<Restriction<'_>> {
        let own = self.shown.restriction(self.fields(), self.entries());
        own.into_iter().chain(children_restrictions(&self.components)).collect()
    }

    fn steps(&self) -> Vec<&StepSpec> {
        children_steps(&self.components)
    }
}

pub(super) fn hide_action(action: &mut FormActionEntry, layout: &Visibility) {
    for operation in &layout.hidden_on {
        action.hide_on(*operation);
    }
}

impl<M: 'static> InfolistComponent<M> for Section<dyn InfolistComponent<M>> {
    fn into_spec(self: Box<Self>) -> Box<dyn InfolistComponentSpec> {
        Box::new(self.spec)
    }
}

impl InfolistComponentSpec for SectionSpec<dyn InfolistComponentSpec> {
    fn to_schema(&self) -> schema::Component {
        self.with_children(self.lazy.clone(), Vec::new(), infolist_schema(&self.components))
    }

    fn to_schema_for(&self, access: &InfolistAccess) -> Option<schema::Component> {
        let children = infolist_schema_for(&self.shown, &self.components, access)?;
        let header = self
            .header_actions
            .iter()
            .filter_map(|action| access.header_action(action.name()))
            .map(|action| schema::SectionHeaderAction::Record(Box::new(action.clone())))
            .collect();
        Some(self.with_children(self.lazy.clone(), header, children))
    }

    fn layouts(&self) -> Vec<InfolistLayout<'_>> {
        infolist_layouts(&self.shown, &self.components, Some((&self.name, &self.header_actions)))
    }

    fn hide_with(&mut self, layout: &Visibility) {
        self.hide(layout);
    }

    fn bind_relations(&mut self, relations: &[EntryRelationSpec]) {
        bind_children(&mut self.components, relations);
    }

    fn entries(&self) -> Vec<InfolistEntry<'_>> {
        let mut entries = infolist_entries(&self.components);
        for entry in &mut entries {
            entry.lazy = entry.lazy.or(self.lazy.as_deref());
        }
        entries
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::form::{Form, Operation, TextInput, Toggle, field};
    use crate::model_column::fixtures::Post;
    use crate::schema::ContainerSize;

    #[test]
    fn a_lazy_sections_key_is_its_heading_by_the_contracts_naming_rule() {
        let section = Section::<dyn InfolistComponent<Post>>::new("Stars on GitHub").lazy();
        assert_eq!(section.spec.lazy.as_deref(), Some("stars-on-git-hub"));
    }

    #[test]
    fn a_section_holds_fields_that_the_form_writes() {
        let form = Form::<Post>::new().components((
            TextInput::new(Post::TITLE).required(),
            Section::new("Publishing")
                .description("When readers see the post.")
                .collapsed()
                .schema((
                    Toggle::new(Post::PUBLISHED),
                    TextInput::new(Post::SECRET).hidden_on(Operation::Edit),
                )),
        ));
        assert_eq!(form.spec.writable(Operation::Create), ["title", "published", "secret"]);
        assert_eq!(form.spec.writable(Operation::Edit), ["title", "published"]);

        let schema = serde_json::to_value(form.to_schema()).unwrap();
        let section = &schema["components"][1];
        assert_eq!(section["component"], json!("Section"));
        assert_eq!(section["heading"], json!("Publishing"));
        assert_eq!(section["description"], json!("When readers see the post."));
        assert_eq!(
            (&section["collapsible"], &section["collapsed"]),
            (&json!(true), &json!(true))
        );
        assert_eq!(section["children"][0]["name"], json!("published"));
        assert_eq!(section["children"][1]["hiddenOn"], json!(["edit"]));
    }

    #[test]
    fn a_plain_section_leaves_its_options_out() {
        let section = Section::<dyn FormComponent<Post>>::new("Details")
            .column_span(1)
            .column_start(Responsive::default().from(ContainerSize::Md, 2));
        assert_eq!(
            serde_json::to_value(section.spec.to_schema()).unwrap(),
            json!({
                "component": "Section",
                "heading": "Details",
                "columnSpan": { "default": 1 },
                "columnStart": { "md": 2 },
                "children": [],
            })
        );
        assert!(section.spec.fields().is_empty());
    }

    #[test]
    fn a_section_takes_its_presentation_options() {
        let section = Section::<dyn FormComponent<Post>>::new("Publishing")
            .icon(Icon::Eye)
            .columns(0)
            .aside()
            .compact()
            .secondary()
            .persist_collapsed()
            .without_grow()
            .footer_actions([SaveSectionAction]);
        let schema = serde_json::to_value(section.spec.to_schema()).unwrap();
        assert_eq!(schema["icon"], json!("eye"));
        assert_eq!(schema["columns"], json!({ "default": 1 }));
        for flag in ["aside", "compact", "secondary", "collapsible", "persistCollapsed"] {
            assert_eq!(schema[flag], json!(true), "{flag}");
        }
        assert_eq!(schema["grow"], json!(false));
        assert_eq!(schema["footerActions"], json!(["saveSection"]));
    }

    #[test]
    fn a_section_hides_its_fields_wherever_it_hides() {
        let before = Section::new("SEO")
            .hidden_on(Operation::Create)
            .visible_when(field(Post::PUBLISHED).is_true())
            .schema((TextInput::new(Post::TITLE),));
        let after = Section::new("SEO")
            .schema((TextInput::new(Post::TITLE),))
            .hidden_on(Operation::Create)
            .visible_when(field(Post::PUBLISHED).is_true());
        for section in [before, after] {
            let form = Form::<Post>::new().components((Toggle::new(Post::PUBLISHED), section));
            assert_eq!(form.spec.writable(Operation::Create), ["published"]);
            let schema = serde_json::to_value(form.to_schema()).unwrap();
            let section = &schema["components"][1];
            assert_eq!(section["hiddenOn"], json!(["create"]));
            assert_eq!(section["visibleWhen"], json!({ "op": "isTrue", "field": "published" }));
            assert_eq!(section["children"][0]["hiddenOn"], json!(["create"]));
            assert_eq!(
                section["children"][0]["visibleWhen"],
                json!({ "op": "isTrue", "field": "published" })
            );
        }
    }
}
