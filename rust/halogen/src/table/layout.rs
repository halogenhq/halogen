use std::marker::PhantomData;

use crate::custom::HostColumn;
use crate::form::tuples;
use crate::i18n::Label;
use crate::schema::{self, Alignment, ColumnLayout, ContainerSize};
use crate::table::{
    ColorColumn, ColumnSpec, Described, IconColumn, ImageColumn, IntoColumns, Loaded, ProgressColumn, SparklineColumn,
    TableColumn, TextColumn,
};

/// A part of a table's columns layout: a column, or a [`Split`], a [`Stack`] or a [`CollapsiblePanel`] of parts.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a part of a `Table<{M}>`'s columns layout",
    label = "expected a column of `{M}`, or a `Split`, `Stack` or `CollapsiblePanel` of them",
    note = "a columns layout holds the table's own columns, as in `Stack::new((TextColumn::new(Venue::name), \
            TextColumn::new(Venue::city)))`"
)]
pub trait LayoutComponent<M>: Send + Sync + 'static {
    /// The part, with its columns.
    fn into_part(self) -> Part<M>;
}

/// A part of a columns layout, with the columns it holds, which [`LayoutComponent::into_part`]
/// makes.
pub struct Part<M> {
    pub(super) spec: PartSpec,
    model: PhantomData<fn() -> M>,
}

impl<M> std::fmt::Debug for Part<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Part").finish_non_exhaustive()
    }
}

pub(super) enum PartSpec {
    Column(Box<dyn ColumnSpec>),
    Split(Vec<PartSpec>, Option<ContainerSize>),
    Stack(Vec<PartSpec>, Option<Alignment>),
    CollapsiblePanel(Vec<PartSpec>, Collapse),
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Collapse {
    collapsible: bool,
    collapsed: bool,
}

impl<M> From<PartSpec> for Part<M> {
    fn from(spec: PartSpec) -> Self {
        Self {
            spec,
            model: PhantomData,
        }
    }
}

impl PartSpec {
    pub(super) fn into_layout(
        self,
        add: &mut dyn FnMut(Box<dyn ColumnSpec>) -> Option<String>,
    ) -> Option<ColumnLayout> {
        let mut parts = |parts: Vec<PartSpec>| -> Vec<ColumnLayout> {
            parts.into_iter().filter_map(|part| part.into_layout(add)).collect()
        };
        Some(match self {
            Self::Column(column) => ColumnLayout::Column { name: add(column)? },
            Self::Split(components, from) => ColumnLayout::Split {
                components: parts(components),
                from,
            },
            Self::Stack(components, alignment) => ColumnLayout::Stack {
                components: parts(components),
                alignment,
            },
            Self::CollapsiblePanel(components, collapse) => ColumnLayout::Panel {
                components: parts(components),
                collapsible: collapse.collapsible,
                collapsed: collapse.collapsed,
            },
        })
    }
}

pub(super) fn shown_layout(layout: &[ColumnLayout], shown: &impl Fn(&str) -> bool) -> Vec<ColumnLayout> {
    layout
        .iter()
        .filter_map(|part| {
            let keep =
                |components: &[ColumnLayout]| Some(shown_layout(components, shown)).filter(|kept| !kept.is_empty());
            Some(match part {
                ColumnLayout::Column { name } => shown(name).then(|| ColumnLayout::Column { name: name.clone() })?,
                ColumnLayout::Split { components, from } => ColumnLayout::Split {
                    components: keep(components)?,
                    from: *from,
                },
                ColumnLayout::Stack { components, alignment } => ColumnLayout::Stack {
                    components: keep(components)?,
                    alignment: *alignment,
                },
                ColumnLayout::Panel {
                    components,
                    collapsible,
                    collapsed,
                } => ColumnLayout::Panel {
                    components: keep(components)?,
                    collapsible: *collapsible,
                    collapsed: *collapsed,
                },
            })
        })
        .collect()
}

/// Its parts side by side, as a venue's photo beside its name and city, once the card is as wide as
/// [`from`](Self::from) sets, and one above the other below it. A part takes the width of its
/// content, unless it is a column that [`grow`](TextColumn::grow)s into the width the others leave.
pub struct Split<M> {
    components: Vec<PartSpec>,
    from: Option<ContainerSize>,
    model: PhantomData<fn() -> M>,
}

impl<M> std::fmt::Debug for Split<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Split").finish_non_exhaustive()
    }
}

impl<M: 'static> Split<M> {
    /// A split of `components`, a tuple of up to 32 columns and layouts.
    pub fn new(components: impl IntoLayoutComponents<M>) -> Self {
        Self {
            components: part_specs(components),
            from: None,
            model: PhantomData,
        }
    }

    /// Sets the parts side by side only once the card is `size` wide, as in `ContainerSize::Md`, and
    /// one above the other in a narrower one.
    pub fn from(mut self, size: ContainerSize) -> Self {
        self.from = Some(size);
        self
    }
}

/// Its parts one above the other, as a venue's name over its city.
pub struct Stack<M> {
    components: Vec<PartSpec>,
    alignment: Option<Alignment>,
    model: PhantomData<fn() -> M>,
}

impl<M> std::fmt::Debug for Stack<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Stack").finish_non_exhaustive()
    }
}

impl<M: 'static> Stack<M> {
    /// A stack of `components`, a tuple of up to 32 columns and layouts.
    pub fn new(components: impl IntoLayoutComponents<M>) -> Self {
        Self {
            components: part_specs(components),
            alignment: None,
            model: PhantomData,
        }
    }

    /// Aligns the parts across the stack, as in `Alignment::End` for a stack at the end of a split.
    pub fn alignment(mut self, alignment: Alignment) -> Self {
        self.alignment = Some(alignment);
        self
    }
}

/// Its parts on a surface of their own, under the record's other parts, for details that a reader
/// opens when they need them, such as a subscriber's contact details.
pub struct CollapsiblePanel<M> {
    components: Vec<PartSpec>,
    collapse: Collapse,
    model: PhantomData<fn() -> M>,
}

impl<M> std::fmt::Debug for CollapsiblePanel<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("CollapsiblePanel").finish_non_exhaustive()
    }
}

impl<M: 'static> CollapsiblePanel<M> {
    /// A panel of `components`, a tuple of up to 32 columns and layouts.
    pub fn new(components: impl IntoLayoutComponents<M>) -> Self {
        Self {
            components: part_specs(components),
            collapse: Collapse::default(),
            model: PhantomData,
        }
    }

    /// Lets the user collapse and expand the panel, which starts expanded.
    pub fn collapsible(mut self) -> Self {
        self.collapse.collapsible = true;
        self
    }

    /// Starts the panel collapsed, behind a button that expands it.
    pub fn collapsed(mut self) -> Self {
        self.collapse = Collapse {
            collapsible: true,
            collapsed: true,
        };
        self
    }
}

pub(super) fn part_specs<M: 'static>(components: impl IntoLayoutComponents<M>) -> Vec<PartSpec> {
    components.into_parts().into_iter().map(|part| part.spec).collect()
}

impl<M: 'static> LayoutComponent<M> for Split<M> {
    fn into_part(self) -> Part<M> {
        PartSpec::Split(self.components, self.from).into()
    }
}

impl<M: 'static> LayoutComponent<M> for Stack<M> {
    fn into_part(self) -> Part<M> {
        PartSpec::Stack(self.components, self.alignment).into()
    }
}

impl<M: 'static> LayoutComponent<M> for CollapsiblePanel<M> {
    fn into_part(self) -> Part<M> {
        PartSpec::CollapsiblePanel(self.components, self.collapse).into()
    }
}

macro_rules! column_parts {
    ($($ty:ident<$($param:ident),*>),+ $(,)?) => {
        $(
            impl<M: 'static, $($param: 'static),*> LayoutComponent<M> for $ty<M, $($param),*>
            where
                $ty<M, $($param),*>: TableColumn<M>,
            {
                fn into_part(self) -> Part<M> {
                    PartSpec::Column(Box::new(self).into_spec()).into()
                }
            }
        )+
    };
}

column_parts!(TextColumn<V, S>, IconColumn<V, S>, ProgressColumn<V, S>, SparklineColumn<V, S>, ColorColumn<V>);
column_parts!(HostColumn<V, S>);

impl<M: 'static, V: 'static> LayoutComponent<M> for ImageColumn<M, V, Described> {
    fn into_part(self) -> Part<M> {
        PartSpec::Column(Box::new(self).into_spec()).into()
    }
}

impl<M: 'static> LayoutComponent<M> for ImageColumn<M, Vec<String>, Loaded> {
    fn into_part(self) -> Part<M> {
        PartSpec::Column(Box::new(self).into_spec()).into()
    }
}

/// The parts that a [`Split`], a [`Stack`], a [`CollapsiblePanel`] or a table's
/// [`columns_layout`](crate::table::Table::columns_layout) takes: a tuple of up to 32 columns and
/// layouts, or an array or `Vec` of one type.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a list of parts of this table's columns layout",
    label = "expected a tuple, array or `Vec` of columns and layouts bound to this table's model",
    note = "write the parts as a tuple to mix types: `(ImageColumn::new(Venue::photos).decorative(), \
            Stack::new([TextColumn::new(Venue::name)]))`",
    note = "for one part, write `[part]`"
)]
pub trait IntoLayoutComponents<M> {
    /// The parts, in order.
    fn into_parts(self) -> Vec<Part<M>>;
}

impl<M: 'static, C: LayoutComponent<M>, const N: usize> IntoLayoutComponents<M> for [C; N] {
    fn into_parts(self) -> Vec<Part<M>> {
        self.into_iter().map(LayoutComponent::into_part).collect()
    }
}

impl<M: 'static, C: LayoutComponent<M>> IntoLayoutComponents<M> for Vec<C> {
    fn into_parts(self) -> Vec<Part<M>> {
        self.into_iter().map(LayoutComponent::into_part).collect()
    }
}

macro_rules! tuple_parts {
    ($($c:ident),+) => {
        impl<M: 'static, $($c: LayoutComponent<M>),+> IntoLayoutComponents<M> for ($($c,)+) {
            fn into_parts(self) -> Vec<Part<M>> {
                #[expect(non_snake_case, reason = "the bindings reuse the type parameters' names")]
                let ($($c,)+) = self;
                vec![$($c.into_part()),+]
            }
        }
    };
}

tuples!(tuple_parts);

/// A heading over some of a table's columns, as "Publishing" over a post's published flag, its
/// publication date and its expiry, which [`Table::column_group`](crate::table::Table::column_group)
/// adds after the table's other columns.
pub struct ColumnGroup<M> {
    label: Label,
    pub(super) columns: Vec<Box<dyn ColumnSpec>>,
    alignment: Option<Alignment>,
    wrap_header: bool,
    model: PhantomData<fn() -> M>,
}

impl<M> std::fmt::Debug for ColumnGroup<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ColumnGroup")
            .field("label", &self.label)
            .field("wrap_header", &self.wrap_header)
            .finish_non_exhaustive()
    }
}

impl<M: 'static> ColumnGroup<M> {
    /// A group of `columns`, a tuple of up to 32 columns, headed by `label`.
    pub fn new(label: impl Into<Label>, columns: impl IntoColumns<M>) -> Self {
        Self {
            label: label.into(),
            columns: columns.into_columns(),
            alignment: None,
            wrap_header: false,
            model: PhantomData,
        }
    }

    /// Aligns the heading over its columns, as in `Alignment::Start`. It is centered by default.
    pub fn alignment(mut self, alignment: Alignment) -> Self {
        self.alignment = Some(alignment);
        self
    }

    /// Wraps the heading onto more lines rather than widen its columns for it.
    pub fn wrap_header(mut self) -> Self {
        self.wrap_header = true;
        self
    }

    pub(super) fn into_spec(self, columns: Vec<String>) -> ColumnGroupSpec {
        ColumnGroupSpec {
            label: self.label,
            columns,
            alignment: self.alignment,
            wrap_header: self.wrap_header,
        }
    }
}

#[derive(Debug, Clone)]
pub(super) struct ColumnGroupSpec {
    label: Label,
    columns: Vec<String>,
    alignment: Option<Alignment>,
    wrap_header: bool,
}

impl ColumnGroupSpec {
    /// The group in the request's locale, with those of its columns that `is_shown` keeps.
    pub(super) fn to_schema(&self, is_shown: &dyn Fn(&str) -> bool) -> schema::ColumnGroup {
        schema::ColumnGroup {
            label: self.label.text(),
            columns: self.columns.iter().filter(|name| is_shown(name)).cloned().collect(),
            alignment: self.alignment,
            wrap_header: self.wrap_header,
        }
    }
}
