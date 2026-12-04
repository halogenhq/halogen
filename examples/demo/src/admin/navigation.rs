//! The magazine's desks, which group the panel's sidebar.

/// A desk of the magazine: a group of the sidebar, which its resources and pages join by value, so
/// that a misspelt desk doesn't compile.
#[derive(Clone, Copy, Debug, PartialEq, Eq, halogen::HasLabel)]
pub enum Desk {
    Newsroom,
    Events,
    Audience,
    Administration,
}
