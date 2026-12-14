//! The URLs of a resource's pages.

use std::fmt;

use laravel::auth::Authenticatable;
use laravel::url::{self, RouteParam};
use serde::Serialize;
use serde_json::{Map, Value};

use crate::PanelId;
use crate::form::Operation;
use crate::http::handlers::dashboard;
use crate::panel::CURRENT_URL;
use crate::resource::key_segment;
use crate::tenancy;

/// The own URL of the request's panel, or of the panel of the request that dispatched the job.
fn current_panel_url() -> Option<String> {
    laravel::context::Context::current().and_then(|_| laravel::context::get_hidden::<String>(CURRENT_URL))
}

/// The absolute URL of `page` of the resource at `slug` in the request's panel, or else in the panel
/// [`Admin`](crate::Admin), which a resource's `index_url` and `record_url` give, so that a run's
/// redirect stays in the panel that ran it.
///
/// # Errors
///
/// Fails when no panel of the users `U` is registered.
pub fn current_url<U: Authenticatable + Serialize, K: RouteParam + ?Sized>(
    page: ResourcePage<'_, K>,
    slug: &str,
    simple: bool,
) -> laravel::Result<String> {
    page.current_url::<U>(slug, simple)
}

/// A page of a resource, with the record of the edit and View pages, `K`: its route key in a URL,
/// whose [`ResourcePage::url`] gives it, or the record itself where the resource reads it, as a
/// resource's `page_heading` hook and [`ModelResource::page_url`](crate::ModelResource::page_url) do.
/// `#[halogen::resource]` types the key as the model's route key, so that
/// `PostResource::url(ResourcePage::Edit(&post.id))` links to a post's edit page in the panel
/// [`Admin`](crate::Admin), `PostResource::url_in::<Write>(..)` to one in the panel `Write`, and a key
/// of another type doesn't compile.
pub enum ResourcePage<'a, K: ?Sized + 'a> {
    /// The list.
    Index,
    /// The create page.
    Create,
    /// The edit page of the record.
    Edit(&'a K),
    /// The View page of the record.
    View(&'a K),
}

// Written out, as a derive would bound `K` by `Clone` and `Debug`.
impl<K: ?Sized> Clone for ResourcePage<'_, K> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<K: ?Sized> Copy for ResourcePage<'_, K> {}

impl<K: ?Sized> fmt::Debug for ResourcePage<'_, K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Index => "Index",
            Self::Create => "Create",
            Self::Edit(_) => "Edit",
            Self::View(_) => "View",
        })
    }
}

impl<K: ?Sized> PartialEq for ResourcePage<'_, K> {
    /// Whether the two are the same page, whatever their records.
    fn eq(&self, other: &Self) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other)
    }
}

impl<'a, K: ?Sized> ResourcePage<'a, K> {
    /// The record page of `record` that `operation` opens: its View page to view it, and its edit
    /// page otherwise.
    pub(crate) fn of_record(operation: Operation, record: &'a K) -> Self {
        match operation {
            Operation::View => Self::View(record),
            _ => Self::Edit(record),
        }
    }

    /// The record of the edit or View page, or none for the list and the create page.
    pub fn record(&self) -> Option<&'a K> {
        match *self {
            Self::Index | Self::Create => None,
            Self::Edit(record) | Self::View(record) => Some(record),
        }
    }

    /// The same page of the record that `map` gives from this page's record, or the error that it
    /// returns.
    ///
    /// # Errors
    ///
    /// Fails as `map` fails.
    pub fn try_map<'b, T: ?Sized>(
        self,
        map: impl FnOnce(&'a K) -> laravel::Result<&'b T>,
    ) -> laravel::Result<ResourcePage<'b, T>> {
        Ok(match self {
            Self::Index => ResourcePage::Index,
            Self::Create => ResourcePage::Create,
            Self::Edit(record) => ResourcePage::Edit(map(record)?),
            Self::View(record) => ResourcePage::View(map(record)?),
        })
    }

    /// This page with its record's route key in place of the record, as `route_key` reads it, kept
    /// in `key`.
    pub(crate) fn by_route_key<'k>(
        self,
        key: &'k mut String,
        route_key: impl FnOnce(&K) -> laravel::Result<String>,
    ) -> laravel::Result<ResourcePage<'k, str>> {
        if let Some(record) = self.record() {
            *key = route_key(record)?;
        }
        Ok(match self {
            Self::Index => ResourcePage::Index,
            Self::Create => ResourcePage::Create,
            Self::Edit(_) => ResourcePage::Edit(key.as_str()),
            Self::View(_) => ResourcePage::View(key.as_str()),
        })
    }
}

impl<K: RouteParam + ?Sized> ResourcePage<'_, K> {
    /// The absolute URL of this page of the resource at `slug`, in the panel `P` of the users `U`: a
    /// path under the panel's, on its domain when it has one, `{cluster}/{slug}` for a resource of a
    /// cluster, whose routes answer under the panel's own path and every cluster's prefix alike. The
    /// key is one path segment however it reads.
    ///
    /// # Errors
    ///
    /// Fails when the panel `P` of the users `U` isn't registered.
    pub fn url<U: Authenticatable + Serialize, P: PanelId>(&self, slug: &str) -> laravel::Result<String> {
        let panel = match tenancy::current_url_in::<P>() {
            Some(tenant) => tenant,
            None => url::route(dashboard::show::<U, P>, ())?,
        };
        Ok(self.under(&panel, slug))
    }

    /// This page of the resource at `slug` under the panel whose own URL is `panel`.
    fn under(&self, panel: &str, slug: &str) -> String {
        let index = format!("{}/{slug}", panel.trim_end_matches('/'));
        match self {
            Self::Index => index,
            Self::Create => format!("{index}/create"),
            Self::Edit(key) => format!("{index}/{}/edit", key_segment(&key.to_route_param())),
            Self::View(key) => format!("{index}/{}", key_segment(&key.to_route_param())),
        }
    }

    /// The absolute URL of this page of the simple resource at `slug` in the panel `P`, whose list
    /// creates and edits its records in a modal and which has no create or edit page: the list, with
    /// `?create=1` for the create page and `?edit={key}` for a record's edit page, which open the
    /// modal.
    ///
    /// # Errors
    ///
    /// Fails when the panel `P` of the users `U` isn't registered.
    pub fn simple_url<U: Authenticatable + Serialize, P: PanelId>(&self, slug: &str) -> laravel::Result<String> {
        let modal = |name: &str, value: &str| -> laravel::Result<String> {
            let query = form_urlencoded::Serializer::new(String::new())
                .append_pair(name, value)
                .finish();
            Ok(format!("{}?{query}", ResourcePage::<K>::Index.url::<U, P>(slug)?))
        };
        match self {
            Self::Index | Self::View(_) => self.url::<U, P>(slug),
            Self::Create => modal("create", "1"),
            Self::Edit(key) => modal("edit", &key.to_route_param()),
        }
    }

    /// The absolute URL of this page of the resource at `slug` in the panel of the request, or of the
    /// request that dispatched the job, which a run's redirect and a notification's link follow, or
    /// else in the panel [`Admin`](crate::Admin): as [`url`](Self::url), or as
    /// [`simple_url`](Self::simple_url) for a `simple` resource.
    pub(crate) fn current_url<U: Authenticatable + Serialize>(
        &self,
        slug: &str,
        simple: bool,
    ) -> laravel::Result<String> {
        let Some(panel) = tenancy::current_url().or_else(current_panel_url) else {
            return match simple {
                true => self.simple_url::<U, crate::Admin>(slug),
                false => self.url::<U, crate::Admin>(slug),
            };
        };
        let modal = |name: &str, value: &str| {
            let query = form_urlencoded::Serializer::new(String::new())
                .append_pair(name, value)
                .finish();
            format!("{}?{query}", ResourcePage::<K>::Index.under(&panel, slug))
        };
        Ok(match (simple, self) {
            (true, Self::Create) => modal("create", "1"),
            (true, Self::Edit(key)) => modal("edit", &key.to_route_param()),
            _ => self.under(&panel, slug),
        })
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
