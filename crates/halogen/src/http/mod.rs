pub mod handlers;
pub mod middleware;

use laravel::auth::Authenticatable;
use serde::Serialize;

pub trait User: Authenticatable + Serialize {}

impl<U: Authenticatable + Serialize> User for U {}
