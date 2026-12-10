//! The publisher's titles as the admins keep them: the page that launches a new one and the current
//! one's profile, which the publication menu of a panel with tenants links to.

mod edit_publication_profile;
mod register_publication;

pub use edit_publication_profile::{EditPublicationProfilePage, PublicationProfile};
pub use register_publication::{NewPublication, RegisterPublicationPage};
