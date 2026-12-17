mod resource;
mod store;

use darling::FromMeta;
use darling::ast::NestedMeta;
use darling::util::{Flag, PreservedStrExpr};
use proc_macro2::{Punct, Spacing, TokenStream, TokenTree};
use syn::{Expr, ExprLit, Lit, LitInt, Path, Type};

pub(crate) use self::resource::{Args, GlobalColumn, title_column};
pub(crate) use self::store::StoreArgs;

pub(crate) enum Declared {
    Model(Box<Args>),
    Store(Box<StoreArgs>),
}

impl Declared {
    pub(crate) fn parse(tokens: TokenStream) -> syn::Result<Self> {
        let items = meta_list(tokens)?;
        let names_store = items
            .iter()
            .any(|item| matches!(item, NestedMeta::Meta(meta) if meta.path().is_ident("store")));
        if names_store {
            StoreArgs::from_items(&items).map(|args| Self::Store(Box::new(args)))
        } else {
            Args::from_items(&items).map(|args| Self::Model(Box::new(args)))
        }
    }
}

#[derive(FromMeta)]
pub(crate) struct Labels<R> {
    pub model_label: Option<PreservedStrExpr>,
    pub plural_model_label: Option<PreservedStrExpr>,
    pub navigation_label: Option<PreservedStrExpr>,
    #[darling(flatten)]
    pub rest: R,
}

#[derive(FromMeta)]
pub(crate) struct Navigation<R> {
    pub navigation_icon: Option<PreservedStrExpr>,
    pub navigation_active_icon: Option<PreservedStrExpr>,
    pub navigation_group: Option<PreservedStrExpr>,
    pub navigation_sort: Option<LitInt>,
    // `BoardResource<U>` isn't an expression, which darling's `Option` passes on to no `Type`, so `map` wraps one.
    #[darling(map = Some)]
    pub navigation_parent_item: Option<Type>,
    pub navigation: Option<bool>,
    #[darling(flatten)]
    pub rest: R,
}

#[derive(FromMeta)]
pub(crate) struct Tenancy {
    pub tenant: Option<Path>,
    pub tenant_ownership_relationship: Option<PreservedStrExpr>,
    pub without_tenant_scope: Flag,
    pub requires_tenant_subscription: Option<bool>,
}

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

pub(crate) struct NavigationItem {
    pub icon: Option<Expr>,
    pub active_icon: Option<Expr>,
    pub group: Option<Expr>,
    pub sort: Option<LitInt>,
    pub parent_item: Option<Type>,
    pub shown: Option<bool>,
}

impl<R> Navigation<R> {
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

pub(crate) fn read<T: FromMeta>(items: &[NestedMeta]) -> syn::Result<T> {
    T::from_list(items).map_err(syn::Error::from)
}

pub(crate) fn parse<T: FromMeta>(tokens: TokenStream) -> syn::Result<T> {
    read(&meta_list(tokens)?)
}

/// The attribute's items, as darling reads them, with a value that holds a comma between angle
/// brackets, as `store = TenantStore<Settings, Shop>`, kept whole as a turbofish, since darling
/// ends a value at its first comma.
pub(crate) fn meta_list(tokens: TokenStream) -> syn::Result<Vec<NestedMeta>> {
    let mut grouped = TokenStream::new();
    let (mut item, mut depth, mut nested_comma) = (Vec::new(), 0usize, false);
    let mut previous: Option<Punct> = None;
    for tree in tokens {
        if let TokenTree::Punct(punct) = &tree {
            let joined = previous
                .as_ref()
                .is_some_and(|before| before.spacing() == Spacing::Joint && matches!(before.as_char(), '-' | '='));
            match punct.as_char() {
                '<' => depth += 1,
                '>' if !joined => depth = depth.saturating_sub(1),
                ',' if depth > 0 => nested_comma = true,
                ',' => {
                    grouped.extend(whole(std::mem::take(&mut item), nested_comma));
                    grouped.extend([tree]);
                    nested_comma = false;
                    previous = None;
                    continue;
                }
                _ => {}
            }
            previous = Some(punct.clone());
        } else {
            previous = None;
        }
        item.push(tree);
    }
    grouped.extend(whole(item, nested_comma));
    NestedMeta::parse_meta_list(grouped)
}

// `key = Path<A, B>`, written `Path::<A, B>` when the arguments hold a comma: an expression, which syn
// reads whole, where `Path<A, B>` is a comparison that a comma ends. A type takes the turbofish too.
fn whole(item: Vec<TokenTree>, nested_comma: bool) -> Vec<TokenTree> {
    if !nested_comma {
        return item;
    }
    let mut written: Vec<TokenTree> = Vec::with_capacity(item.len() + 2);
    let (mut in_value, mut done) = (false, false);
    for tree in item {
        if let TokenTree::Punct(punct) = &tree {
            let after_colons = matches!(written.last(), Some(TokenTree::Punct(before)) if before.as_char() == ':');
            if in_value && !done && punct.as_char() == '<' && !after_colons {
                written
                    .extend([Punct::new(':', Spacing::Joint), Punct::new(':', Spacing::Alone)].map(TokenTree::Punct));
                done = true;
            }
            in_value |= punct.as_char() == '=' && punct.spacing() == Spacing::Alone;
        }
        written.push(tree);
    }
    written
}

// An expression, so that a misspelt icon doesn't compile.
pub(crate) fn icon(name: &str, icon: Expr) -> syn::Result<Expr> {
    if let Expr::Lit(ExprLit { lit: Lit::Str(_), .. }) = icon {
        return Err(syn::Error::new_spanned(
            icon,
            format!("`{name}` takes an `Icon`, such as `{name} = Icon::Users`"),
        ));
    }
    Ok(icon)
}

pub(crate) fn navigation_group(group: Expr) -> syn::Result<Expr> {
    if let Expr::Lit(ExprLit { lit: Lit::Str(_), .. }) = group {
        return Err(syn::Error::new_spanned(
            group,
            "`navigation_group` takes a group of the panel's type of groups, such as `navigation_group = Desk::Newsroom`, which `halogen::HasLabel` names",
        ));
    }
    Ok(group)
}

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

// Halogen derives neither label from a translation.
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

fn is_catalog_key(label: &Expr) -> bool {
    !matches!(label, Expr::Lit(ExprLit { lit: Lit::Str(_), .. }))
}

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
