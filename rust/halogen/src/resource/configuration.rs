//! The configurations of a resource that a panel registers more than once, each under a slug, labels
//! and query scope of its own.

use super::{Labels, Resource};
use crate::i18n::Label;

/// A value that configures one registration of a resource, which `#[halogen::resource(configuration =
/// Shelf)]` declares and `PostResource::with_configuration(Shelf::Archived)` builds the resource
/// with. The panel adds the configured resource with
/// [`configured_resource`](crate::Panel::configured_resource), beside the one that
/// [`resource`](crate::Panel::resource) adds with the configuration's `Default`.
///
/// Each getter changes what the registration shows of the resource, and leaves the resource's own
/// when it returns none. The resource's `query` hook takes the configuration as a third argument, as
/// `fn query(query: Builder<Post>, user: &User, shelf: &Shelf) -> Builder<Post>`, to narrow the
/// registration's records.
///
/// ```ignore
/// #[derive(Default)]
/// pub enum Shelf {
///     #[default]
///     All,
///     Archived,
/// }
///
/// impl halogen::ResourceConfiguration for Shelf {
///     fn slug(&self) -> Option<&str> {
///         match self {
///             Self::All => None,
///             Self::Archived => Some("archived-posts"),
///         }
///     }
/// }
/// ```
pub trait ResourceConfiguration: Default + Send + Sync + 'static {
    /// The registration's URL segment in place of the resource's, one segment in kebab case, as
    /// `archived-posts`, under its cluster's when the resource joins one.
    fn slug(&self) -> Option<&str> {
        None
    }

    /// The name of one record in place of the resource's model label.
    fn model_label(&self) -> Option<Label> {
        None
    }

    /// The name of many records in place of the resource's plural model label, which the list's
    /// title and the navigation label follow unless set.
    fn plural_model_label(&self) -> Option<Label> {
        None
    }

    /// The label of the registration's navigation item.
    fn navigation_label(&self) -> Option<Label> {
        None
    }

    /// Whether the registration creates records: its create page, or a simple resource's create
    /// modal. Without one, its list offers no create, and its create page and its store answer a
    /// `404`.
    fn has_create_page(&self) -> bool {
        true
    }
}

/// `labels`, a resource's labels as it declares them, with what `configuration` changes of them.
pub fn configured_labels(labels: Labels, configuration: &impl ResourceConfiguration) -> Labels {
    let labels = match configuration.model_label() {
        Some(label) => labels.model_label(label),
        None => labels,
    };
    let labels = match configuration.plural_model_label() {
        Some(label) => labels.plural_model_label(label),
        None => labels,
    };
    let labels = match configuration.navigation_label() {
        Some(label) => labels.navigation_label(label),
        None => labels,
    };
    match configuration.slug() {
        Some(slug) => labels.slug(slug),
        None => labels,
    }
}

/// The prefix of the keys of the request's context under which the registration that the request
/// reaches a configurable resource through is kept, by the slug of its `Default` registration.
const REGISTRATION: &str = "halogen.registration.";

/// Keeps in the request's context that the request reaches `resource` through its registration, when
/// it is a configurable resource's, so that the URLs of its type's built-in actions name that
/// registration.
pub(crate) fn bind_registration<U>(resource: &dyn Resource<U>) {
    let identity = resource.identity();
    if let Some(default) = identity.default_registration_slug()
        && laravel::context::Context::current().is_some()
    {
        laravel::context::add_hidden(&format!("{REGISTRATION}{default}"), identity.slug());
    }
}

/// The slug of the registration that the current request reaches the configurable resource whose
/// `Default` registration is at `slug` through, or else `slug`: what its View and Edit actions link
/// to and its delete redirects to.
pub fn registration_slug(slug: &str) -> String {
    laravel::context::Context::current()
        .and_then(|_| laravel::context::get_hidden(&format!("{REGISTRATION}{slug}")))
        .unwrap_or_else(|| slug.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    enum Shelf {
        #[default]
        All,
        Archived,
    }

    impl ResourceConfiguration for Shelf {
        fn slug(&self) -> Option<&str> {
            match self {
                Self::All => None,
                Self::Archived => Some("archived-posts"),
            }
        }

        fn plural_model_label(&self) -> Option<Label> {
            match self {
                Self::All => None,
                Self::Archived => Some("archived posts".into()),
            }
        }
    }

    #[test]
    fn a_configuration_changes_the_labels_that_it_sets() {
        let declared = || Labels::new("Post");
        let all = configured_labels(declared(), &Shelf::All);
        assert_eq!(all.slug, "posts");
        assert_eq!(all.navigation_label.text(), "Posts");

        let archived = configured_labels(declared(), &Shelf::Archived);
        assert_eq!(archived.slug, "archived-posts");
        assert_eq!(archived.model_label.text(), "post");
        assert_eq!(archived.plural_model_label.text(), "archived posts");
        assert_eq!(archived.navigation_label.text(), "Archived Posts");
    }
}
