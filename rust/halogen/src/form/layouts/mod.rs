// The components that a layout holds take on its visibility and its lock, so that a field it hides or disables submits
// nothing and the server neither validates nor writes it.

pub(super) mod ai_access;
pub(super) mod callout;
pub(super) mod custom;
pub(super) mod empty_state;
pub(super) mod fieldset;
pub(super) mod flex;
pub(super) mod fused_group;
pub(super) mod grid;
pub(super) mod group;
pub mod prime;
pub(super) mod related;
pub(super) mod section;
pub(super) mod tabs;
pub(super) mod wizard;

use serde::Serialize;
use serde_json::Value;

use self::related::Related;
use crate::action::form_action::FormActionEntry;
use crate::entries::{
    EntryRelationSpec, EntrySpec, InfolistAccess, InfolistComponent, InfolistComponentSpec, InfolistEntry,
    InfolistLayout, ShownAction,
};
use crate::form::expr::{all_of, any_of};
use crate::form::field::FieldAbility;
use crate::form::{Field, FieldAccess, FormComponent, FormComponentSpec, Lock, Restriction};
use crate::resource::RecordFn;
use crate::schema::{self, Expr, Operation, Visibility};

type FormChildren = [Box<dyn FormComponentSpec>];

type InfolistChildren = [Box<dyn InfolistComponentSpec>];

// `None` rather than an empty layout.
fn children_schema(components: &FormChildren, access: &FieldAccess) -> Option<Vec<schema::Component>> {
    let children: Vec<_> = components
        .iter()
        .filter_map(|component| component.to_schema_for(access))
        .collect();
    (!children.is_empty() || components.is_empty()).then_some(children)
}

fn children_fields(components: &FormChildren) -> Vec<&Field> {
    components.iter().flat_map(|component| component.fields()).collect()
}

fn children_visibilities(components: &FormChildren) -> Vec<&Visibility> {
    components
        .iter()
        .flat_map(|component| component.visibilities())
        .collect()
}

fn children_actions(components: &FormChildren) -> Vec<&FormActionEntry> {
    components
        .iter()
        .flat_map(|component| component.form_actions())
        .collect()
}

fn children_entries(components: &FormChildren) -> Vec<&dyn EntrySpec> {
    components.iter().flat_map(|component| component.entries()).collect()
}

fn children_restrictions(components: &FormChildren) -> Vec<Restriction<'_>> {
    components
        .iter()
        .flat_map(|component| component.restrictions())
        .collect()
}

fn children_steps(components: &FormChildren) -> Vec<&wizard::StepSpec> {
    components.iter().flat_map(|component| component.steps()).collect()
}

fn hide_children<C: LayoutChildSpec + ?Sized>(components: &mut [Box<C>], layout: &Visibility) {
    for component in components {
        component.hide_with(layout);
    }
}

fn lock_children<C: LayoutChildSpec + ?Sized>(components: &mut [Box<C>], layout: &Lock) {
    for component in components {
        component.lock_with(layout);
    }
}

pub(crate) fn hide_within(
    hidden_on: &mut Vec<Operation>,
    visible_when: &mut Option<Expr>,
    hidden_when: &mut Option<Expr>,
    layout: &Visibility,
) {
    for operation in &layout.hidden_on {
        if !hidden_on.contains(operation) {
            hidden_on.push(*operation);
        }
    }
    if let Some(expr) = &layout.visible_when {
        *visible_when = Some(all_of(visible_when.take().into_iter().chain([expr.clone()])));
    }
    if let Some(expr) = &layout.hidden_when {
        *hidden_when = Some(any_of(hidden_when.take().into_iter().chain([expr.clone()])));
    }
}

/// What a layout holds its components as: [`dyn FormComponent<M>`](FormComponent) in a `Form<M>`,
/// or [`dyn InfolistComponent<M>`](InfolistComponent) in an `Infolist<M>`.
pub trait LayoutChild {
    /// The components without the model, as the layout keeps them.
    type Spec: LayoutChildSpec + ?Sized;
}

impl<M: 'static> LayoutChild for dyn FormComponent<M> {
    type Spec = dyn FormComponentSpec;
}

impl<M: 'static> LayoutChild for dyn InfolistComponent<M> {
    type Spec = dyn InfolistComponentSpec;
}

/// A component that a layout holds, a form's or an infolist's, which the layout's visibility hides
/// with it.
pub trait LayoutChildSpec: 'static {
    /// The actions of a section's header.
    type HeaderActions: Default;

    /// Hides the component wherever `layout` hides the layout.
    fn hide_with(&mut self, layout: &Visibility);

    /// Locks the component's fields wherever `layout` locks the layout's. An infolist has none.
    fn lock_with(&mut self, layout: &Lock) {
        let _ = layout;
    }

    /// Hides a section's header `actions` wherever `layout` hides the section.
    fn hide_header_actions(actions: &mut Self::HeaderActions, layout: &Visibility);
}

impl LayoutChildSpec for dyn FormComponentSpec {
    type HeaderActions = Vec<FormActionEntry>;

    fn hide_with(&mut self, layout: &Visibility) {
        FormComponentSpec::hide_with(self, layout);
    }

    fn lock_with(&mut self, layout: &Lock) {
        FormComponentSpec::lock_with(self, layout);
    }

    fn hide_header_actions(actions: &mut Self::HeaderActions, layout: &Visibility) {
        for action in actions {
            section::hide_action(action, layout);
        }
    }
}

impl LayoutChildSpec for dyn InfolistComponentSpec {
    type HeaderActions = Vec<ShownAction>;

    fn hide_with(&mut self, layout: &Visibility) {
        InfolistComponentSpec::hide_with(self, layout);
    }

    fn hide_header_actions(_actions: &mut Self::HeaderActions, _layout: &Visibility) {}
}

#[derive(Debug, Clone, Default)]
pub(crate) struct Shown {
    pub(crate) visibility: Visibility,
    pub(crate) visible_for: Option<FieldAbility>,
    pub(crate) visible_with: Option<RecordFn<bool>>,
    pub(crate) lock: Lock,
}

impl Shown {
    // Takes the expressions out of the visibility, for the record to answer.
    fn ask_record<M: Serialize + 'static>(&mut self) {
        let visibility = &mut self.visibility;
        let (visible, hidden) = (visibility.visible_when.take(), visibility.hidden_when.take());
        if visible.is_none() && hidden.is_none() {
            return;
        }
        let holds = RecordFn::new(move |record: &M| {
            let Ok(Value::Object(values)) = serde_json::to_value(record) else {
                return false;
            };
            visible.as_ref().is_none_or(|expr| expr.evaluate(&values))
                && !hidden.as_ref().is_some_and(|expr| expr.evaluate(&values))
        });
        self.visible_with = Some(match self.visible_with.take() {
            Some(visible) => visible.and(holds),
            None => holds,
        });
    }

    fn add(&mut self, layout: &Visibility) {
        let visibility = &mut self.visibility;
        hide_within(
            &mut visibility.hidden_on,
            &mut visibility.visible_when,
            &mut visibility.hidden_when,
            layout,
        );
    }

    // A form's record stays out of its schema, so a component that asks for it panics, as an entry does.
    #[track_caller]
    fn assert_in_form(&self, what: &str) {
        assert!(
            self.visible_with.is_none(),
            "a {what} with `visible_with` reads the record of an infolist: in a form, show it with `visible_when`"
        );
    }

    // Hides and locks the components that the layout takes after it was itself hidden or locked.
    fn cover<C: LayoutChildSpec + ?Sized>(&self, components: &mut [Box<C>]) {
        hide_children(components, &self.visibility);
        lock_children(components, &self.lock);
    }

    fn is_denied(&self, access: &FieldAccess) -> bool {
        self.visible_for
            .as_ref()
            .is_some_and(|ability| access.is_denied(ability))
    }

    fn restriction<'a>(&'a self, fields: Vec<&'a Field>, entries: Vec<&'a dyn EntrySpec>) -> Option<Restriction<'a>> {
        self.visible_for.as_ref().map(|ability| Restriction {
            ability,
            fields,
            entries,
        })
    }
}

trait Layout {
    fn shown(&mut self) -> &mut Shown;

    fn hide_children(&mut self, layout: &Visibility);

    fn lock_children(&mut self, layout: &Lock);

    fn hide(&mut self, layout: &Visibility) {
        self.shown().add(layout);
        self.hide_children(layout);
    }

    fn lock(&mut self, layout: &Lock) {
        self.shown().lock.add(layout);
        self.lock_children(layout);
    }
}

// How a layout draws the components that it holds, apart from what every layout does with them.
trait Frame: Send + Sync + 'static {
    fn draw(&self, visibility: Visibility, children: Vec<schema::Component>) -> schema::Component;

    // Only a group and a fieldset edit a related record.
    fn draw_related(
        &self,
        visibility: Visibility,
        children: Vec<schema::Component>,
        relationship: schema::LayoutRelationship,
    ) -> schema::Component {
        let _ = relationship;
        self.draw(visibility, children)
    }
}

struct LayoutSpec<F, C: ?Sized> {
    frame: F,
    shown: Shown,
    components: Vec<Box<C>>,
    related: Option<Related>,
}

impl<F, C: LayoutChildSpec + ?Sized> LayoutSpec<F, C> {
    fn new(frame: F) -> Self {
        Self {
            frame,
            shown: Shown::default(),
            components: Vec::new(),
            related: None,
        }
    }

    #[track_caller]
    fn add(&mut self, mut components: Vec<Box<C>>) {
        if let Some(related) = &self.related {
            panic!(
                "a layout edits the `{}` relation's record, so it holds that record's fields alone: put the form's own \
                 components in another layout",
                related.field.name()
            );
        }
        self.shown.cover(&mut components);
        self.components.extend(components);
    }
}

impl<F: Frame, C: ?Sized> LayoutSpec<F, C> {
    fn draw(&self, children: Vec<schema::Component>) -> schema::Component {
        let visibility = self.shown.visibility.clone();
        match &self.related {
            Some(related) => self.frame.draw_related(visibility, children, related.relationship()),
            None => self.frame.draw(visibility, children),
        }
    }
}

impl<F, C: LayoutChildSpec + ?Sized> Layout for LayoutSpec<F, C> {
    fn shown(&mut self) -> &mut Shown {
        &mut self.shown
    }

    // A related record's fields read its own values in their conditions, so the layout's go on the field that holds it.
    fn hide_children(&mut self, layout: &Visibility) {
        hide_children(&mut self.components, layout);
        if let Some(related) = &mut self.related {
            related.field.hide_with(layout);
        }
    }

    fn lock_children(&mut self, layout: &Lock) {
        lock_children(&mut self.components, layout);
        if let Some(related) = &mut self.related {
            related.field.lock_with(layout);
        }
    }
}

impl<F: Frame> LayoutSpec<F, dyn FormComponentSpec> {
    fn children(&self, access: &FieldAccess) -> Option<Vec<schema::Component>> {
        match &self.related {
            Some(related) => related.children(access),
            None => children_schema(&self.components, access),
        }
    }
}

impl<F: Frame> FormComponentSpec for LayoutSpec<F, dyn FormComponentSpec> {
    fn to_schema(&self) -> schema::Component {
        self.draw(self.children(&FieldAccess::default()).unwrap_or_default())
    }

    fn to_schema_for(&self, access: &FieldAccess) -> Option<schema::Component> {
        if self.shown.is_denied(access) {
            return None;
        }
        self.children(access).map(|children| self.draw(children))
    }

    fn fields(&self) -> Vec<&Field> {
        match &self.related {
            Some(related) => vec![&related.field],
            None => children_fields(&self.components),
        }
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
        children_actions(&self.components)
    }

    fn restrictions(&self) -> Vec<Restriction<'_>> {
        let own = self.shown.restriction(self.fields(), self.entries());
        own.into_iter().chain(children_restrictions(&self.components)).collect()
    }

    fn steps(&self) -> Vec<&wizard::StepSpec> {
        children_steps(&self.components)
    }
}

impl<F: Frame> InfolistComponentSpec for LayoutSpec<F, dyn InfolistComponentSpec> {
    fn to_schema(&self) -> schema::Component {
        self.draw(infolist_schema(&self.components))
    }

    fn to_schema_for(&self, access: &InfolistAccess) -> Option<schema::Component> {
        infolist_schema_for(&self.shown, &self.components, access).map(|children| self.draw(children))
    }

    fn layouts(&self) -> Vec<InfolistLayout<'_>> {
        infolist_layouts(&self.shown, &self.components, None)
    }

    fn hide_with(&mut self, layout: &Visibility) {
        self.hide(layout);
    }

    fn bind_relations(&mut self, relations: &[EntryRelationSpec]) {
        bind_children(&mut self.components, relations);
    }

    fn entries(&self) -> Vec<InfolistEntry<'_>> {
        infolist_entries(&self.components)
    }
}

// A layout of a form, and of an infolist when it says so, over the `spec` that the struct holds.
macro_rules! layout {
    ($ty:ident, $what:literal, infolist) => {
        $crate::form::layouts::visibility!($ty, $what, infolist);
        $crate::form::layouts::layout!(@form $ty);

        impl<M: 'static> $crate::entries::InfolistComponent<M> for $ty<dyn $crate::entries::InfolistComponent<M>> {
            fn into_spec(self: Box<Self>) -> Box<dyn $crate::entries::InfolistComponentSpec> {
                Box::new(self.spec)
            }
        }
    };
    ($ty:ident, $what:literal) => {
        $crate::form::layouts::visibility!($ty, $what);
        $crate::form::layouts::layout!(@form $ty);
    };
    (@form $ty:ident) => {
        impl<M: 'static> $crate::form::FormComponent<M> for $ty<dyn $crate::form::FormComponent<M>> {
            fn into_spec(self: Box<Self>) -> Box<dyn $crate::form::FormComponentSpec> {
                Box::new(self.spec)
            }
        }
    };
}

use layout;

macro_rules! visibility {
    ($ty:ident, $what:literal, infolist) => {
        $crate::form::layouts::visibility!($ty, $what);

        impl<M: 'static> $ty<dyn $crate::entries::InfolistComponent<M>> {
            #[doc = concat!("Shows the ", $what, " only on the records that `visible` returns `true` for, as an")]
            /// entry's [`visible_with`](crate::entries::TextEntry::visible_with) does. On any other
            /// record, the View page leaves it out with its entries, whose values it doesn't receive.
            pub fn visible_with(mut self, visible: impl Fn(&M) -> bool + Send + Sync + 'static) -> Self {
                $crate::form::layouts::Layout::shown(&mut self.spec).visible_with =
                    Some($crate::resource::RecordFn::new(visible));
                self
            }
        }
    };
    ($ty:ident, $what:literal) => {
        impl<C: $crate::form::layouts::LayoutChild + ?Sized> $ty<C> {
            #[doc = concat!("Hides the ", $what, " and its components on the create, edit or View page.")]
            pub fn hidden_on(mut self, operation: $crate::schema::Operation) -> Self {
                $crate::form::layouts::Layout::hide(
                    &mut self.spec,
                    &$crate::schema::Visibility {
                        hidden_on: vec![operation],
                        ..$crate::schema::Visibility::default()
                    },
                );
                self
            }

            #[doc = concat!("Shows the ", $what, " only to the users that `ability` allows, a `#[policy]` method")]
            /// without a record such as `UserPolicy::manage_api_tokens`, as a field's
            /// [`visible_for`](crate::form::TextInput::visible_for) does. For any other user, the
            /// pages leave it out with its components: a form neither validates nor writes its
            /// fields, and an infolist sends none of its entries' values.
            pub fn visible_for<U, Mk>(mut self, ability: impl $crate::IntoAbility<U, (), Mk>) -> Self
            where
                U: Send + Sync + 'static,
            {
                $crate::form::layouts::Layout::shown(&mut self.spec).visible_for =
                    Some($crate::form::field::FieldAbility::new(ability));
                self
            }
        }

        impl<M: 'static> $ty<dyn $crate::form::FormComponent<M>> {
            #[doc = concat!("Shows the ", $what, " and its components only while `expression` holds over the form's live")]
            /// values, as a field's [`visible_when`](crate::form::TextInput::visible_when) does. Each
            /// call adds an expression that must hold.
            pub fn visible_when(mut self, expression: $crate::form::Expression<M>) -> Self {
                $crate::form::layouts::Layout::hide(
                    &mut self.spec,
                    &$crate::schema::Visibility {
                        visible_when: Some(expression.into()),
                        ..$crate::schema::Visibility::default()
                    },
                );
                self
            }

            #[doc = concat!("Hides the ", $what, " and its components while `expression` holds. Each call adds a")]
            /// expression that hides them.
            pub fn hidden_when(mut self, expression: $crate::form::Expression<M>) -> Self {
                $crate::form::layouts::Layout::hide(
                    &mut self.spec,
                    &$crate::schema::Visibility {
                        hidden_when: Some(expression.into()),
                        ..$crate::schema::Visibility::default()
                    },
                );
                self
            }

            #[doc = concat!("Lets only the users that `ability` allows change the fields of the ", $what, ", as a field's")]
            /// [`editable_for`](crate::form::TextInput::editable_for) does. Any other user sees them
            /// read-only, and the server neither validates nor writes them. Each call adds an ability
            /// that must allow the user, as does a field's own.
            pub fn editable_for<U, Mk>(mut self, ability: impl $crate::IntoAbility<U, (), Mk>) -> Self
            where
                U: Send + Sync + 'static,
            {
                $crate::form::layouts::Layout::lock(
                    &mut self.spec,
                    &$crate::form::Lock {
                        editable_for: vec![$crate::form::field::FieldAbility::new(ability)],
                        ..$crate::form::Lock::default()
                    },
                );
                self
            }

            #[doc = concat!("Disables the fields of the ", $what, " while `expression` holds, so that they submit")]
            /// nothing, as a field's [`disabled_when`](crate::form::TextInput::disabled_when) does.
            /// Each call adds an expression that disables them, as does a field's own.
            pub fn disabled_when(mut self, expression: $crate::form::Expression<M>) -> Self {
                $crate::form::layouts::Layout::lock(
                    &mut self.spec,
                    &$crate::form::Lock {
                        disabled_when: Some(expression.into()),
                        ..$crate::form::Lock::default()
                    },
                );
                self
            }
        }
    };
}

use visibility;

macro_rules! content {
    ($ty:ident, $spec:ident, $what:literal) => {
        $crate::form::layouts::content!($ty, $spec, $what, {
            fn content_actions(&self) -> Vec<&$crate::action::form_action::FormActionEntry> {
                Vec::new()
            }

            fn hide_actions(&mut self, _layout: &$crate::schema::Visibility) {}
        });
    };
    ($ty:ident, $spec:ident, $what:literal, actions) => {
        $crate::form::layouts::content!($ty, $spec, $what, {});
    };
    ($ty:ident, $spec:ident, $what:literal, { $($none:item)* }) => {
        impl<M> $ty<M> {
            #[doc = concat!("Sets how many of its parent's grid columns the ", $what, " spans: a number at every")]
            /// container size, or [`Responsive`](crate::form::Responsive) of numbers or
            /// `ColumnSpan`s. It spans all of them unless set.
            pub fn column_span(mut self, span: impl Into<$crate::schema::Responsive<$crate::schema::ColumnSpan>>) -> Self {
                self.spec.column_span = span.into();
                self
            }

            /// Spans every column of its parent's grid, on every screen.
            pub fn column_span_full(mut self) -> Self {
                self.spec.column_span = $crate::schema::Responsive::all($crate::schema::ColumnSpan::Full);
                self
            }

            #[doc = concat!("Starts the ", $what, " at a column of its parent's grid: a number at every")]
            /// container size, or [`Responsive`](crate::form::Responsive) of them.
            pub fn column_start(mut self, start: impl Into<$crate::schema::Responsive<u8>>) -> Self {
                self.spec.column_start = start.into().map(|n| n.max(1));
                self
            }

            /// Places it in its grid's order at every size, before the components without one below zero and
            /// after them above it, or at each size of a [`Responsive`](crate::schema::Responsive), as in
            /// `column_order(Responsive::new(-1).from(ContainerSize::Xl2, 0))`.
            pub fn column_order(mut self, order: impl Into<$crate::schema::Responsive<i16>>) -> Self {
                self.spec.column_order = order.into();
                self
            }

            #[doc = concat!("Hides the ", $what, " on the create, edit or View page.")]
            pub fn hidden_on(self, operation: $crate::schema::Operation) -> Self {
                self.hide(&$crate::schema::Visibility {
                    hidden_on: vec![operation],
                    ..$crate::schema::Visibility::default()
                })
            }

            #[doc = concat!("Shows the ", $what, " only while `expression` holds over the form's live values, as a")]
            /// field's [`visible_when`](crate::form::TextInput::visible_when) does. Each call adds a
            /// expression that must hold.
            pub fn visible_when(self, expression: $crate::form::Expression<M>) -> Self {
                self.hide(&$crate::schema::Visibility {
                    visible_when: Some(expression.into()),
                    ..$crate::schema::Visibility::default()
                })
            }

            #[doc = concat!("Hides the ", $what, " while `expression` holds. Each call adds an expression that hides it.")]
            pub fn hidden_when(self, expression: $crate::form::Expression<M>) -> Self {
                self.hide(&$crate::schema::Visibility {
                    hidden_when: Some(expression.into()),
                    ..$crate::schema::Visibility::default()
                })
            }

            #[doc = concat!("Shows the ", $what, " only to the users that `ability` allows, a `#[policy]` method")]
            /// without a record such as `PostPolicy::publish`, as a field's
            /// [`visible_for`](crate::form::TextInput::visible_for) does. For any other user, the
            /// pages leave it out.
            pub fn visible_for<U, Mk>(mut self, ability: impl $crate::IntoAbility<U, (), Mk>) -> Self
            where
                U: Send + Sync + 'static,
            {
                self.spec.shown.visible_for = Some($crate::form::field::FieldAbility::new(ability));
                self
            }

            fn hide(mut self, layout: &$crate::schema::Visibility) -> Self {
                $crate::form::FormComponentSpec::hide_with(&mut self.spec, layout);
                self
            }
        }

        impl $spec {
            $($none)*
        }

        impl<M: 'static> $crate::form::FormComponent<M> for $ty<M> {
            fn into_spec(self: Box<Self>) -> Box<dyn $crate::form::FormComponentSpec> {
                self.spec.shown.assert_in_form($what);
                Box::new(self.spec)
            }
        }

        impl $crate::form::FormComponentSpec for $spec {
            fn to_schema(&self) -> $crate::schema::Component {
                self.to_builtin().into()
            }

            fn to_schema_for(&self, access: &$crate::form::FieldAccess) -> Option<$crate::schema::Component> {
                (!self.shown.is_denied(access)).then(|| self.to_builtin().into())
            }

            fn fields(&self) -> Vec<&$crate::form::Field> {
                Vec::new()
            }

            fn hide_with(&mut self, layout: &$crate::schema::Visibility) {
                self.shown.add(layout);
                self.hide_actions(layout);
            }

            fn visibilities(&self) -> Vec<&$crate::schema::Visibility> {
                vec![&self.shown.visibility]
            }

            fn form_actions(&self) -> Vec<&$crate::action::form_action::FormActionEntry> {
                self.content_actions()
            }

            fn restrictions(&self) -> Vec<$crate::form::Restriction<'_>> {
                self.shown.restriction(Vec::new(), Vec::new()).into_iter().collect()
            }
        }
    };
}

use content;

// A content component that shows in an infolist too, where the server answers its conditions over the record.
macro_rules! infolist_content {
    ($ty:ident, $spec:ident, $what:literal) => {
        impl<M: 'static> $ty<M> {
            #[doc = concat!("Shows the ", $what, " only on the records that `visible` returns `true` for, as an")]
            /// entry's [`visible_with`](crate::entries::TextEntry::visible_with) does. An infolist
            /// alone takes it: in a form, [`visible_when`](Self::visible_when) reads the live values.
            pub fn visible_with(mut self, visible: impl Fn(&M) -> bool + Send + Sync + 'static) -> Self {
                self.spec.shown.visible_with = Some($crate::resource::RecordFn::new(visible));
                self
            }
        }

        impl<M: serde::Serialize + 'static> $crate::entries::InfolistComponent<M> for $ty<M> {
            fn into_spec(self: Box<Self>) -> Box<dyn $crate::entries::InfolistComponentSpec> {
                let mut spec = self.spec;
                spec.shown.ask_record::<M>();
                Box::new(spec)
            }
        }

        impl $crate::entries::InfolistComponentSpec for $spec {
            fn to_schema(&self) -> $crate::schema::Component {
                self.to_builtin().into()
            }

            fn to_schema_for(&self, access: &$crate::entries::InfolistAccess) -> Option<$crate::schema::Component> {
                (!access.hides(&self.shown)).then(|| self.to_builtin().into())
            }

            fn layouts(&self) -> Vec<$crate::entries::InfolistLayout<'_>> {
                vec![$crate::entries::InfolistLayout::content(
                    &self.shown,
                    !self.content_actions().is_empty(),
                )]
            }

            fn hide_with(&mut self, layout: &$crate::schema::Visibility) {
                self.shown.add(layout);
            }

            fn bind_relations(&mut self, _relations: &[$crate::entries::EntryRelationSpec]) {}

            fn entries(&self) -> Vec<$crate::entries::InfolistEntry<'_>> {
                Vec::new()
            }
        }
    };
}

use infolist_content;

fn infolist_schema(components: &InfolistChildren) -> Vec<schema::Component> {
    components.iter().map(|component| component.to_schema()).collect()
}

fn infolist_schema_for(
    shown: &Shown,
    components: &InfolistChildren,
    access: &InfolistAccess,
) -> Option<Vec<schema::Component>> {
    if access.hides(shown) {
        return None;
    }
    let children: Vec<_> = components
        .iter()
        .filter_map(|component| component.to_schema_for(access))
        .collect();
    (!children.is_empty() || components.is_empty()).then_some(children)
}

fn infolist_layouts<'a>(
    shown: &'a Shown,
    components: &'a InfolistChildren,
    header: Option<(&'a str, &'a [ShownAction])>,
) -> Vec<InfolistLayout<'a>> {
    let own = InfolistLayout::new(shown, infolist_entries(components), header);
    std::iter::once(own)
        .chain(components.iter().flat_map(|component| component.layouts()))
        .collect()
}

fn bind_children(components: &mut InfolistChildren, relations: &[EntryRelationSpec]) {
    for component in components {
        component.bind_relations(relations);
    }
}

fn infolist_entries(components: &InfolistChildren) -> Vec<InfolistEntry<'_>> {
    components.iter().flat_map(|component| component.entries()).collect()
}
