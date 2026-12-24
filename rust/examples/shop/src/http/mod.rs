//! The shop's own route beside the panel: its front door, which is the panel.

pub mod middleware;

use laravel::prelude::*;

pub fn routes(route: &mut Router) {
    route.get("/", home);
}

/// The shop has no storefront here: its address leads to the panel.
pub async fn home() -> Redirect {
    Redirect::to("/admin")
}
