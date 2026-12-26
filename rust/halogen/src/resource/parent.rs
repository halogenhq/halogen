use super::{ErasedRecord, Resource};
use crate::schema;

/// A nested resource's parent record, which [`ResourceCapabilities::nest`](super::ResourceCapabilities::nest) binds the resource to.
pub struct ParentRecord {
    /// The parent record, which its resource found in the user's query scope and authorized.
    pub record: ErasedRecord<'static>,
    /// The path of the parent record's pages under the panel, such as `meetups/12`.
    pub path: String,
    /// The breadcrumbs above the nested resource's pages: the parent's list and the parent record.
    pub breadcrumbs: Vec<schema::Breadcrumb>,
    /// Whether a relation manager of the parent lists the resource, which leaves the trash to the resource's own list.
    pub is_managed: bool,
}

impl std::fmt::Debug for ParentRecord {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ParentRecord")
            .field("path", &self.path)
            .finish_non_exhaustive()
    }
}

// What lives under a record, a nested resource and its record pages, is a `404` while the record is in the trash.
pub(crate) fn outside_trash<U>(
    resource: &dyn Resource<U>,
    record: ErasedRecord<'static>,
) -> laravel::Result<ErasedRecord<'static>> {
    if resource.authorization().is_in_trash(&record)? {
        return Err(laravel::abort(404));
    }
    Ok(record)
}

const NESTED_PARENT: &str = "halogen.nested_parent.";

const NESTED_PATH: &str = "halogen.nested_path.";

// The URLs of its records' pages name that record, and its writes are heard where its list listens.
pub(crate) fn bind_parent(slug: &str, key: &str, path: &str) {
    laravel::context::add_hidden(&format!("{NESTED_PARENT}{slug}"), key);
    laravel::context::add_hidden(&format!("{NESTED_PATH}{slug}"), path);
}

/// The path of the resource at `slug` in the current request, which its write events name: a nested
/// resource's under the parent record that binds it, as `meetups/12/agenda-items`, and `slug` itself
/// otherwise.
pub fn bound_slug(slug: &str) -> String {
    laravel::context::Context::current()
        .and_then(|_| laravel::context::get_hidden(&format!("{NESTED_PATH}{slug}")))
        .unwrap_or_else(|| slug.to_owned())
}

/// The route key of the parent record that binds the nested resource at `slug` in the current
/// request, which the URLs of its records' pages name.
///
/// # Errors
///
/// Fails outside a request under a parent record, where a URL names the parent record itself
/// through the nested resource's `url`.
pub fn nested_parent(slug: &str) -> laravel::Result<String> {
    laravel::context::Context::current()
        .and_then(|_| laravel::context::get_hidden(&format!("{NESTED_PARENT}{slug}")))
        .ok_or_else(|| {
            laravel::Error::msg(format!(
                "the pages of the nested resource `{slug}` are under a parent record: name it with the resource's \
                 `url(&parent_key, page)`"
            ))
        })
}
