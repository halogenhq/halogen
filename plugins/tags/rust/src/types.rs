use std::sync::Arc;

/// The types of tags that the plugin keeps one set of for every tenant, which its provider registers from the first
/// panel's plugin.
#[derive(Clone, Default)]
pub(crate) struct SharedTypes(pub(crate) Arc<[Option<String>]>);

/// The type that the tags of `tag_type` are stored under for the request: under a tenant, `topic:Publication:3`, or
/// the tenant alone for the untyped tags, unless they are `shared` by every tenant, since Spatie's tags have no tenant
/// column.
pub(crate) fn stored(tag_type: Option<&str>, shared: bool) -> Option<String> {
    match (halogen::tenancy::id(), shared) {
        (Some(tenant), false) => Some(match tag_type {
            Some(tag_type) => format!("{tag_type}:{tenant}"),
            None => tenant,
        }),
        _ => tag_type.map(str::to_owned),
    }
}

/// Whether the plugin keeps one set of the tags of `tag_type` for every tenant.
pub(crate) async fn is_shared(tag_type: Option<&str>) -> bool {
    match laravel::resolve::<SharedTypes>().await {
        Ok(shared) => shared.0.iter().any(|shared| shared.as_deref() == tag_type),
        Err(_) => false,
    }
}
