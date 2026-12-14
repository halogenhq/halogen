//! The layouts of a table's columns: a columns layout, which lays each record out as a card of its
//! columns with [`Split`], [`Stack`] and [`CollapsiblePanel`], and the [`ColumnGroup`]s whose headings show
//! over some of a table's columns.

use crate::custom::HostColumn;
use crate::form::tuples;
use crate::schema::{self, Alignment, ColumnLayout, ContainerSize};
use crate::table::{ColorColumn, Described, IconColumn, ImageColumn, IntoColumns, TableColumn, TextColumn};

/// A part of a table's columns layout: a column, or a [`Split`], a [`Stack`] or a [`CollapsiblePanel`] of parts.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a part of a `Table<{M}>`'s columns layout",
    label = "expected a column of `{M}`, or a `Split`, `Stack` or `CollapsiblePanel` of them",
    note = "a columns layout holds the table's own columns, as in `Stack::new((TextColumn::new(Venue::name), TextColumn::new(Venue::city)))`"
)]
pub trait LayoutComponent<M>: Send + Sync + 'static {
    /// The part, with its columns.
    fn into_part(self) -> Part<M>;
}

/// A part of a columns layout, with the columns it holds, which [`LayoutComponent::into_part`]
/// makes.
pub struct Part<M> {
    pub(super) kind: PartKind<M>,
}

impl<M> std::fmt::Debug for Part<M> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.debug_struct("Part").finish_non_exhaustive()
    }
}

pub(super) enum PartKind<M> {
    Column(Box<dyn TableColumn<M>>),
    Split(Vec<Part<M>>, Option<ContainerSize>),
    Stack(Vec<Part<M>>, Option<Alignment>),
    CollapsiblePanel(Vec<Part<M>>, Collapse),
}

/// Whether a [`CollapsiblePanel`] collapses, and how it starts.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(super) struct Collapse {
    collapsible: bool,
    collapsed: bool,
}

impl<M: 'static> Part<M> {
    /// The part's layout, with each of its columns handed to `add`, which gives the column's name
    /// in the table, or `None` for a column that the table leaves out.
    pub(super) fn into_layout(
        self,
        add: &mut impl FnMut(Box<dyn TableColumn<M>>) -> Option<String>,
    ) -> Option<ColumnLayout> {
        let mut parts = |parts: Vec<Part<M>>| -> Vec<ColumnLayout> {
            parts.into_iter().filter_map(|part| part.into_layout(add)).collect()
        };
        Some(match self.kind {
            PartKind::Column(column) => ColumnLayout::Column { name: add(column)? },
            PartKind::Split(components, from) => ColumnLayout::Split {
                components: parts(components),
                from,
            },
            PartKind::Stack(components, alignment) => ColumnLayout::Stack {
                components: parts(components),
                alignment,
            },
            PartKind::CollapsiblePanel(components, collapse) => ColumnLayout::Panel {
                components: parts(components),
                collapsible: collapse.collapsible,
                collapsed: collapse.collapsed,
            },
        })
    }
}

/// The `layout` with only the columns for which `shown` holds, and without the layouts that are
/// left without a column.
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
    components: Vec<Part<M>>,
    from: Option<ContainerSize>,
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
            components: components.into_parts(),
            from: None,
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
    components: Vec<Part<M>>,
    alignment: Option<Alignment>,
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
            components: components.into_parts(),
            alignment: None,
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
    components: Vec<Part<M>>,
    collapse: Collapse,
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
            components: components.into_parts(),
            collapse: Collapse::default(),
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

impl<M: 'static> LayoutComponent<M> for Split<M> {
    fn into_part(self) -> Part<M> {
        Part {
            kind: PartKind::Split(self.components, self.from),
        }
    }
}

impl<M: 'static> LayoutComponent<M> for Stack<M> {
    fn into_part(self) -> Part<M> {
        Part {
            kind: PartKind::Stack(self.components, self.alignment),
        }
    }
}

impl<M: 'static> LayoutComponent<M> for CollapsiblePanel<M> {
    fn into_part(self) -> Part<M> {
        Part {
            kind: PartKind::CollapsiblePanel(self.components, self.collapse),
        }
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
                    Part {
                        kind: PartKind::Column(Box::new(self)),
                    }
                }
            }
        )+
    };
}

column_parts!(TextColumn<V, S>, IconColumn<V, S>, ColorColumn<V>);
column_parts!(HostColumn<V>);

impl<M: 'static, V: 'static> LayoutComponent<M> for ImageColumn<M, V, Described> {
    fn into_part(self) -> Part<M> {
        Part {
            kind: PartKind::Column(Box::new(self)),
        }
    }
}

/// The parts that a [`Split`], a [`Stack`], a [`CollapsiblePanel`] or a table's
/// [`columns_layout`](crate::table::Table::columns_layout) takes: a tuple of up to 32 columns and
/// layouts, or an array or `Vec` of one type.
#[diagnostic::on_unimplemented(
    message = "`{Self}` isn't a list of parts of this table's columns layout",
    label = "expected a tuple, array or `Vec` of columns and layouts bound to this table's model",
    note = "write the parts as a tuple to mix types: `(ImageColumn::new(Venue::photos).decorative(), Stack::new((TextColumn::new(Venue::name),)))`"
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
    label: String,
    pub(super) columns: Vec<Box<dyn TableColumn<M>>>,
    alignment: Option<Alignment>,
    wrap_header: bool,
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
    pub fn new(label: impl Into<String>, columns: impl IntoColumns<M>) -> Self {
        Self {
            label: label.into(),
            columns: columns.into_columns(),
            alignment: None,
            wrap_header: false,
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

    /// The group's schema, over the columns named `columns`.
    pub(super) fn to_schema(&self, columns: Vec<String>) -> schema::ColumnGroup {
        schema::ColumnGroup {
            label: self.label.clone(),
            columns,
            alignment: self.alignment,
            wrap_header: self.wrap_header,
        }
    }
}
