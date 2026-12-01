pub mod handlers;
pub mod middleware;

use laravel::auth::Authenticatable;
use serde::Serialize;

pub trait PanelUser: Authenticatable + Serialize {}

impl<U: Authenticatable + Serialize> PanelUser for U {}
