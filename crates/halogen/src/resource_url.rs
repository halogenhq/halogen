//! The URLs of a resource's pages.

use laravel::auth::Authenticatable;
use laravel::url::{self, RouteParam};
use serde::Serialize;
use serde_json::{Map, Value};

use crate::http::handlers::dashboard;
use crate::resource::key_segment;

/// A page of a resource, whose URL [`ResourcePage::url`] gives. `#[halogen::resource]` types `K`
/// as the model's route key, so that `PostResource::url(ResourcePage::Edit(&post.id))` links to a
/// post's edit page and a key of another type doesn't compile.
#[derive(Debug)]
pub enum ResourcePage<'a, K: ?Sized> {
    /// The list.
    Index,
    /// The create page.
    Create,
    /// The edit page of the record with the key.
    Edit(&'a K),
    /// The View page of the record with the key.
    View(&'a K),
}

impl<K: RouteParam + ?Sized> ResourcePage<'_, K> {
    /// The absolute URL of this page of the resource at `slug`, in the panel of the users `U`: a
    /// path under the panel's, `{cluster}/{slug}` for a resource of a cluster, whose routes answer
    /// under the panel's own path and every cluster's prefix alike. The key is one path segment
    /// however it reads.
    ///
    /// # Errors
    ///
    /// Fails when no panel of the users `U` is registered.
    pub fn url<U: Authenticatable + Serialize>(&self, slug: &str) -> laravel::Result<String> {
        let panel = url::route(dashboard::show::<U>, ())?;
        let index = format!("{}/{slug}", panel.trim_end_matches('/'));
        Ok(match self {
            Self::Index => index,
            Self::Create => format!("{index}/create"),
            Self::Edit(key) => format!("{index}/{}/edit", key_segment(&key.to_route_param())),
            Self::View(key) => format!("{index}/{}", key_segment(&key.to_route_param())),
        })
    }

    /// The absolute URL of this page of the simple resource at `slug`, whose list creates and edits
    /// its records in a modal and which has no create or edit page: the list, with `?create=1` for
    /// the create page and `?edit={key}` for a record's edit page, which open the modal.
    ///
    /// # Errors
    ///
    /// Fails when no panel of the users `U` is registered.
    pub fn simple_url<U: Authenticatable + Serialize>(&self, slug: &str) -> laravel::Result<String> {
        let modal = |name: &str, value: &str| -> laravel::Result<String> {
            let query = form_urlencoded::Serializer::new(String::new())
                .append_pair(name, value)
                .finish();
            Ok(format!("{}?{query}", ResourcePage::<K>::Index.url::<U>(slug)?))
        };
        match self {
            Self::Index | Self::View(_) => self.url::<U>(slug),
            Self::Create => modal("create", "1"),
            Self::Edit(key) => modal("edit", &key.to_route_param()),
        }
    }

    /// The URL of this page of the resource at `slug` nested under the record whose route key is
    /// `parent_key` of the resource whose list is at `parent_index`: the parent record's path, then
    /// the nested resource's pages as a resource's own follow its list. Each key is one path segment
    /// however it reads.
    pub fn nested_url(&self, parent_index: &str, parent_key: &(impl RouteParam + ?Sized), slug: &str) -> String {
        let base = format!("{parent_index}/{}/{slug}", key_segment(&parent_key.to_route_param()));
        match self {
            Self::Index => base,
            Self::Create => format!("{base}/create"),
            Self::Edit(key) => format!("{base}/{}/edit", key_segment(&key.to_route_param())),
            Self::View(key) => format!("{base}/{}", key_segment(&key.to_route_param())),
        }
    }
}

/// Where a resource's create or edit page goes once it saves, for every resource of a panel (see
/// [`Panel::resource_create_page_redirect`](crate::Panel::resource_create_page_redirect)).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RedirectPage {
    /// The list.
    Index,
    /// The saved record's edit page.
    Edit,
    /// The saved record's View page.
    View,
}

/// The values that `query_string` sets under `name`, by key, as the filters' `filters[from]=..` and
/// the create page's `fill[post_id]=..`: `name[key]=value` a value, and a repeated
/// `name[key][]=value` a list.
pub(crate) fn bracketed(query_string: &str, name: &str) -> Map<String, Value> {
    let prefix = format!("{name}[");
    let mut values = Map::new();
    for (key, value) in form_urlencoded::parse(query_string.as_bytes()) {
        let Some(key) = key.strip_prefix(&prefix) else {
            continue;
        };
        let value = Value::String(value.into_owned());
        if let Some(key) = key.strip_suffix("][]") {
            match values.entry(key).or_insert_with(|| Value::Array(Vec::new())) {
                Value::Array(list) => list.push(value),
                other => *other = Value::Array(vec![value]),
            }
        } else if let Some(key) = key.strip_suffix(']') {
            values.insert(key.to_owned(), value);
        }
    }
    values
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn values_are_read_from_their_namespace() {
        let query = "filters%5Bfrom%5D=2026-11-01&filters[status][]=paid&filters[status][]=refunded&from=x&page=2";
        assert_eq!(
            Value::Object(bracketed(query, "filters")),
            json!({ "from": "2026-11-01", "status": ["paid", "refunded"] })
        );
        assert!(bracketed("posts[page]=2", "filters").is_empty());
        assert_eq!(
            Value::Object(bracketed("fill[post_id]=12", "fill")),
            json!({ "post_id": "12" })
        );
    }
}
