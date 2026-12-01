pub mod admin;
mod config;
pub mod models;
pub mod testing;

use laravel::Application;
use laravel::foundation::ApplicationBuilder;

pub fn configure() -> ApplicationBuilder {
    Application::configure().with_migrations(laravel::db::migrations!("database/migrations"))
}
