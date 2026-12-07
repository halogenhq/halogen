use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};
use syn::meta::ParseNestedMeta;
use syn::parse::Parser;
use syn::spanned::Spanned;
use syn::{
    Expr, ExprLit, FnArg, GenericArgument, ImplItem, ImplItemFn, ItemImpl, Lit, LitBool, LitInt, LitStr, Path,
    PathArguments, Type,
};

use crate::action::kebab;
use crate::resource::self_type;

const USAGE: &str = "expected `#[halogen::page(policy = SettingsPolicy::view)]`";

/// The arguments of `#[halogen::page(..)]`.
struct Args {
    policy: Path,
    user: Path,
    slug: Option<LitStr>,
    title: Option<LitStr>,
    navigation_label: Option<LitStr>,
    /// An `Icon`, such as `Icon::Settings`.
    navigation_icon: Option<Expr>,
    /// A value of the host's type of groups, such as `Desk::Newsroom`.
    navigation_group: Option<Expr>,
    navigation_sort: Option<LitInt>,
    /// Whether the sidebar has an item for the page.
    navigation: bool,
    /// A `Width`, such as `Width::Full`, that bounds the page's content.
    max_content_width: Option<Expr>,
}

impl Args {
    fn parse(tokens: TokenStream) -> syn::Result<Self> {
        let (mut policy, mut user, mut navigation_icon, mut navigation_group, mut navigation_sort, mut navigation) =
            (None, None, None, None, None, None);
        let mut max_content_width = None;
        let mut strings: [(&str, Option<LitStr>); 3] = [("slug", None), ("title", None), ("navigation_label", None)];
        let parser = syn::meta::parser(|meta: ParseNestedMeta| {
            fn set<T: syn::parse::Parse>(slot: &mut Option<T>, meta: &ParseNestedMeta) -> syn::Result<()> {
                if slot.is_some() {
                    return Err(meta.error("duplicate argument"));
                }
                *slot = Some(meta.value()?.parse()?);
                Ok(())
            }
            if meta.path.is_ident("policy") {
                return set(&mut policy, &meta);
            }
            if meta.path.is_ident("user") {
                return set(&mut user, &meta);
            }
            if meta.path.is_ident("navigation_icon") {
                set::<Expr>(&mut navigation_icon, &meta)?;
                if let Some(Expr::Lit(ExprLit { lit: Lit::Str(_), .. })) = &navigation_icon {
                    return Err(
                        meta.error("`navigation_icon` takes an `Icon`, such as `navigation_icon = Icon::Settings`")
                    );
                }
                return Ok(());
            }
            if meta.path.is_ident("navigation_group") {
                set::<Expr>(&mut navigation_group, &meta)?;
                navigation_group = navigation_group.take().map(crate::args::navigation_group).transpose()?;
                return Ok(());
            }
            if meta.path.is_ident("navigation_sort") {
                set::<LitInt>(&mut navigation_sort, &meta)
                    .map_err(|_| meta.error("`navigation_sort` takes an `i32`, such as `navigation_sort = 2`"))?;
                return navigation_sort
                    .as_ref()
                    .map_or(Ok(()), |sort| sort.base10_parse::<i32>().map(drop));
            }
            if meta.path.is_ident("max_content_width") {
                return set::<Expr>(&mut max_content_width, &meta);
            }
            if meta.path.is_ident("navigation") {
                return set::<LitBool>(&mut navigation, &meta)
                    .map_err(|_| meta.error("`navigation` takes `true` or `false`"));
            }
            for (name, slot) in &mut strings {
                if meta.path.is_ident(name) {
                    return set(slot, &meta);
                }
            }
            Err(meta.error(
                "unknown argument; expected `policy`, `user`, `slug`, `title`, `navigation_label`, `navigation_icon`, \
                 `navigation_group`, `navigation_sort`, `navigation` or `max_content_width`",
            ))
        });
        parser.parse2(tokens)?;
        let [slug, title, navigation_label] = strings.map(|(_, value)| value);
        Ok(Self {
            policy: policy.ok_or_else(|| syn::Error::new(Span::call_site(), format!("missing `policy`: {USAGE}")))?,
            user: user.unwrap_or_else(|| syn::parse_quote!(crate::models::User)),
            slug,
            title,
            navigation_label,
            navigation_icon,
            navigation_group,
            navigation_sort,
            navigation: navigation.is_none_or(|navigation| navigation.value),
            max_content_width,
        })
    }
}

/// Expands `#[halogen::page]`: declares the page's unit struct and implements `halogen::Page` for it
/// with the block's `components`, and its `mount` and `submit` when it has them.
pub fn expand(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let args = Args::parse(args)?;
    let block: ItemImpl = syn::parse2(item)?;
    let page = self_type(&block, "#[halogen::page]", "SettingsPage")?;
    let function = |name: &str| {
        block.items.iter().find_map(|item| match item {
            ImplItem::Fn(function) if function.sig.ident == name => Some(function),
            _ => None,
        })
    };
    let components = function("components").ok_or_else(|| {
        syn::Error::new_spanned(
            page,
            "`#[halogen::page]` needs `fn components(form: Form<Data>) -> Form<Data>` in this `impl`, where `Data` \
             derives `halogen::Input`, or is `()` for a page without fields",
        )
    })?;
    if let Some(asyncness) = components.sig.asyncness {
        return Err(syn::Error::new_spanned(
            asyncness,
            "`components` lays out the page rather than reading data, so it isn't `async`: read the data in `mount`",
        ));
    }
    let data = form_data(components)?;

    let call = |function: &ImplItemFn, arguments: TokenStream| {
        let name = &function.sig.ident;
        let call = quote_spanned!(function.sig.span()=> #page::#name(#arguments));
        match function.sig.asyncness {
            Some(_) => quote!(#call.await),
            None => call,
        }
    };
    let mount = function("mount").map(|mount| {
        let call = call(mount, quote!(user));
        quote! {
            async fn mount(user: &Self::User) -> ::laravel::Result<::core::option::Option<Self::Data>> {
                ::core::result::Result::Ok(::core::option::Option::Some(#call?))
            }
        }
    });
    // The badge may count records, so it may be `async`; the sidebar loads it after the page.
    let navigation_badge = function("navigation_badge").map(|badge| {
        let call = call(badge, quote!(user));
        quote! {
            fn navigation_badge(
                user: &Self::User,
            ) -> ::core::option::Option<
                impl ::core::future::Future<
                    Output = ::laravel::Result<::core::option::Option<::halogen::Badge>>,
                > + ::core::marker::Send,
            > {
                ::core::option::Option::Some(async move { #call })
            }
        }
    });
    let header_actions = function("header_actions").map(|actions| {
        let name = &actions.sig.ident;
        quote! {
            fn header_actions(
                actions: ::halogen::action::PageActions<Self>,
            ) -> ::halogen::action::PageActions<Self> {
                #page::#name(actions)
            }
        }
    });
    let submit = function("submit").map(|submit| {
        let call = call(submit, quote!(user, data));
        quote! {
            const HAS_SUBMIT: bool = true;

            async fn submit(user: &Self::User, data: Self::Data) -> ::laravel::Result<::halogen::ActionResult> {
                #call
            }
        }
    });
    // A policy method's decision: a `bool` or an `Access`, or a `laravel::Result` of either.
    let authorize_submit = function("authorize_submit").map(|authorize| {
        let call = call(authorize, quote!(user));
        quote! {
            async fn authorize_submit(user: &Self::User) -> ::laravel::Result<::laravel::auth::Access> {
                ::laravel::auth::Decision::into_access(#call)
            }
        }
    });
    let heading = |name: &str, output: TokenStream| {
        function(name).map(|function| {
            let ident = &function.sig.ident;
            quote! {
                fn #ident(user: &Self::User, data: ::core::option::Option<&Self::Data>) -> #output {
                    #page::#ident(user, data)
                }
            }
        })
    };
    let title_fn = heading("title", quote!(::std::string::String));
    let subheading = heading("subheading", quote!(::core::option::Option<::std::string::String>));
    let widgets = ["header_widgets", "footer_widgets"].map(|name| {
        function(name).map(|function| {
            let ident = &function.sig.ident;
            quote! {
                fn #ident(
                    widgets: ::halogen::widgets::Widgets<Self::User>,
                ) -> ::halogen::widgets::Widgets<Self::User> {
                    #page::#ident(widgets)
                }
            }
        })
    });
    let table = function("table").map(|table| {
        let ident = &table.sig.ident;
        quote! {
            fn #ident() -> ::core::option::Option<::halogen::PageTable<Self::User>> {
                ::core::option::Option::Some(#page::#ident())
            }
        }
    });

    let name = page.to_string();
    let base = name
        .strip_suffix("Page")
        .filter(|base| !base.is_empty())
        .unwrap_or(&name);
    let slug = args.slug.unwrap_or_else(|| LitStr::new(&kebab(base), page.span()));
    let title = args.title.unwrap_or_else(|| LitStr::new(&headline(base), page.span()));
    let navigation_label = args
        .navigation_label
        .map(|label| quote!(const NAVIGATION_LABEL: &'static str = #label;));
    let navigation_icon = args.navigation_icon.map(|icon| {
        quote_spanned!(icon.span()=>
            const NAVIGATION_ICON: ::core::option::Option<::halogen::Icon> = ::core::option::Option::Some(#icon);
        )
    });
    let navigation_group = args.navigation_group.map(|group| {
        quote_spanned!(group.span()=>
            const NAVIGATION_GROUP: ::core::option::Option<&'static (dyn ::halogen::HasLabel + ::core::marker::Sync)> =
                ::core::option::Option::Some(&#group);
        )
    });
    let navigation_sort = args
        .navigation_sort
        .map(|sort| quote!(const NAVIGATION_SORT: ::core::option::Option<i32> = ::core::option::Option::Some(#sort);));
    let max_content_width = args.max_content_width.map(|width| {
        quote_spanned!(width.span()=>
            const MAX_CONTENT_WIDTH: ::core::option::Option<::halogen::Width> = ::core::option::Option::Some(#width);
        )
    });
    let should_register_navigation = args.navigation;
    let (policy, user) = (&args.policy, &args.user);
    let authorize = quote_spanned! {policy.span()=>
        fn authorize(
            user: &Self::User,
        ) -> impl ::core::future::Future<Output = ::laravel::Result<::laravel::auth::Access>> + ::core::marker::Send {
            ::laravel::auth::Ability::check(#policy, ::core::option::Option::Some(user), ())
        }
    };

    Ok(quote! {
        #block

        pub struct #page;

        impl ::halogen::PanelPage for #page {
            type User = #user;

            const SLUG: &'static str = #slug;

            fn transaction<'a, T: ::core::marker::Send + 'a>(
                enabled: bool,
                write: ::core::pin::Pin<
                    ::std::boxed::Box<
                        dyn ::core::future::Future<Output = ::laravel::Result<T>> + ::core::marker::Send + 'a,
                    >,
                >,
            ) -> ::core::pin::Pin<
                ::std::boxed::Box<dyn ::core::future::Future<Output = ::laravel::Result<T>> + ::core::marker::Send + 'a>,
            > {
                if !enabled {
                    return write;
                }
                ::std::boxed::Box::pin(::laravel::db::transaction(async move |_| write.await))
            }
        }

        impl ::halogen::Page for #page {
            type Data = #data;

            const TITLE: &'static str = #title;
            const SHOULD_REGISTER_NAVIGATION: bool = #should_register_navigation;
            #navigation_label
            #navigation_icon
            #navigation_group
            #navigation_sort
            #max_content_width

            #authorize

            fn components(form: ::halogen::form::Form<Self::Data>) -> ::halogen::form::Form<Self::Data> {
                #page::components(form)
            }

            #mount
            #navigation_badge
            #header_actions
            #submit
            #authorize_submit
            #title_fn
            #subheading
            #(#widgets)*
            #table
        }
    })
}

/// The `Data` of `components(form: Form<Data>)`.
fn form_data(components: &ImplItemFn) -> syn::Result<&Type> {
    let error = |span: &dyn quote::ToTokens| {
        syn::Error::new_spanned(span, "expected `fn components(form: Form<Data>) -> Form<Data>`")
    };
    let Some(FnArg::Typed(argument)) = components.sig.inputs.first() else {
        return Err(error(&components.sig));
    };
    let Type::Path(form) = &*argument.ty else {
        return Err(error(&argument.ty));
    };
    let segment = form.path.segments.last().filter(|segment| segment.ident == "Form");
    match segment.map(|segment| &segment.arguments) {
        Some(PathArguments::AngleBracketed(arguments)) => match arguments.args.first() {
            Some(GenericArgument::Type(data)) if arguments.args.len() == 1 => Ok(data),
            _ => Err(error(&argument.ty)),
        },
        _ => Err(error(&argument.ty)),
    }
}

/// A type's name as words in title case, as Laravel's `Str::headline` writes it: `SiteSettings` is
/// "Site Settings".
fn headline(name: &str) -> String {
    let mut words = String::with_capacity(name.len() + 4);
    for (index, c) in name.trim_start_matches("r#").chars().enumerate() {
        if c.is_uppercase() && index > 0 {
            words.push(' ');
        }
        words.push(c);
    }
    words
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_derive_from_the_type() {
        assert_eq!(headline("SiteSettings"), "Site Settings");
        assert_eq!(kebab("SiteSettings"), "site-settings");
    }

    #[test]
    fn the_page_implements_its_functions() {
        let tokens = expand(
            quote!(slug = "settings", policy = SettingsPolicy::view),
            quote!(
                impl SettingsPage {
                    fn components(form: Form<Settings>) -> Form<Settings> {
                        form
                    }

                    async fn submit(user: &User, data: Settings) -> laravel::Result<ActionResult> {
                        Ok(ActionResult::none())
                    }
                }
            ),
        )
        .unwrap()
        .to_string();
        assert!(
            tokens.contains("impl :: halogen :: PanelPage for SettingsPage"),
            "{tokens}"
        );
        assert!(tokens.contains("impl :: halogen :: Page for SettingsPage"), "{tokens}");
        assert!(tokens.contains("type Data = Settings"), "{tokens}");
        assert!(tokens.contains("const HAS_SUBMIT : bool = true"), "{tokens}");
        assert!(!tokens.contains("fn mount"), "{tokens}");
        assert!(!tokens.contains("MAX_CONTENT_WIDTH"), "{tokens}");
    }

    #[test]
    fn the_page_forwards_its_capabilities_and_runs_its_writes_in_the_panels_transaction() {
        let tokens = expand(
            quote!(policy = SettingsPolicy::view),
            quote!(
                impl SettingsPage {
                    fn components(form: Form<Settings>) -> Form<Settings> {
                        form
                    }

                    fn authorize_submit(user: &User) -> Access {
                        SettingsPolicy::update(user)
                    }

                    fn subheading(_user: &User, _data: Option<&Settings>) -> Option<String> {
                        None
                    }

                    fn table() -> PageTable<User> {
                        PageTable::source(Report, Table::new())
                    }
                }
            ),
        )
        .unwrap()
        .to_string();
        assert!(
            tokens.contains(":: laravel :: auth :: Decision :: into_access (SettingsPage :: authorize_submit (user))"),
            "{tokens}"
        );
        assert!(tokens.contains("fn subheading"), "{tokens}");
        assert!(!tokens.contains("fn title"), "{tokens}");
        assert!(
            tokens.contains(":: core :: option :: Option :: Some (SettingsPage :: table ())"),
            "{tokens}"
        );
        assert!(tokens.contains(":: laravel :: db :: transaction"), "{tokens}");
    }

    #[test]
    fn the_page_sets_its_content_width() {
        let tokens = expand(
            quote!(policy = SettingsPolicy::view, max_content_width = Width::Full),
            quote!(
                impl SettingsPage {
                    fn components(form: Form<Settings>) -> Form<Settings> {
                        form
                    }
                }
            ),
        )
        .unwrap()
        .to_string();
        assert!(tokens.contains("const MAX_CONTENT_WIDTH"), "{tokens}");
        assert!(tokens.contains("Some (Width :: Full)"), "{tokens}");
    }

    #[test]
    fn components_must_take_a_form() {
        let error = expand(
            quote!(policy = SettingsPolicy::view),
            quote!(
                impl SettingsPage {
                    fn components(form: Table<Settings>) -> Table<Settings> {
                        form
                    }
                }
            ),
        )
        .unwrap_err();
        assert_eq!(
            error.to_string(),
            "expected `fn components(form: Form<Data>) -> Form<Data>`"
        );
    }
}
