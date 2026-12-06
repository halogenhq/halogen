//! Table columns, one module per column type.

pub(super) mod color_column;
pub(super) mod icon_column;
pub(crate) mod image_column;
pub(crate) mod text_column;

use crate::schema::{CellState, Color, Icon};

type Using<M, T> = Box<dyn Fn(&M) -> Option<T> + Send + Sync>;

/// The closures that give each record's cell a tooltip, a color, an icon or a description of its
/// own, such as `TextColumn::tooltip_using`. The list evaluates them on the server, into each row.
pub(crate) struct CellStates<M> {
    pub(crate) tooltip: Option<Using<M, String>>,
    pub(crate) color: Option<Using<M, Color>>,
    pub(crate) icon: Option<Using<M, Icon>>,
    pub(crate) description: Option<Using<M, String>>,
}

impl<M> Default for CellStates<M> {
    fn default() -> Self {
        Self {
            tooltip: None,
            color: None,
            icon: None,
            description: None,
        }
    }
}

impl<M> CellStates<M> {
    /// What the closures give the cell of `record`, or `None` when they give it nothing.
    pub(crate) fn of(&self, record: &M) -> Option<CellState> {
        let state = CellState {
            tooltip: self.tooltip.as_ref().and_then(|using| using(record)),
            color: self.color.as_ref().and_then(|using| using(record)),
            icon: self.icon.as_ref().and_then(|using| using(record)),
            description: self.description.as_ref().and_then(|using| using(record)),
        };
        (!state.is_empty()).then_some(state)
    }
}
