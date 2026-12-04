use proc_macro2::{Span, TokenStream};
use syn::meta::ParseNestedMeta;
use syn::parse::Parser;
use syn::{Expr, ExprLit, Lit, LitBool, LitInt, LitStr, Path};

/// The arguments of `#[halogen::resource(..)]`.
pub struct Args {
    pub model: Path,
    /// The policy, which a relation manager has none of: its related resource's authorizes its records.
    pub policy: Option<Path>,
    pub user: Path,
    pub slug: Option<LitStr>,
    pub model_label: Option<LitStr>,
    pub plural_model_label: Option<LitStr>,
    pub navigation_label: Option<LitStr>,
    /// An `Icon`, such as `Icon::Users`.
    pub navigation_icon: Option<Expr>,
    /// The label of the sidebar group that the resource's item is in.
    /// A value of the host's type of groups, such as `Desk::Newsroom`.
    pub navigation_group: Option<Expr>,
    /// The item's place in its group, an `i32`.
    pub navigation_sort: Option<LitInt>,
    /// Whether the sidebar has an item for the resource.
    pub navigation: bool,
    pub record_title_attribute: Option<LitStr>,
    /// Sends the pages whole records rather than the attributes they show.
    pub without_projection: bool,
    /// The policy has a `view` method, which authorizes the View page. Without it, `update` does.
    pub view: bool,
    /// Overrides the panel's `database_transactions()` for this resource's writes.
    pub database_transactions: Option<bool>,
    /// The integer column, such as `Post::lock_version`, that versions the records, and that each
    /// save increments. Without it, `updated_at` does, or else a hash of the edit page's record.
    pub version: Option<Path>,
    /// Saves without checking that the record is still at the version the edit page showed.
    pub without_version_check: bool,
}

const USAGE: &str = "expected `#[halogen::resource(model = Post, policy = PostPolicy)]`";

impl Args {
    pub fn parse(tokens: TokenStream) -> syn::Result<Self> {
        let (mut model, mut policy, mut user, mut version) = (None, None, None, None);
        let (mut without_projection, mut without_version_check) = (false, false);
        let (mut navigation_icon, mut navigation_group, mut navigation_sort) = (None, None, None);
        let mut strings: [(&str, Option<LitStr>); 5] = [
            ("slug", None),
            ("model_label", None),
            ("plural_model_label", None),
            ("navigation_label", None),
            ("record_title_attribute", None),
        ];
        let mut bools: [(&str, Option<LitBool>); 3] =
            [("view", None), ("database_transactions", None), ("navigation", None)];

        let parser = syn::meta::parser(|meta: ParseNestedMeta| {
            let set = |slot: &mut Option<Path>, meta: &ParseNestedMeta| -> syn::Result<()> {
                if slot.is_some() {
                    return Err(meta.error("duplicate argument"));
                }
                *slot = Some(meta.value()?.parse()?);
                Ok(())
            };
            if meta.path.is_ident("model") {
                return set(&mut model, &meta);
            }
            if meta.path.is_ident("policy") {
                return set(&mut policy, &meta);
            }
            if meta.path.is_ident("user") {
                return set(&mut user, &meta);
            }
            if meta.path.is_ident("navigation_icon") {
                if navigation_icon.is_some() {
                    return Err(meta.error("duplicate argument"));
                }
                let icon: Expr = meta.value()?.parse()?;
                if let Expr::Lit(ExprLit { lit: Lit::Str(_), .. }) = icon {
                    return Err(syn::Error::new_spanned(
                        icon,
                        "`navigation_icon` takes an `Icon`, such as `navigation_icon = Icon::Users`",
                    ));
                }
                navigation_icon = Some(icon);
                return Ok(());
            }
            if meta.path.is_ident("navigation_group") {
                if navigation_group.is_some() {
                    return Err(meta.error("duplicate argument"));
                }
                navigation_group = Some(crate::args::navigation_group(meta.value()?.parse()?)?);
                return Ok(());
            }
            if meta.path.is_ident("navigation_sort") {
                if navigation_sort.is_some() {
                    return Err(meta.error("duplicate argument"));
                }
                let sort: LitInt = meta
                    .value()?
                    .parse()
                    .map_err(|_| meta.error("`navigation_sort` takes an `i32`, such as `navigation_sort = 2`"))?;
                sort.base10_parse::<i32>()?;
                navigation_sort = Some(sort);
                return Ok(());
            }
            if meta.path.is_ident("version") {
                return set(&mut version, &meta);
            }
            for (name, flag) in [
                ("without_projection", &mut without_projection),
                ("without_version_check", &mut without_version_check),
            ] {
                if meta.path.is_ident(name) {
                    if *flag {
                        return Err(meta.error("duplicate argument"));
                    }
                    if !meta.input.is_empty() && !meta.input.peek(syn::Token![,]) {
                        return Err(meta.error(format!("`{name}` takes no value")));
                    }
                    *flag = true;
                    return Ok(());
                }
            }
            for (name, slot) in &mut strings {
                if meta.path.is_ident(name) {
                    if slot.is_some() {
                        return Err(meta.error("duplicate argument"));
                    }
                    *slot = Some(meta.value()?.parse()?);
                    return Ok(());
                }
            }
            for (name, slot) in &mut bools {
                if meta.path.is_ident(name) {
                    if slot.is_some() {
                        return Err(meta.error("duplicate argument"));
                    }
                    *slot = Some(
                        meta.value()?
                            .parse()
                            .map_err(|_| meta.error(format!("`{name}` takes `true` or `false`")))?,
                    );
                    return Ok(());
                }
            }
            Err(meta.error(
                "unknown argument; expected `model`, `policy`, `user`, `slug`, `model_label`, `plural_model_label`, \
                 `navigation_label`, `navigation_icon`, `navigation_group`, `navigation_sort`, `navigation`, \
                 `record_title_attribute`, `without_projection`, `view`, `database_transactions`, `version` or \
                 `without_version_check`",
            ))
        });
        parser.parse2(tokens)?;
        if let (Some(version), true) = (&version, without_version_check) {
            return Err(syn::Error::new_spanned(
                version,
                "`version` names the column that versions the records, which `without_version_check` doesn't check: \
                 remove one of them",
            ));
        }

        let missing = |name: &str| syn::Error::new(Span::call_site(), format!("missing `{name}`: {USAGE}"));
        let [
            slug,
            model_label,
            plural_model_label,
            navigation_label,
            record_title_attribute,
        ] = strings.map(|(_, value)| value);
        let [view, database_transactions, navigation] = bools.map(|(_, value)| value.map(|value| value.value));
        Ok(Self {
            model: model.ok_or_else(|| missing("model"))?,
            policy: Some(policy.ok_or_else(|| missing("policy"))?),
            user: user.unwrap_or_else(|| syn::parse_quote!(crate::models::User)),
            slug,
            model_label,
            plural_model_label,
            navigation_label,
            navigation_icon,
            navigation_group,
            navigation_sort,
            navigation: navigation.unwrap_or(true),
            record_title_attribute,
            without_projection,
            view: view.unwrap_or(false),
            database_transactions,
            version,
            without_version_check,
        })
    }
}

/// The `navigation_group` argument, a value of the host's type of groups rather than its label, so
/// that a misspelt group doesn't compile.
pub fn navigation_group(group: Expr) -> syn::Result<Expr> {
    if let Expr::Lit(ExprLit { lit: Lit::Str(_), .. }) = group {
        return Err(syn::Error::new_spanned(
            group,
            "`navigation_group` takes a group of the panel's type of groups, such as `navigation_group = Desk::Newsroom`, which `halogen::HasLabel` names",
        ));
    }
    Ok(group)
}
