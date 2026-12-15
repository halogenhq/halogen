use darling::FromMeta;
use darling::ast::NestedMeta;
use darling::util::{Flag, PreservedStrExpr};
use syn::{Expr, LitInt, LitStr, Path};

use super::{Labels, Navigation, check_labels, expr, navigation_structure, read};

/// The arguments of `#[halogen::resource(store = MediaStore, ..)]`, a resource over a record store
/// rather than a model.
pub(crate) struct StoreArgs {
    pub store: Path,
    pub policy: Path,
    pub user: Path,
    pub slug: Option<LitStr>,
    /// A string or a catalog's key, as each label below.
    pub model_label: Option<Expr>,
    pub plural_model_label: Option<Expr>,
    pub navigation_label: Option<Expr>,
    /// An `Icon`, such as `Icon::Image`.
    pub navigation_icon: Option<Expr>,
    /// A value of the host's type of groups, such as `Desk::Newsroom`.
    pub navigation_group: Option<Expr>,
    /// The item's place in its group, an `i32`.
    pub navigation_sort: Option<LitInt>,
    /// The resource or the page whose item the resource's item nests under.
    pub navigation_parent_item: Option<Path>,
    /// An `Icon` in place of the item's icon while one of the resource's pages is open.
    pub navigation_active_icon: Option<Expr>,
    /// Whether the sidebar has an item for the resource.
    pub navigation: bool,
    /// The record's field that titles it, as `MediaFile::name`.
    pub record_title_attribute: Option<Expr>,
    /// Saves without checking that the record is still at the version the edit page showed.
    pub without_version_check: bool,
    /// Leaves the resource's writes out of the panel's activity log.
    pub without_activity_log: bool,
    /// A `Width` that bounds the content of the resource's pages.
    pub max_content_width: Option<Expr>,
    /// Keeps the create and edit forms' buttons below the forms.
    pub without_sticky_form_actions: bool,
    /// A `std::time::Duration` after which the edit page saves the form on its own.
    pub autosave: Option<Expr>,
    /// The `halogen::Cluster` that the resource joins.
    pub cluster: Option<Path>,
    /// Leaves the Create page out, for a store that doesn't create.
    pub without_create_page: bool,
    /// Leaves the Edit page out, for a store that doesn't update.
    pub without_edit_page: bool,
    /// Leaves the View page out.
    pub without_view_page: bool,
    /// Whether the resource needs the tenant's subscription, or else what the panel says.
    pub requires_tenant_subscription: Option<bool>,
}

/// `#[halogen::resource(store = .., ..)]`, as darling reads it.
#[derive(FromMeta)]
struct StoreResourceArgs {
    store: Path,
    policy: Path,
    user: Option<Path>,
    slug: Option<LitStr>,
    record_title_attribute: Option<PreservedStrExpr>,
    max_content_width: Option<PreservedStrExpr>,
    autosave: Option<PreservedStrExpr>,
    cluster: Option<Path>,
    requires_tenant_subscription: Option<bool>,
    without_version_check: Flag,
    without_activity_log: Flag,
    without_sticky_form_actions: Flag,
    without_create_page: Flag,
    without_edit_page: Flag,
    without_view_page: Flag,
    #[darling(flatten)]
    labels: Labels<Navigation<()>>,
}

/// The arguments of a resource over a model that a store-backed resource has no use for, with what
/// each needs.
const MODEL_ARGUMENTS: [(&str, &str); 14] = [
    ("version", "a model's version column"),
    ("input", "a model's write hooks"),
    ("parent", "a model's relation to its parent"),
    ("parent_relationship", "a model's relation to its parent"),
    ("soft_deletes", "a model's deletion time"),
    ("simple", "a model's list modals"),
    ("configuration", "a model's query scope"),
    ("database_transactions", "a model's database transaction"),
    ("without_projection", "a model's serialized record"),
    ("discussions", "a model's records"),
    ("globally_searchable_attributes", "a model's query"),
    ("global_search_results_limit", "a model's query"),
    ("global_search_sort", "a model's query"),
    ("split_global_search_terms", "a model's query"),
];

impl StoreArgs {
    /// The arguments `items` of a resource over a store, which refuse a model's own with what each
    /// needs, before darling reads them.
    pub(crate) fn from_items(items: &[NestedMeta]) -> syn::Result<Self> {
        for item in items {
            let NestedMeta::Meta(meta) = item else {
                continue;
            };
            let path = meta.path();
            if path.is_ident("model") {
                return Err(syn::Error::new_spanned(
                    path,
                    "a resource stands on a `model` or a `store`, not both: remove one of them",
                ));
            }
            if let Some((name, what)) = MODEL_ARGUMENTS.iter().find(|(name, _)| path.is_ident(name)) {
                return Err(syn::Error::new_spanned(
                    path,
                    format!("`{name}` needs {what}, which a store-backed resource has none of: remove it"),
                ));
            }
        }
        let StoreResourceArgs {
            store,
            policy,
            user,
            slug,
            record_title_attribute,
            max_content_width,
            autosave,
            cluster,
            requires_tenant_subscription,
            without_version_check,
            without_activity_log,
            without_sticky_form_actions,
            without_create_page,
            without_edit_page,
            without_view_page,
            labels,
        } = read(items)?;
        let Labels {
            model_label,
            plural_model_label,
            navigation_label,
            rest: navigation,
        } = labels;
        let (navigation, ()) = navigation.split()?;
        let (model_label, plural_model_label, navigation_label) =
            (expr(model_label), expr(plural_model_label), expr(navigation_label));
        check_labels(&model_label, &plural_model_label, Some(&navigation_label))?;
        navigation_structure(
            navigation.parent_item.as_ref(),
            navigation.active_icon.as_ref(),
            (navigation.shown == Some(false)).then_some("`navigation = false` leaves out"),
            cluster.as_ref(),
        )?;
        Ok(Self {
            store,
            policy,
            user: user.unwrap_or_else(|| syn::parse_quote!(crate::models::User)),
            slug,
            model_label,
            plural_model_label,
            navigation_label,
            navigation_icon: navigation.icon,
            navigation_group: navigation.group,
            navigation_sort: navigation.sort,
            navigation_parent_item: navigation.parent_item,
            navigation_active_icon: navigation.active_icon,
            navigation: navigation.shown.unwrap_or(true),
            record_title_attribute: expr(record_title_attribute),
            without_version_check: without_version_check.is_present(),
            without_activity_log: without_activity_log.is_present(),
            max_content_width: expr(max_content_width),
            without_sticky_form_actions: without_sticky_form_actions.is_present(),
            autosave: expr(autosave),
            cluster,
            without_create_page: without_create_page.is_present(),
            without_edit_page: without_edit_page.is_present(),
            without_view_page: without_view_page.is_present(),
            requires_tenant_subscription,
        })
    }
}

#[cfg(test)]
mod tests {
    use proc_macro2::TokenStream;
    use quote::quote;

    use super::*;
    use crate::args::Declared;

    fn declared(tokens: TokenStream) -> syn::Result<Declared> {
        Declared::parse(tokens)
    }

    #[test]
    fn a_store_argument_picks_the_store_form() {
        let Ok(Declared::Store(store)) = declared(quote!(
            policy = MediaPolicy,
            store = MediaStore,
            navigation_parent_item = PostResource,
            navigation_active_icon = Icon::FolderOpen
        )) else {
            panic!("a store-backed resource");
        };
        assert!(store.store.is_ident("MediaStore"));
        assert!(store.navigation_parent_item.is_some() && store.navigation_active_icon.is_some());
        assert!(matches!(
            declared(quote!(model = Post, policy = PostPolicy)),
            Ok(Declared::Model(_))
        ));
    }

    #[test]
    fn a_store_refuses_a_models_arguments() {
        let error = |tokens| match declared(tokens) {
            Err(error) => error.to_string(),
            Ok(_) => panic!("refused"),
        };
        let both = error(quote!(store = MediaStore, model = Media, policy = MediaPolicy));
        assert!(
            both.starts_with("a resource stands on a `model` or a `store`"),
            "{both}"
        );
        let version = error(quote!(
            store = MediaStore,
            policy = MediaPolicy,
            version = Media::version
        ));
        assert!(
            version.starts_with("`version` needs a model's version column"),
            "{version}"
        );
        let clustered = error(quote!(
            store = MediaStore,
            policy = MediaPolicy,
            cluster = WebsiteCluster,
            navigation_active_icon = Icon::Image
        ));
        assert!(clustered.contains("a member of `WebsiteCluster`"), "{clustered}");
        let view = error(quote!(store = MediaStore, policy = MediaPolicy, view = true));
        assert!(view.starts_with("Unknown field: `view`"), "{view}");
    }
}
