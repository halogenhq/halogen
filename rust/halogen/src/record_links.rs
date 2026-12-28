use serde_json::Value;

use crate::PanelUser;

/// A record of another resource as the panel names it to its user, which [`record_links`] gives.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct RecordLink {
    /// The record's title, or its route key without one.
    pub title: String,
    /// The name of one record of its resource, as in "blog post", in the request's locale.
    pub model_label: String,
    /// The URL of its edit page, or else of its View page, when `user` may open one.
    pub url: Option<String>,
}

/// For each of `keys`, the record of the model whose morph name is `morph`, as the resource of the request's panel names
/// it to `user`. A plugin shows the record that its own row belongs to with it, such as the owner of a file:
///
/// ```ignore
/// let owners = halogen::record_links(user, "meetup", &[json!(7)]).await?;
/// ```
///
/// None for a record that `user` may not view, or that is outside their query scope, and for a model that the panel has
/// no resource of, or only one nested under a parent record. One `in (..)` query reads them.
///
/// # Errors
///
/// Fails when no panel of the users `U` is registered, or the query or a policy does.
pub async fn record_links<U: PanelUser>(
    user: &U,
    morph: &str,
    keys: &[Value],
) -> laravel::Result<Vec<Option<RecordLink>>> {
    let panel = crate::panel::current::<U>().await?;
    match panel.unnested_resource_named(morph) {
        Some(resource) => resource.reads().viewable_links(user, keys).await,
        None => Ok(vec![None; keys.len()]),
    }
}
