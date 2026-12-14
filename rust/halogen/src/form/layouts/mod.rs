//! Layout components, which arrange the components they hold, and content components, which show
//! something among them. Neither writes a column itself: a layout's fields are validated and written
//! as the form's.
//!
//! Every layout shows and hides the same way: on its pages and by its expressions, which the
//! components it holds take on as well, so that a field it hides submits nothing, and to the users
//! that its `visible_for` allows, so that a page leaves it out for anyone else and the server neither
//! validates nor writes its fields.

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
pub(super) mod section;
pub(super) mod tabs;
pub(super) mod wizard;

use std::any::Any;
use std::sync::Arc;

use crate::action::form_action::FormActionEntry;
use crate::entries::{
    Entry, EntryRelation, InfolistAccess, InfolistActions, InfolistComponent, InfolistEntry, InfolistLayout,
};
use crate::form::expr::{all_of, any_of};
use crate::form::field::FieldAbility;
use crate::form::{Field, FieldAccess, FormComponent, Restriction};
use crate::schema::{self, Expr, Operation, Visibility};

/// The schemas of a layout's components as one user may see them, by their `access`. `None` when
/// it hides every one of them, so that the layout isn't shown empty.
fn children_schema<M: 'static>(
    components: &[Box<dyn FormComponent<M>>],
    access: &FieldAccess,
) -> Option<Vec<schema::Component>> {
    let children: Vec<_> = components
        .iter()
        .filter_map(|component| component.to_schema_for(access))
        .collect();
    (!children.is_empty() || components.is_empty()).then_some(children)
}

fn children_fields<M: 'static>(components: &[Box<dyn FormComponent<M>>]) -> Vec<&Field> {
    components.iter().flat_map(|component| component.fields()).collect()
}

fn children_actions<M: 'static>(components: &[Box<dyn FormComponent<M>>]) -> Vec<&FormActionEntry> {
    components
        .iter()
        .flat_map(|component| component.form_actions())
        .collect()
}

fn children_entries<M: 'static>(components: &[Box<dyn FormComponent<M>>]) -> Vec<&dyn Entry<M>> {
    components.iter().flat_map(|component| component.entries()).collect()
}

fn children_restrictions<M: 'static>(components: &[Box<dyn FormComponent<M>>]) -> Vec<Restriction<'_>> {
    components
        .iter()
        .flat_map(|component| component.restrictions())
        .collect()
}

fn children_steps<M: 'static>(components: &[Box<dyn FormComponent<M>>]) -> Vec<&wizard::Step<dyn FormComponent<M>>> {
    components.iter().flat_map(|component| component.steps()).collect()
}

/// Hides each of `components` wherever `layout` hides the layout that holds them.
fn hide_children<C: LayoutChild + ?Sized>(components: &mut [Box<C>], layout: &Visibility) {
    for component in components {
        component.hide_with(layout);
    }
}

/// Adds `layout`, the visibility of a layout, to that of a component it holds, given as its
/// `hidden_on`, `visible_when` and `hidden_when`: the component is hidden on the layout's pages too,
/// and while the layout's expressions hide it.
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
/// or [`dyn InfolistComponent<M>`](InfolistComponent) in an `Infolist<M>`. The layout's visibility
/// adds to that of each component it holds.
pub trait LayoutChild {
    /// The actions in a section's header: form actions in a form, and the resource's record actions
    /// in an infolist.
    type HeaderActions: Default;

    /// Hides the component wherever `layout` hides the layout that holds it.
    fn hide_with(&mut self, layout: &Visibility);

    /// Leaves a section's header `actions` out wherever `layout` hides the section.
    fn hide_header_actions(actions: &mut Self::HeaderActions, layout: &Visibility);
}

impl<M: 'static> LayoutChild for dyn FormComponent<M> {
    type HeaderActions = Vec<FormActionEntry>;

    fn hide_with(&mut self, layout: &Visibility) {
        FormComponent::hide_with(self, layout);
    }

    fn hide_header_actions(actions: &mut Self::HeaderActions, layout: &Visibility) {
        for action in actions {
            section::hide_action(action, layout);
        }
    }
}

/// A layout's `visible_with` closure over the record, which an infolist checks on the record it
/// shows. Like [`FieldAbility`], it equals itself alone, so that a page tells apart the layouts that
/// it hides.
#[derive(Clone)]
pub(crate) struct RecordCheck(Arc<RecordCheckFn>);

type RecordCheckFn = dyn Fn(&dyn Any) -> bool + Send + Sync;

impl RecordCheck {
    fn new<M: 'static>(check: impl Fn(&M) -> bool + Send + Sync + 'static) -> Self {
        Self(Arc::new(move |record| record.downcast_ref::<M>().is_some_and(&check)))
    }

    /// Whether the closure shows the layout on `record`.
    pub(crate) fn allows(&self, record: &dyn Any) -> bool {
        (self.0)(record)
    }
}

impl PartialEq for RecordCheck {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
}

impl std::fmt::Debug for RecordCheck {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("RecordCheck")
    }
}

/// Where a layout is shown: its pages and expressions, the users that its `visible_for` allows, and
/// in an infolist, the records that its `visible_with` shows it on.
#[derive(Debug, Clone, Default)]
pub(crate) struct Shown {
    pub(crate) visibility: Visibility,
    pub(crate) visible_for: Option<FieldAbility>,
    pub(crate) visible_with: Option<RecordCheck>,
}

impl Shown {
    /// Adds `layout`, the visibility of a layout around this one, or one of its own modifiers.
    fn add(&mut self, layout: &Visibility) {
        let visibility = &mut self.visibility;
        hide_within(
            &mut visibility.hidden_on,
            &mut visibility.visible_when,
            &mut visibility.hidden_when,
            layout,
        );
    }

    /// Whether `access`, a user's, leaves the layout out, because its `visible_for` denies them.
    fn is_denied(&self, access: &FieldAccess) -> bool {
        self.visible_for
            .as_ref()
            .is_some_and(|ability| access.is_denied(ability))
    }

    /// The layout's `visible_for`, with the fields that it hides from a user it denies.
    fn restriction<'a>(&'a self, fields: Vec<&'a Field>) -> Option<Restriction<'a>> {
        self.visible_for.as_ref().map(|ability| Restriction { ability, fields })
    }
}

/// A layout whose components show and hide with it.
trait Layout {
    /// Where the layout is shown.
    fn shown(&mut self) -> &mut Shown;

    /// Hides the layout's components wherever `layout` hides it.
    fn hide_children(&mut self, layout: &Visibility);

    /// Hides the layout, and the components it holds, wherever `layout` does.
    fn hide(&mut self, layout: &Visibility) {
        self.shown().add(layout);
        self.hide_children(layout);
    }
}

/// Gives a layout `$ty<C>` that implements [`Layout`] the modifiers that show and hide it:
/// `hidden_on` and `visible_for` in a form and an infolist, `visible_when` and `hidden_when` in a
/// form, and with `infolist`, `visible_with` in an infolist.
macro_rules! visibility {
    ($ty:ident, $what:literal, infolist) => {
        $crate::form::layouts::visibility!($ty, $what);

        impl<M: 'static> $ty<dyn $crate::entries::InfolistComponent<M>> {
            #[doc = concat!("Shows the ", $what, " only on the records that `visible` returns `true` for, as an")]
            /// entry's [`visible_with`](crate::entries::TextEntry::visible_with) does. On any other
            /// record, the View page leaves it out with its entries, whose values it doesn't receive.
            pub fn visible_with(mut self, visible: impl Fn(&M) -> bool + Send + Sync + 'static) -> Self {
                $crate::form::layouts::Layout::shown(&mut self).visible_with =
                    Some($crate::form::layouts::RecordCheck::new(visible));
                self
            }
        }
    };
    ($ty:ident, $what:literal) => {
        impl<C: $crate::form::layouts::LayoutChild + ?Sized> $ty<C> {
            #[doc = concat!("Hides the ", $what, " and its components on the create, edit or View page.")]
            pub fn hidden_on(mut self, operation: $crate::schema::Operation) -> Self {
                $crate::form::layouts::Layout::hide(
                    &mut self,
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
            pub fn visible_for<U, Mk>(mut self, ability: impl ::laravel::auth::Ability<U, (), Mk> + 'static) -> Self
            where
                U: Send + Sync + 'static,
            {
                $crate::form::layouts::Layout::shown(&mut self).visible_for =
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
                    &mut self,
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
                    &mut self,
                    &$crate::schema::Visibility {
                        hidden_when: Some(expression.into()),
                        ..$crate::schema::Visibility::default()
                    },
                );
                self
            }
        }
    };
}

use visibility;

/// Gives a content component `$ty<M>`, which writes nothing and has `column_span`, `column_start`
/// and `visibility` members and a `to_builtin` method, its modifiers and its [`FormComponent`]
/// implementation. With `actions`, its `content_actions` method gives the form actions it shows,
/// and its `hide_actions` method leaves them out wherever it hides.
macro_rules! content {
    ($ty:ident, $what:literal) => {
        $crate::form::layouts::content!($ty, $what, {
            fn content_actions(&self) -> Vec<&$crate::action::form_action::FormActionEntry> {
                Vec::new()
            }

            fn hide_actions(&mut self, _layout: &$crate::schema::Visibility) {}
        });
    };
    ($ty:ident, $what:literal, actions) => {
        $crate::form::layouts::content!($ty, $what, {});
    };
    ($ty:ident, $what:literal, { $($none:item)* }) => {
        impl<M> $ty<M> {
            #[doc = concat!("Sets how many of its parent's grid columns the ", $what, " spans: a number at every")]
            /// container size, or [`Responsive`](crate::form::Responsive) of numbers or
            /// `ColumnSpan`s. It spans all of them unless set.
            pub fn column_span(mut self, span: impl Into<$crate::schema::Responsive<$crate::schema::ColumnSpan>>) -> Self {
                self.column_span = span.into();
                self
            }

            /// Spans every column of its parent's grid, on every screen.
            pub fn column_span_full(mut self) -> Self {
                self.column_span = $crate::schema::Responsive::all($crate::schema::ColumnSpan::Full);
                self
            }

            #[doc = concat!("Starts the ", $what, " at a column of its parent's grid: a number at every")]
            /// container size, or [`Responsive`](crate::form::Responsive) of them.
            pub fn column_start(mut self, start: impl Into<$crate::schema::Responsive<u8>>) -> Self {
                self.column_start = start.into().map(|n| n.max(1));
                self
            }

            /// Places it in its grid's order at every size, before the components without one below zero and
            /// after them above it, or at each size of a [`Responsive`](crate::schema::Responsive), as in
            /// `column_order(Responsive::new(-1).from(ContainerSize::Xl2, 0))`.
            pub fn column_order(mut self, order: impl Into<$crate::schema::Responsive<i16>>) -> Self {
                self.column_order = order.into();
                self
            }

            #[doc = concat!("Hides the ", $what, " on the create, edit or View page.")]
            pub fn hidden_on(mut self, operation: $crate::schema::Operation) -> Self {
                self.add_visibility(&$crate::schema::Visibility {
                    hidden_on: vec![operation],
                    ..$crate::schema::Visibility::default()
                });
                self
            }

            #[doc = concat!("Shows the ", $what, " only while `expression` holds over the form's live values, as a")]
            /// field's [`visible_when`](crate::form::TextInput::visible_when) does. Each call adds a
            /// expression that must hold.
            pub fn visible_when(mut self, expression: $crate::form::Expression<M>) -> Self {
                self.add_visibility(&$crate::schema::Visibility {
                    visible_when: Some(expression.into()),
                    ..$crate::schema::Visibility::default()
                });
                self
            }

            #[doc = concat!("Hides the ", $what, " while `expression` holds. Each call adds an expression that hides it.")]
            pub fn hidden_when(mut self, expression: $crate::form::Expression<M>) -> Self {
                self.add_visibility(&$crate::schema::Visibility {
                    hidden_when: Some(expression.into()),
                    ..$crate::schema::Visibility::default()
                });
                self
            }

            fn add_visibility(&mut self, layout: &$crate::schema::Visibility) {
                let visibility = &mut self.visibility;
                $crate::form::layouts::hide_within(
                    &mut visibility.hidden_on,
                    &mut visibility.visible_when,
                    &mut visibility.hidden_when,
                    layout,
                );
                self.hide_actions(layout);
            }

            $($none)*
        }

        impl<M: Send + Sync + 'static> $crate::form::FormComponent<M> for $ty<M> {
            fn to_schema(&self) -> $crate::schema::Component {
                self.to_builtin().into()
            }

            fn fields(&self) -> Vec<&$crate::form::Field> {
                Vec::new()
            }

            fn hide_with(&mut self, layout: &$crate::schema::Visibility) {
                self.add_visibility(layout);
            }

            fn form_actions(&self) -> Vec<&$crate::action::form_action::FormActionEntry> {
                self.content_actions()
            }
        }
    };
}

use content;

/// The schemas of an infolist layout's components.
fn infolist_schema<M: 'static>(components: &[Box<dyn InfolistComponent<M>>]) -> Vec<schema::Component> {
    components.iter().map(|component| component.to_schema()).collect()
}

/// The schemas of an infolist layout's components as one user may see them on one record, by their
/// `access`. `None` when it hides the layout, which `shown` places, or every one of its components,
/// so that the layout isn't shown empty.
fn infolist_schema_for<M: 'static>(
    shown: &Shown,
    components: &[Box<dyn InfolistComponent<M>>],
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

/// An infolist layout that `shown` places, with a section's heading and header actions, followed by
/// the layouts of its components.
fn infolist_layouts<'a, M: 'static>(
    shown: &'a Shown,
    components: &'a [Box<dyn InfolistComponent<M>>],
    header: Option<(&'a str, &'a InfolistActions<M>)>,
) -> Vec<InfolistLayout<'a, M>> {
    let own = InfolistLayout::new(shown, infolist_entries(components), header);
    std::iter::once(own)
        .chain(components.iter().flat_map(|component| component.layouts()))
        .collect()
}

/// Gives the relationship entries of an infolist layout's components their relations.
fn bind_children<M: 'static>(components: &mut [Box<dyn InfolistComponent<M>>], relations: &[EntryRelation<M>]) {
    for component in components {
        component.bind_relations(relations);
    }
}

/// The entries of an infolist layout's components.
fn infolist_entries<M: 'static>(components: &[Box<dyn InfolistComponent<M>>]) -> Vec<InfolistEntry<'_, M>> {
    components.iter().flat_map(|component| component.entries()).collect()
}
