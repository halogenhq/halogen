//! The screens that the assistant composes (P56): tables, figures and charts that a query of the
//! panel's resources fills for each viewer, which a user may save, share and pin.
//! [`Panel::screens`](crate::Panel::screens) keeps the saved ones.

mod store;

pub use self::store::ScreenStore;
pub(crate) use self::store::{Screens, of};
