use laravel::view::{View, view};

/// The magazine's house style, which the staff panel's user menu opens for whoever writes and edits.
pub async fn show() -> View {
    view("style-guide", ())
}
