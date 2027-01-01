use darling::FromMeta;
use darling::ast::NestedMeta;
use darling::util::{Flag, PreservedStrExpr};
use syn::{Expr, LitInt, LitStr, Path, Type};

use super::{Labels, Navigation, expr, navigation_structure, read};

pub(crate) struct StoreArgs {
    pub store: Type,
    pub policy: Path,
    pub user: Option<Path>,
    pub slug: Option<LitStr>,
    pub model_label: Option<Expr>,
    pub plural_model_label: Option<Expr>,
    pub navigation_label: Option<Expr>,
    pub navigation_icon: Option<Expr>,
    pub navigation_group: Option<Expr>,
    pub navigation_sort: Option<LitInt>,
    pub navigation_parent_item: Option<Type>,
    pub navigation_active_icon: Option<Expr>,
    pub navigation: bool,
    pub record_title_attribute: Option<Expr>,
    pub without_version_check: bool,
    pub without_activity_log: bool,
    pub max_content_width: Option<Expr>,
    pub without_sticky_form_actions: bool,
    pub autosave: Option<Expr>,
    pub cluster: Option<Path>,
    pub configuration: Option<Path>,
    pub simple: bool,
    pub without_create_page: bool,
    pub without_edit_page: bool,
    pub without_view_page: bool,
    pub requires_tenant_subscription: Option<bool>,
}

#[derive(FromMeta)]
struct StoreResourceArgs {
    store: Type,
    policy: Path,
    user: Option<Path>,
    slug: Option<LitStr>,
    record_title_attribute: Option<PreservedStrExpr>,
    max_content_width: Option<PreservedStrExpr>,
    autosave: Option<PreservedStrExpr>,
    cluster: Option<Path>,
    configuration: Option<Path>,
    requires_tenant_subscription: Option<bool>,
    simple: Flag,
    without_version_check: Flag,
    without_activity_log: Flag,
    without_sticky_form_actions: Flag,
    without_create_page: Flag,
    without_edit_page: Flag,
    without_view_page: Flag,
    #[darling(flatten)]
    labels: Labels<Navigation<()>>,
}

const MODEL_ARGUMENTS: [(&str, &str); 15] = [
    ("version", "a model's version column"),
    ("input", "a model's write hooks"),
    ("representation", "a model's records"),
    ("parent", "a model's relation to its parent"),
    ("parent_relationship", "a model's relation to its parent"),
    ("soft_deletes", "a model's deletion time"),
    ("database_transactions", "a model's database transaction"),
    ("without_projection", "a model's serialized record"),
    ("discussions", "a model's records"),
    ("restorable", "a model's writes"),
    ("globally_searchable_attributes", "a model's query"),
    ("global_search_results_limit", "a model's query"),
    ("global_search_sort", "a model's query"),
    ("split_global_search_terms", "a model's query"),
    ("rank_global_search_results", "a model's query"),
];

impl StoreArgs {
    // Before darling reads them, so that a model's own argument is refused with what a store needs instead.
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
            configuration,
            requires_tenant_subscription,
            simple,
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
        navigation_structure(
            navigation.parent_item.as_ref(),
            navigation.active_icon.as_ref(),
            (navigation.shown == Some(false)).then_some("`navigation = false` leaves out"),
            cluster.as_ref(),
        )?;
        Ok(Self {
            store,
            policy,
            user,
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
            configuration,
            simple: simple.is_present(),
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
        let stands_on = &store.store;
        assert_eq!(quote!(#stands_on).to_string(), "MediaStore");
        assert!(store.navigation_parent_item.is_some() && store.navigation_active_icon.is_some());
        let Ok(Declared::Store(store)) = declared(quote!(
            policy = MediaPolicy,
            store = MediaStore,
            configuration = Placement,
            simple
        )) else {
            panic!("a store-backed resource in its list's modals");
        };
        assert!(store.simple && store.configuration.is_some());
        let Ok(Declared::Store(store)) = declared(quote!(store = Folder<F>, policy = MediaPolicy)) else {
            panic!("a resource over a generic store");
        };
        let stands_on = &store.store;
        assert_eq!(quote!(#stands_on).to_string(), "Folder < F >");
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
        let input = error(quote!(store = MediaStore, policy = MediaPolicy, input = MediaInput));
        assert!(input.starts_with("`input` needs a model's write hooks"), "{input}");
        let view = error(quote!(store = MediaStore, policy = MediaPolicy, view = true));
        assert!(view.starts_with("Unknown field: `view`"), "{view}");
    }
}
