use proc_macro2::{Span, TokenStream};
use syn::meta::ParseNestedMeta;
use syn::parse::Parser;
use syn::{Expr, ExprLit, Lit, LitBool, LitStr, Path};

/// The arguments of `#[halogen::resource(..)]`.
pub struct Args {
    pub model: Path,
    pub policy: Path,
    pub user: Path,
    pub slug: Option<LitStr>,
    pub model_label: Option<LitStr>,
    pub plural_model_label: Option<LitStr>,
    pub navigation_label: Option<LitStr>,
    /// An `Icon`, such as `Icon::Users`.
    pub navigation_icon: Option<Expr>,
    pub record_title_attribute: Option<LitStr>,
    /// Sends the pages whole records rather than the attributes they show.
    pub without_projection: bool,
    /// The policy has a `view` method, which authorizes the View page. Without it, `update` does.
    pub view: bool,
    /// Overrides the panel's `database_transactions()` for this resource's writes.
    pub database_transactions: Option<bool>,
}

const USAGE: &str = "expected `#[halogen::resource(model = Post, policy = PostPolicy)]`";

impl Args {
    pub fn parse(tokens: TokenStream) -> syn::Result<Self> {
        let (mut model, mut policy, mut user) = (None, None, None);
        let mut without_projection = false;
        let mut navigation_icon = None;
        let mut strings: [(&str, Option<LitStr>); 5] = [
            ("slug", None),
            ("model_label", None),
            ("plural_model_label", None),
            ("navigation_label", None),
            ("record_title_attribute", None),
        ];
        let mut bools: [(&str, Option<LitBool>); 2] = [("view", None), ("database_transactions", None)];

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
            if meta.path.is_ident("without_projection") {
                if without_projection {
                    return Err(meta.error("duplicate argument"));
                }
                if !meta.input.is_empty() && !meta.input.peek(syn::Token![,]) {
                    return Err(meta.error("`without_projection` takes no value"));
                }
                without_projection = true;
                return Ok(());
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
                 `navigation_label`, `navigation_icon`, `record_title_attribute`, `without_projection`, `view` or \
                 `database_transactions`",
            ))
        });
        parser.parse2(tokens)?;

        let missing = |name: &str| syn::Error::new(Span::call_site(), format!("missing `{name}`: {USAGE}"));
        let [
            slug,
            model_label,
            plural_model_label,
            navigation_label,
            record_title_attribute,
        ] = strings.map(|(_, value)| value);
        let [view, database_transactions] = bools.map(|(_, value)| value.map(|value| value.value));
        Ok(Self {
            model: model.ok_or_else(|| missing("model"))?,
            policy: policy.ok_or_else(|| missing("policy"))?,
            user: user.unwrap_or_else(|| syn::parse_quote!(crate::models::User)),
            slug,
            model_label,
            plural_model_label,
            navigation_label,
            navigation_icon,
            record_title_attribute,
            without_projection,
            view: view.unwrap_or(false),
            database_transactions,
        })
    }
}
