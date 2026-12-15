//! The macros' arguments, read by darling into typed structs: a misspelt argument is darling's
//! "Unknown field" with its did-you-mean, a repeated one its "Duplicate field". The groups that
//! several macros share, labels, the navigation item and tenancy, are structs that each macro
//! flattens into its own, each ending its chain in the next group or in `()`.

mod resource;
mod store;

use darling::FromMeta;
use darling::ast::NestedMeta;
use darling::util::{Flag, PreservedStrExpr};
use proc_macro2::TokenStream;
use syn::{Expr, ExprLit, Lit, LitInt, Path, Type};

pub(crate) use self::resource::{Args, GlobalColumn, title_column};
pub(crate) use self::store::StoreArgs;

/// The arguments of `#[halogen::resource(..)]`: over a model, or over a record store when one of them
/// is `store = ..`.
pub(crate) enum Declared {
    Model(Box<Args>),
    Store(Box<StoreArgs>),
}

impl Declared {
    pub(crate) fn parse(tokens: TokenStream) -> syn::Result<Self> {
        let items = NestedMeta::parse_meta_list(tokens)?;
        let names_store = items
            .iter()
            .any(|item| matches!(item, NestedMeta::Meta(meta) if meta.path().is_ident("store")));
        match names_store {
            true => StoreArgs::from_items(&items).map(|args| Self::Store(Box::new(args))),
            false => Args::from_items(&items).map(|args| Self::Model(Box::new(args))),
        }
    }
}

/// The labels of a resource: words or a catalog's key each.
#[derive(FromMeta)]
pub(crate) struct Labels<R> {
    pub model_label: Option<PreservedStrExpr>,
    pub plural_model_label: Option<PreservedStrExpr>,
    pub navigation_label: Option<PreservedStrExpr>,
    #[darling(flatten)]
    pub rest: R,
}

/// The item of a resource or a page in the panel's navigation.
#[derive(FromMeta)]
pub(crate) struct Navigation<R> {
    /// An `Icon`, such as `Icon::Users`.
    pub navigation_icon: Option<PreservedStrExpr>,
    /// An `Icon` in place of the item's icon while one of its pages is open.
    pub navigation_active_icon: Option<PreservedStrExpr>,
    /// A value of the host's type of groups, such as `Desk::Newsroom`.
    pub navigation_group: Option<PreservedStrExpr>,
    /// The item's place in its group, an `i32`.
    pub navigation_sort: Option<LitInt>,
    /// The resource or the page whose item the item nests under, such as `PostResource`.
    // `BoardResource<U>` isn't an expression, which darling's `Option` passes on to no `Type`, so `map` wraps one.
    #[darling(map = Some)]
    pub navigation_parent_item: Option<Type>,
    /// Whether the sidebar has the item.
    pub navigation: Option<bool>,
    #[darling(flatten)]
    pub rest: R,
}

/// Whose a resource's records are in a panel with tenants.
#[derive(FromMeta)]
pub(crate) struct Tenancy {
    /// The tenants' model, `Publication` in `tenant = Publication`.
    pub tenant: Option<Path>,
    /// What holds a record's tenant, such as `Post::publication_id`.
    pub tenant_ownership_relationship: Option<PreservedStrExpr>,
    /// Every tenant shares the records.
    pub without_tenant_scope: Flag,
    /// Whether the pages need the tenant's subscription, against the panel's when `false`.
    pub requires_tenant_subscription: Option<bool>,
}

/// The `user = User` of a store derive's attribute, `crate::models::User` without it.
#[derive(FromMeta)]
pub(crate) struct UserArg {
    pub user: Option<Path>,
}

impl UserArg {
    pub(crate) fn user(&self) -> Path {
        self.user
            .clone()
            .unwrap_or_else(|| syn::parse_quote!(crate::models::User))
    }
}

/// A navigation item's arguments, checked: icons and groups are values rather than strings, and the
/// sort fits an `i32`.
pub(crate) struct NavigationItem {
    pub icon: Option<Expr>,
    pub active_icon: Option<Expr>,
    pub group: Option<Expr>,
    pub sort: Option<LitInt>,
    pub parent_item: Option<Type>,
    pub shown: Option<bool>,
}

impl<R> Navigation<R> {
    /// The checked item, and the arguments that the chain holds after it.
    pub(crate) fn split(self) -> syn::Result<(NavigationItem, R)> {
        if let Some(sort) = &self.navigation_sort {
            sort.base10_parse::<i32>()?;
        }
        let item = NavigationItem {
            icon: self
                .navigation_icon
                .map(|icon| self::icon("navigation_icon", icon.0))
                .transpose()?,
            active_icon: self
                .navigation_active_icon
                .map(|icon| self::icon("navigation_active_icon", icon.0))
                .transpose()?,
            group: self
                .navigation_group
                .map(|group| navigation_group(group.0))
                .transpose()?,
            sort: self.navigation_sort,
            parent_item: self.navigation_parent_item,
            shown: self.navigation,
        };
        Ok((item, self.rest))
    }
}

/// Reads `items` into `T`, with darling's errors as one compile error.
pub(crate) fn read<T: FromMeta>(items: &[NestedMeta]) -> syn::Result<T> {
    T::from_list(items).map_err(syn::Error::from)
}

/// Reads the arguments `tokens` of an attribute macro into `T`.
pub(crate) fn parse<T: FromMeta>(tokens: TokenStream) -> syn::Result<T> {
    read(&NestedMeta::parse_meta_list(tokens)?)
}

/// The icon argument `name`, such as `navigation_icon`, an `Icon` rather than its name, so that a
/// misspelt icon doesn't compile.
pub(crate) fn icon(name: &str, icon: Expr) -> syn::Result<Expr> {
    if let Expr::Lit(ExprLit { lit: Lit::Str(_), .. }) = icon {
        return Err(syn::Error::new_spanned(
            icon,
            format!("`{name}` takes an `Icon`, such as `{name} = Icon::Users`"),
        ));
    }
    Ok(icon)
}

/// The `navigation_group` argument, a value of the host's type of groups rather than its label, so
/// that a misspelt group doesn't compile.
pub(crate) fn navigation_group(group: Expr) -> syn::Result<Expr> {
    if let Expr::Lit(ExprLit { lit: Lit::Str(_), .. }) = group {
        return Err(syn::Error::new_spanned(
            group,
            "`navigation_group` takes a group of the panel's type of groups, such as `navigation_group = Desk::Newsroom`, which `halogen::HasLabel` names",
        ));
    }
    Ok(group)
}

/// Checks `navigation_parent_item` and `navigation_active_icon`, which shape the item of a resource or
/// a page in the panel's navigation: a declaration without an item, for the reason `hidden` says,
/// takes neither, and neither does a member of `cluster`, whose sub-navigation neither nests nor
/// changes its icons.
pub(crate) fn navigation_structure(
    parent: Option<&Type>,
    active_icon: Option<&Expr>,
    hidden: Option<&str>,
    cluster: Option<&Path>,
) -> syn::Result<()> {
    let set: [Option<(&dyn quote::ToTokens, &str)>; 2] = [
        parent.map(|parent| (parent as &dyn quote::ToTokens, "navigation_parent_item")),
        active_icon.map(|icon| (icon as &dyn quote::ToTokens, "navigation_active_icon")),
    ];
    for (tokens, name) in set.into_iter().flatten() {
        if let Some(hidden) = hidden {
            return Err(syn::Error::new_spanned(
                tokens,
                format!("`{name}` shapes a navigation item, which {hidden}: remove it"),
            ));
        }
        if let Some(cluster) = cluster {
            return Err(syn::Error::new_spanned(
                tokens,
                format!(
                    "`{name}` shapes an item of the panel's navigation, but a member of `{}` shows in the cluster's \
                     sub-navigation, which neither nests nor changes its icons: remove it",
                    quote::ToTokens::to_token_stream(cluster).to_string().replace(' ', "")
                ),
            ));
        }
    }
    Ok(())
}

/// Checks that a model label given as a catalog's key comes with its plural, and a plural given as one with the
/// navigation label, when `navigation` follows from it: Halogen derives neither from a translation.
pub(crate) fn check_labels(
    model: &Option<Expr>,
    plural: &Option<Expr>,
    navigation: Option<&Option<Expr>>,
) -> syn::Result<()> {
    if let (Some(model), None) = (model, plural)
        && is_catalog_key(model)
    {
        return Err(syn::Error::new_spanned(
            model,
            "a model label from a catalog derives no plural: give `plural_model_label` too",
        ));
    }
    if let (Some(plural), Some(None)) = (plural, navigation)
        && is_catalog_key(plural)
    {
        return Err(syn::Error::new_spanned(
            plural,
            "a plural model label from a catalog derives no navigation label: give `navigation_label` too",
        ));
    }
    Ok(())
}

/// Whether `label` is a catalog's key, such as `Portal::Draft`, rather than a string.
fn is_catalog_key(label: &Expr) -> bool {
    !matches!(label, Expr::Lit(ExprLit { lit: Lit::Str(_), .. }))
}

/// The expression of an optional label argument.
pub(crate) fn expr(value: Option<PreservedStrExpr>) -> Option<Expr> {
    value.map(|value| value.0)
}

#[cfg(test)]
mod tests {
    use quote::quote;

    use super::*;

    fn refused<T: FromMeta>(tokens: TokenStream) -> String {
        match parse::<T>(tokens) {
            Ok(_) => panic!("the arguments are refused"),
            Err(error) => error.to_string(),
        }
    }

    #[test]
    fn a_misspelt_argument_is_answered_with_the_one_it_is_closest_to() {
        let error = refused::<Navigation<()>>(quote!(navigation_icno = Icon::Users));
        assert_eq!(
            error,
            "Unknown field: `navigation_icno`. Did you mean `navigation_icon`?"
        );
    }

    #[test]
    fn a_flattened_group_suggests_the_names_of_the_whole_chain() {
        let error = refused::<Labels<Navigation<Tenancy>>>(quote!(tenent = Publication));
        assert_eq!(error, "Unknown field: `tenent`. Did you mean `tenant`?");
        let error = refused::<Labels<Navigation<Tenancy>>>(quote!(model_lable = "Post"));
        assert_eq!(error, "Unknown field: `model_lable`. Did you mean `model_label`?");
    }

    #[test]
    fn an_argument_given_twice_is_refused() {
        let error = refused::<Navigation<()>>(quote!(navigation_sort = 1, navigation_sort = 2));
        assert_eq!(error, "Duplicate field `navigation_sort`");
    }

    #[test]
    fn a_flag_takes_no_value() {
        let error = refused::<Tenancy>(quote!(without_tenant_scope = true));
        assert!(error.starts_with("Unexpected type"), "{error}");
        let flag = parse::<Tenancy>(quote!(without_tenant_scope)).unwrap();
        assert!(flag.without_tenant_scope.is_present());
    }

    #[test]
    fn a_label_keeps_its_string_literal() {
        let labels =
            parse::<Labels<()>>(quote!(model_label = "Article", plural_model_label = Forge::Articles)).unwrap();
        let model = expr(labels.model_label).unwrap();
        assert!(matches!(model, Expr::Lit(ExprLit { lit: Lit::Str(_), .. })));
        let plural = expr(labels.plural_model_label).unwrap();
        assert!(matches!(plural, Expr::Path(_)));
    }

    #[test]
    fn a_navigation_item_refuses_strings_for_its_icons_and_group() {
        let (item, ()) = parse::<Navigation<()>>(quote!(
            navigation_icon = Icon::Users,
            navigation_group = Desk::Newsroom,
            navigation_sort = 2
        ))
        .unwrap()
        .split()
        .unwrap();
        assert!(item.icon.is_some() && item.group.is_some() && item.sort.is_some());
        let icon = parse::<Navigation<()>>(quote!(navigation_icon = "users"))
            .unwrap()
            .split()
            .err()
            .expect("refused")
            .to_string();
        assert!(icon.contains("`navigation_icon` takes an `Icon`"), "{icon}");
        let group = parse::<Navigation<()>>(quote!(navigation_group = "Newsroom"))
            .unwrap()
            .split()
            .err()
            .expect("refused")
            .to_string();
        assert!(group.contains("`navigation_group` takes a group"), "{group}");
        let sort = refused::<Navigation<()>>(quote!(navigation_sort = "2"));
        assert!(sort.starts_with("Unexpected type"), "{sort}");
    }

    #[test]
    fn a_store_derive_takes_its_user() {
        let user = parse::<UserArg>(quote!(user = Staff)).unwrap();
        assert!(user.user().is_ident("Staff"));
        let user = parse::<UserArg>(TokenStream::new()).unwrap().user();
        assert_eq!(quote!(#user).to_string(), quote!(crate::models::User).to_string());
    }
}
