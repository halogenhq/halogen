//! `#[halogen::page]` on an `impl halogen::Page` or an `impl halogen::RecordPage`: the attribute
//! declares the page's struct, implements a schema page's `halogen::PanelPage` from its arguments,
//! its user, slug, cluster, title and sidebar item, and adds to the `impl` what it derives from its
//! arguments and the `impl`'s names, its data, ability and settings, which the compiler checks with
//! the rest of the `impl` against the trait. A record page takes its slug, title and item of the
//! record's sub-navigation in its `impl`.

use halogen_schema::names;
use proc_macro2::{Span, TokenStream};
use quote::{ToTokens, quote, quote_spanned};
use syn::meta::ParseNestedMeta;
use syn::parse::Parser;
use syn::spanned::Spanned;
use syn::{
    Expr, FnArg, GenericArgument, ImplItem, ImplItemFn, ItemImpl, LitBool, LitInt, LitStr, Path, PathArguments, Type,
};

use crate::action::derived_id;
use crate::resource::generic_self_type;
use crate::resource::generics::unit_struct;

const USAGE: &str = "expected `#[halogen::page(policy = SettingsPolicy::view)]`";

/// The arguments of `#[halogen::page(..)]`.
struct Args {
    /// The policy method that authorizes the page: a schema page's is required, and a record page's
    /// takes the record.
    policy: Option<Path>,
    /// The `user` argument, which a page generic over the user takes from its parameter.
    user: Option<Path>,
    /// The resource whose records a record page shows.
    resource: Option<Path>,
    slug: Option<LitStr>,
    /// Words or a catalog's key, as `navigation_label`.
    title: Option<Expr>,
    navigation_label: Option<Expr>,
    /// An `Icon`, such as `Icon::Settings`.
    navigation_icon: Option<Expr>,
    /// A value of the host's type of groups, such as `Desk::Newsroom`.
    navigation_group: Option<Expr>,
    navigation_sort: Option<LitInt>,
    /// The resource or the page whose item the page's item nests under, such as `PostResource`.
    navigation_parent_item: Option<Path>,
    /// An `Icon` in place of the item's icon while the page is open.
    navigation_active_icon: Option<Expr>,
    /// Whether the sidebar has an item for the page.
    navigation: bool,
    /// A `Width`, such as `Width::Full`, that bounds the page's content.
    max_content_width: Option<Expr>,
    /// The `halogen::Cluster` that the page joins, such as `WebsiteCluster`.
    cluster: Option<Path>,
    /// Whether the page has a discussion.
    discussions: bool,
    /// Whether the page needs the tenant's subscription, or stays open under the panel's requirement.
    requires_tenant_subscription: Option<LitBool>,
}

impl Args {
    /// Parses the arguments of a schema page, or with `record`, of a record page.
    fn parse(tokens: TokenStream, record: bool) -> syn::Result<Self> {
        let (mut policy, mut user, mut navigation_icon, mut navigation_group, mut navigation_sort, mut navigation) =
            (None, None, None, None, None, None);
        let (mut max_content_width, mut resource, mut cluster) = (None, None, None);
        let (mut navigation_parent_item, mut navigation_active_icon): (Option<Path>, Option<Expr>) = (None, None);
        let mut discussions = false;
        let mut requires_tenant_subscription = None;
        let mut slug: Option<LitStr> = None;
        let mut labels: [(&str, Option<Expr>); 2] = [("title", None), ("navigation_label", None)];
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
            if meta.path.is_ident("resource") {
                return set(&mut resource, &meta);
            }
            if meta.path.is_ident("cluster") {
                return set(&mut cluster, &meta);
            }
            if meta.path.is_ident("navigation_parent_item") {
                return set(&mut navigation_parent_item, &meta);
            }
            if meta.path.is_ident("discussions") {
                if discussions {
                    return Err(meta.error("duplicate argument"));
                }
                discussions = true;
                return Ok(());
            }
            for (name, slot) in [
                ("navigation_icon", &mut navigation_icon),
                ("navigation_active_icon", &mut navigation_active_icon),
            ] {
                if meta.path.is_ident(name) {
                    set::<Expr>(slot, &meta)?;
                    *slot = slot.take().map(|icon| crate::args::icon(name, icon)).transpose()?;
                    return Ok(());
                }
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
            if meta.path.is_ident("requires_tenant_subscription") {
                return set::<LitBool>(&mut requires_tenant_subscription, &meta)
                    .map_err(|_| meta.error("`requires_tenant_subscription` takes `true` or `false`"));
            }
            if meta.path.is_ident("navigation") {
                return set::<LitBool>(&mut navigation, &meta)
                    .map_err(|_| meta.error("`navigation` takes `true` or `false`"));
            }
            if meta.path.is_ident("slug") {
                return set(&mut slug, &meta);
            }
            for (name, slot) in &mut labels {
                if meta.path.is_ident(name) {
                    return set(slot, &meta);
                }
            }
            Err(meta.error(
                "unknown argument; expected `policy`, `user`, `resource`, `slug`, `title`, \
                 `navigation_label`, `navigation_icon`, `navigation_group`, `navigation_sort`, \
                 `navigation_parent_item`, `navigation_active_icon`, `navigation`, `max_content_width`, `cluster`, \
                 `discussions` or `requires_tenant_subscription`",
            ))
        });
        parser.parse2(tokens)?;
        let [title, navigation_label] = labels.map(|(_, value)| value);
        if let Some(slug) = slug.as_ref().filter(|slug| !names::is_kebab(&slug.value())) {
            return Err(syn::Error::new_spanned(
                slug,
                "a page's slug is one path segment in kebab case, lowercase ASCII letters and digits joined by dashes, \
                 such as `site-settings`",
            ));
        }
        match (&resource, record) {
            (Some(_), true) if discussions => {
                return Err(syn::Error::new(
                    Span::call_site(),
                    "a record page takes no `discussions`: its record's discussion is the resource's, which \
                     `#[halogen::resource(.., discussions)]` gives",
                ));
            }
            (Some(_), true) if requires_tenant_subscription.is_some() => {
                return Err(syn::Error::new(
                    Span::call_site(),
                    "a record page needs the subscription that its resource needs, which \
                     `#[halogen::resource(.., requires_tenant_subscription = ..)]` sets",
                ));
            }
            (Some(_), true) => {
                let sidebar = [
                    ("user", user.is_some()),
                    ("cluster", cluster.is_some()),
                    ("navigation_group", navigation_group.is_some()),
                    ("navigation_sort", navigation_sort.is_some()),
                    ("navigation_parent_item", navigation_parent_item.is_some()),
                    ("navigation_active_icon", navigation_active_icon.is_some()),
                    ("navigation", navigation.is_some()),
                ];
                if let Some((name, _)) = sidebar.into_iter().find(|(_, set)| *set) {
                    return Err(syn::Error::new(
                        Span::call_site(),
                        format!(
                            "a record page shows in its record's sub-navigation rather than the sidebar, and its user \
                             is its resource's, so it takes no `{name}`"
                        ),
                    ));
                }
            }
            (None, true) => {
                return Err(syn::Error::new(
                    Span::call_site(),
                    "a record page names its resource: `#[halogen::page(resource = PostResource)]`",
                ));
            }
            (Some(resource), false) => {
                return Err(syn::Error::new_spanned(
                    resource,
                    "`resource` names the resource of a record page, an `impl halogen::RecordPage`",
                ));
            }
            (None, false) if policy.is_none() => {
                return Err(syn::Error::new(Span::call_site(), format!("missing `policy`: {USAGE}")));
            }
            (None, false) => crate::args::navigation_structure(
                navigation_parent_item.as_ref(),
                navigation_active_icon.as_ref(),
                navigation
                    .as_ref()
                    .is_some_and(|navigation| !navigation.value)
                    .then_some("`navigation = false` leaves out"),
                cluster.as_ref(),
            )?,
        }
        Ok(Self {
            policy,
            user,
            resource,
            slug,
            title,
            navigation_label,
            navigation_icon,
            navigation_group,
            navigation_sort,
            navigation_parent_item,
            navigation_active_icon,
            navigation: navigation.is_none_or(|navigation| navigation.value),
            max_content_width,
            cluster,
            discussions,
            requires_tenant_subscription,
        })
    }
}

/// Expands `#[halogen::page]` on `block`, an `impl halogen::Page` or `impl halogen::RecordPage`:
/// declares the page's unit struct, adds to the `impl` what the arguments and its names give, and
/// for a schema page implements `halogen::PanelPage`, which holds its title and sidebar item. A page
/// generic over the host's user, as `impl<U: BoardUser> halogen::Page for BoardPage<U>` is, declares
/// its struct with the block's generics, and its `PanelPage` takes them too.
pub(crate) fn expand(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let mut block: ItemImpl = syn::parse2(item)?;
    let record = matches!(
        &block.trait_,
        Some((None, path, _)) if path.segments.last().is_some_and(|segment| segment.ident == "RecordPage")
    );
    let hooks = if record { "RecordPage" } else { "Page" };
    let args = Args::parse(args, record)?;
    let (page, user_parameter) = generic_self_type(&block, "#[halogen::page]", hooks, "SettingsPage")?;
    let page = page.clone();
    if !record {
        panel_page_items_stay_out(&block)?;
    }
    let user = match (&user_parameter, &args.user) {
        (Some(parameter), Some(user)) => {
            return Err(syn::Error::new_spanned(
                user,
                format!(
                    "a page generic over the host's user takes its user from its parameter `{}`: remove `user`",
                    parameter.declared
                ),
            ));
        }
        (Some(parameter), None) => parameter.declared.clone().into(),
        (None, Some(user)) => user.clone(),
        (None, None) => syn::parse_quote!(crate::models::User),
    };
    let added = added_items(&args, &block, &page, record)?;
    block.items.extend(added);
    let declared = unit_struct(&page, user_parameter.as_ref());
    if record {
        return Ok(quote!(#declared #block));
    }
    let slug = slug(&args, &page)?;
    let items = panel_items(&args, &page);
    let (generics, self_ty) = (&block.generics, &block.self_ty);
    let where_clause = &generics.where_clause;
    Ok(quote! {
        #declared

        impl #generics ::halogen::PanelPage for #self_ty #where_clause {
            type User = #user;

            const SLUG: &'static str = #slug;
            #items
        }

        #block
    })
}

/// Refuses a schema page's `fn title` or `fn navigation_label` in its `impl Page`: each is an item
/// of the page's `PanelPage`, which its argument sets.
fn panel_page_items_stay_out(block: &ItemImpl) -> syn::Result<()> {
    for item in &block.items {
        let ImplItem::Fn(function) = item else {
            continue;
        };
        let name = function.sig.ident.to_string();
        if matches!(name.as_str(), "title" | "navigation_label") {
            return Err(syn::Error::new_spanned(
                &function.sig.ident,
                format!("`{name}` is the page's `PanelPage` item: set it with `{name} = ..` on `#[halogen::page]`"),
            ));
        }
    }
    Ok(())
}

/// The items of a schema page's `PanelPage` besides its user and slug: its cluster, its title, the
/// argument or else the type's name in words, and its sidebar item's settings.
fn panel_items(args: &Args, page: &syn::Ident) -> TokenStream {
    let cluster = args.cluster.as_ref().map(|cluster| {
        quote_spanned!(cluster.span()=>
            const CLUSTER: ::core::option::Option<::halogen::cluster::ClusterInfo> =
                ::core::option::Option::Some(::halogen::cluster::ClusterInfo::of::<#cluster>());
        )
    });
    let title = title(args, page);
    let navigation_label = navigation_label(args);
    let navigation_icon = navigation_icon(args);
    let navigation_group = args.navigation_group.as_ref().map(|group| {
        quote_spanned!(group.span()=>
            fn navigation_group() -> ::core::option::Option<::halogen::i18n::Label> {
                ::core::option::Option::Some(::core::convert::Into::into(#group))
            }
        )
    });
    let navigation_sort = args
        .navigation_sort
        .as_ref()
        .map(|sort| quote!(const NAVIGATION_SORT: ::core::option::Option<i32> = ::core::option::Option::Some(#sort);));
    let navigation_parent_item = args.navigation_parent_item.as_ref().map(|parent| {
        quote_spanned!(parent.span()=>
            const NAVIGATION_PARENT_ITEM: ::core::option::Option<::halogen::NavigationParent> =
                ::core::option::Option::Some(::halogen::NavigationParent::of::<#parent>());
        )
    });
    let navigation_active_icon = args.navigation_active_icon.as_ref().map(|icon| {
        quote_spanned!(icon.span()=>
            const NAVIGATION_ACTIVE_ICON: ::core::option::Option<::halogen::Icon> = ::core::option::Option::Some(#icon);
        )
    });
    let hidden = (!args.navigation).then(|| {
        quote!(
            const SHOULD_REGISTER_NAVIGATION: bool = false;
        )
    });
    quote! {
        #cluster
        #navigation_icon
        #navigation_group
        #navigation_sort
        #navigation_parent_item
        #navigation_active_icon
        #hidden
        #title
        #navigation_label
    }
}

/// `fn title()`: the `title` argument, words or a catalog's key, or else the type's name without
/// `Page` in words.
fn title(args: &Args, page: &syn::Ident) -> TokenStream {
    let title = match &args.title {
        Some(title) => title.to_token_stream(),
        None => LitStr::new(&names::headline(&base_name(page)), page.span()).to_token_stream(),
    };
    quote! {
        fn title() -> ::halogen::i18n::Label {
            ::core::convert::Into::into(#title)
        }
    }
}

/// `fn navigation_label()` from the `navigation_label` argument, if it has one.
fn navigation_label(args: &Args) -> Option<TokenStream> {
    args.navigation_label.as_ref().map(|label| {
        quote! {
            fn navigation_label() -> ::halogen::i18n::Label {
                ::core::convert::Into::into(#label)
            }
        }
    })
}

/// `NAVIGATION_ICON` from the `navigation_icon` argument, if it has one.
fn navigation_icon(args: &Args) -> Option<TokenStream> {
    args.navigation_icon.as_ref().map(|icon| {
        quote_spanned!(icon.span()=>
            const NAVIGATION_ICON: ::core::option::Option<::halogen::Icon> = ::core::option::Option::Some(#icon);
        )
    })
}

/// The page's slug: the argument, or else the type's name without `Page` in kebab case.
fn slug(args: &Args, page: &syn::Ident) -> syn::Result<LitStr> {
    match &args.slug {
        Some(slug) => Ok(slug.clone()),
        None => derived_id(page, "halogen::page", "slug", &base_name(page)),
    }
}

/// The type's name without `Page`, which the slug and the title derive from.
fn base_name(page: &syn::Ident) -> String {
    let name = page.to_string();
    match name.strip_suffix("Page").filter(|base| !base.is_empty()) {
        Some(base) => base.to_owned(),
        None => name,
    }
}

/// What the attribute adds to the `impl` of `page`: its data unless the `impl` writes it, the
/// settings that its arguments give, the ability and `authorize` that `policy` names, and
/// `HAS_SUBMIT` with `submit`. A record page also takes its resource, its slug, its title unless the
/// `impl` writes it and its item of the record's sub-navigation, and a schema page its subscription
/// and its discussion.
fn added_items(args: &Args, block: &ItemImpl, page: &syn::Ident, record: bool) -> syn::Result<Vec<ImplItem>> {
    let function = |name: &str| {
        block.items.iter().find_map(|item| match item {
            ImplItem::Fn(function) if function.sig.ident == name => Some(function),
            _ => None,
        })
    };
    let declares_type = |name: &str| {
        block
            .items
            .iter()
            .any(|item| matches!(item, ImplItem::Type(declared) if declared.ident == name))
    };
    let data = match declares_type("Data") {
        true => None,
        false => {
            let components = function("components").ok_or_else(|| {
                syn::Error::new_spanned(
                    page,
                    "`#[halogen::page]` needs `fn components(form: Form<Data>) -> Form<Data>` in this `impl`, where \
                     `Data` derives `halogen::Input`, or is `()` for a page without fields",
                )
            })?;
            let data = form_data(components)?;
            Some(quote!(type Data = #data;))
        }
    };
    let max_content_width = args.max_content_width.as_ref().map(|width| {
        quote_spanned!(width.span()=>
            const MAX_CONTENT_WIDTH: ::core::option::Option<::halogen::Width> = ::core::option::Option::Some(#width);
        )
    });
    let has_submit = function("submit").map(|_| {
        quote!(
            const HAS_SUBMIT: bool = true;
        )
    });
    let common = quote!(#data #max_content_width #has_submit);
    let items = match (record, &args.resource) {
        (true, Some(resource)) => {
            let slug = slug(args, page)?;
            let title = function("title").is_none().then(|| title(args, page));
            let navigation_label = navigation_label(args);
            let navigation_icon = navigation_icon(args);
            let authorize = args.policy.as_ref().map(|policy| {
                quote_spanned! {policy.span()=>
                    fn authorize(
                        user: &<#resource as ::halogen::ModelResource>::User,
                        record: &<#resource as ::halogen::ModelResource>::Model,
                    ) -> impl ::core::future::Future<Output = ::laravel::Result<::laravel::auth::Access>> + ::core::marker::Send {
                        ::laravel::auth::Ability::check(#policy, ::core::option::Option::Some(user), record)
                    }
                }
            });
            quote! {
                type Resource = #resource;
                const SLUG: &'static str = #slug;
                #common
                #navigation_icon
                #title
                #navigation_label
                #authorize
            }
        }
        _ => schema_items(args, common),
    };
    Ok(syn::parse2::<ItemImpl>(quote!(impl Page { #items }))?.items)
}

/// What a schema page adds to `common`: its subscription, its discussion and the ability that its
/// policy names.
fn schema_items(args: &Args, common: TokenStream) -> TokenStream {
    let requires_tenant_subscription = args.requires_tenant_subscription.as_ref().map(|required| {
        quote_spanned!(required.span()=>
            const REQUIRES_TENANT_SUBSCRIPTION: ::core::option::Option<bool> = ::core::option::Option::Some(#required);
        )
    });
    let discussions = args.discussions.then(|| {
        quote!(
            const HAS_DISCUSSIONS: bool = true;
        )
    });
    let policy = args
        .policy
        .as_ref()
        .expect("`Args::parse` requires a schema page's policy");
    // A policy method's path, `SettingsPolicy::view`, names the ability that the panel's
    // `authorize_with` hooks answer for first and that `AnyPanel::abilities` lists.
    let authorize = match ability_names(policy) {
        Some((policy_name, method)) => quote_spanned! {policy.span()=>
            const ABILITY: ::core::option::Option<::halogen::PolicyAbility> =
                ::core::option::Option::Some(::halogen::PolicyAbility::new(#policy_name, #method));

            fn authorize(
                user: &Self::User,
            ) -> impl ::core::future::Future<Output = ::laravel::Result<::laravel::auth::Access>> + ::core::marker::Send {
                ::halogen::macro_support::hooked(
                    ::halogen::PolicyAbility::new(#policy_name, #method),
                    ::core::option::Option::Some(user),
                    ::std::boxed::Box::pin(::laravel::auth::Ability::check(#policy, ::core::option::Option::Some(user), ())),
                )
            }
        },
        None => quote_spanned! {policy.span()=>
            fn authorize(
                user: &Self::User,
            ) -> impl ::core::future::Future<Output = ::laravel::Result<::laravel::auth::Access>> + ::core::marker::Send {
                ::laravel::auth::Ability::check(#policy, ::core::option::Option::Some(user), ())
            }
        },
    };
    quote! {
        #common
        #requires_tenant_subscription
        #discussions
        #authorize
    }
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

/// The policy's name and the method's of a policy method's path, `("SettingsPolicy", "view")` for
/// `SettingsPolicy::view`: none for a path of one segment, a function that names no policy.
fn ability_names(policy: &Path) -> Option<(String, String)> {
    let mut segments = policy.segments.iter().rev();
    let method = segments.next()?.ident.to_string();
    let policy = segments.next()?.ident.to_string();
    Some((policy, method))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_attribute_adds_what_its_arguments_and_the_impls_names_give() {
        let tokens = expand(
            quote!(slug = "settings", policy = SettingsPolicy::view),
            quote!(
                impl halogen::Page for SettingsPage {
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
        let (panel_page, page) = tokens.split_once("impl halogen :: Page for SettingsPage").unwrap();
        for expected in [
            "pub struct SettingsPage ;",
            "impl :: halogen :: PanelPage for SettingsPage",
            "type User = crate :: models :: User ;",
            "const SLUG : & 'static str = \"settings\" ;",
            "fn title () -> :: halogen :: i18n :: Label",
            "\"Settings\"",
        ] {
            assert!(panel_page.contains(expected), "{expected} in {panel_page}");
        }
        for expected in ["type Data = Settings ;", "const HAS_SUBMIT : bool = true ;"] {
            assert!(page.contains(expected), "{expected} in {page}");
        }
        assert!(!page.contains("fn title"), "{page}");
        assert!(!tokens.contains("SHOULD_REGISTER_NAVIGATION"), "{tokens}");
        assert!(!tokens.contains("fn mount"), "{tokens}");
        assert!(!tokens.contains("MAX_CONTENT_WIDTH"), "{tokens}");
        assert!(!tokens.contains("transaction"), "{tokens}");

        let inherent = expand(
            quote!(policy = SettingsPolicy::view),
            quote!(impl SettingsPage { fn components(form: Form<()>) -> Form<()> { form } }),
        )
        .unwrap_err()
        .to_string();
        assert_eq!(
            inherent,
            "`#[halogen::page]` goes on an `impl` of `halogen::Page`, as `impl halogen::Page for SettingsPage`"
        );
    }

    #[test]
    fn the_impls_own_data_stands() {
        let tokens = expand(
            quote!(policy = SettingsPolicy::view),
            quote!(
                impl halogen::Page for SettingsPage {
                    type Data = Settings;

                    fn components(form: Form<Settings>) -> Form<Settings> {
                        form
                    }
                }
            ),
        )
        .unwrap()
        .to_string();
        assert_eq!(tokens.matches("type Data").count(), 1, "{tokens}");
    }

    #[test]
    fn a_schema_pages_title_is_an_argument() {
        let tokens = expand(
            quote!(
                policy = SettingsPolicy::view,
                title = Forge::SiteSettings,
                navigation_label = "Site",
                navigation_icon = Icon::Settings,
                navigation_group = Desk::Administration,
                navigation_sort = 2,
                navigation = false
            ),
            quote!(
                impl halogen::Page for SettingsPage {
                    fn components(form: Form<()>) -> Form<()> {
                        form
                    }
                }
            ),
        )
        .unwrap()
        .to_string();
        let (panel_page, page) = tokens.split_once("impl halogen :: Page for SettingsPage").unwrap();
        for expected in [
            ":: core :: convert :: Into :: into (Forge :: SiteSettings)",
            "fn navigation_label () -> :: halogen :: i18n :: Label",
            "const NAVIGATION_ICON : :: core :: option :: Option < :: halogen :: Icon > = :: core :: option :: \
             Option :: Some (Icon :: Settings)",
            ":: core :: option :: Option :: Some (:: core :: convert :: Into :: into (Desk :: Administration))",
            "const NAVIGATION_SORT",
            "const SHOULD_REGISTER_NAVIGATION : bool = false ;",
        ] {
            assert!(panel_page.contains(expected), "{expected} in {panel_page}");
        }
        assert!(!page.contains("NAVIGATION"), "{page}");

        for name in ["title", "navigation_label"] {
            let function = syn::Ident::new(name, Span::call_site());
            let error = expand(
                quote!(policy = SettingsPolicy::view),
                quote!(
                    impl halogen::Page for SettingsPage {
                        fn #function() -> Label {
                            Label::from("Site settings")
                        }

                        fn components(form: Form<()>) -> Form<()> {
                            form
                        }
                    }
                ),
            )
            .unwrap_err()
            .to_string();
            assert_eq!(
                error,
                format!("`{name}` is the page's `PanelPage` item: set it with `{name} = ..` on `#[halogen::page]`")
            );
        }
    }

    #[test]
    fn the_page_names_its_policys_ability_which_the_panels_hooks_answer_first() {
        let page = quote!(
            impl halogen::Page for SettingsPage {
                fn components(form: Form<()>) -> Form<()> {
                    form
                }
            }
        );
        let tokens = expand(quote!(policy = policies::SettingsPolicy::view), page.clone())
            .unwrap()
            .to_string();
        assert!(
            tokens.contains(
                "const ABILITY : :: core :: option :: Option < :: halogen :: PolicyAbility > = :: core :: option :: \
                 Option :: Some (:: halogen :: PolicyAbility :: new (\"SettingsPolicy\" , \"view\"))"
            ),
            "{tokens}"
        );
        assert!(tokens.contains(":: halogen :: macro_support :: hooked"), "{tokens}");

        // A function of one segment names no policy, so no hook answers for it.
        let tokens = expand(quote!(policy = can_view_settings), page).unwrap().to_string();
        assert!(!tokens.contains("ABILITY"), "{tokens}");
        assert!(!tokens.contains("hooked"), "{tokens}");
    }

    #[test]
    fn a_page_generic_over_the_user_takes_its_parameter() {
        let tokens = expand(
            quote!(policy = BoardPolicy::view),
            quote!(
                impl<U: BoardUser> halogen::Page for BoardPage<U> {
                    fn components(form: Form<Settings>) -> Form<Settings> {
                        form
                    }
                }
            ),
        )
        .unwrap()
        .to_string();
        for expected in [
            "pub struct BoardPage < U : BoardUser > (:: core :: marker :: PhantomData < fn () -> U >) ;",
            "impl < U : BoardUser > :: halogen :: PanelPage for BoardPage < U >",
            "type User = U ;",
            "impl < U : BoardUser > halogen :: Page for BoardPage < U >",
        ] {
            assert!(tokens.contains(expected), "{expected} in {tokens}");
        }

        let record = expand(
            quote!(resource = BoardResource<U>),
            quote!(
                impl<U: BoardUser> halogen::RecordPage for BoardHeadingPage<U> {
                    fn components(form: Form<Heading>) -> Form<Heading> {
                        form
                    }

                    async fn mount(user: &U, board: &Board) -> laravel::Result<Heading> {
                        Ok(Heading::default())
                    }
                }
            ),
        )
        .unwrap()
        .to_string();
        assert!(
            record.contains("impl < U : BoardUser > halogen :: RecordPage for BoardHeadingPage < U >"),
            "{record}"
        );
        assert!(record.contains("type Resource = BoardResource < U >"), "{record}");

        let user = expand(
            quote!(policy = BoardPolicy::view, user = User),
            quote!(
                impl<U: BoardUser> halogen::Page for BoardPage<U> {
                    fn components(form: Form<()>) -> Form<()> {
                        form
                    }
                }
            ),
        )
        .unwrap_err()
        .to_string();
        assert!(user.contains("takes its user from its parameter `U`"), "{user}");
    }

    #[test]
    fn the_page_joins_its_cluster() {
        let tokens = expand(
            quote!(policy = SettingsPolicy::view, cluster = WebsiteCluster),
            quote!(
                impl halogen::Page for SettingsPage {
                    fn components(form: Form<Settings>) -> Form<Settings> {
                        form
                    }
                }
            ),
        )
        .unwrap()
        .to_string();
        assert!(
            tokens.contains(":: halogen :: cluster :: ClusterInfo :: of :: < WebsiteCluster > ()"),
            "{tokens}"
        );
        let record = expand(
            quote!(resource = PostResource, cluster = WebsiteCluster),
            quote!(impl halogen::RecordPage for SeoPreviewPage { fn components(form: Form<SearchListing>) -> Form<SearchListing> { form } }),
        )
        .unwrap_err()
        .to_string();
        assert!(record.contains("takes no `cluster`"), "{record}");
    }

    #[test]
    fn the_page_nests_its_item_under_its_parent_with_an_icon_of_its_own_while_active() {
        let page = quote!(
            impl halogen::Page for AgendaPage {
                fn components(form: Form<()>) -> Form<()> {
                    form
                }
            }
        );
        let tokens = expand(
            quote!(
                policy = AgendaPolicy::view,
                navigation_parent_item = CalendarPage,
                navigation_active_icon = Icon::CalendarCheck
            ),
            page.clone(),
        )
        .unwrap()
        .to_string();
        assert!(
            tokens.contains(
                "const NAVIGATION_PARENT_ITEM : :: core :: option :: Option < :: halogen :: NavigationParent > = :: \
                 core :: option :: Option :: Some (:: halogen :: NavigationParent :: of :: < CalendarPage > ())"
            ),
            "{tokens}"
        );
        assert!(
            tokens.contains(
                "const NAVIGATION_ACTIVE_ICON : :: core :: option :: Option < :: halogen :: Icon > = :: core :: \
                 option :: Option :: Some (Icon :: CalendarCheck)"
            ),
            "{tokens}"
        );
        let refused = |args: TokenStream| expand(args, page.clone()).unwrap_err().to_string();
        let named = refused(quote!(
            policy = AgendaPolicy::view,
            navigation_active_icon = "calendar-check"
        ));
        assert!(named.contains("`navigation_active_icon` takes an `Icon`"), "{named}");
        let hidden = refused(quote!(
            policy = AgendaPolicy::view,
            navigation = false,
            navigation_parent_item = CalendarPage
        ));
        assert!(
            hidden.contains("`navigation_parent_item` shapes a navigation item, which `navigation = false` leaves out"),
            "{hidden}"
        );
        let clustered = refused(quote!(
            policy = AgendaPolicy::view,
            cluster = WebsiteCluster,
            navigation_active_icon = Icon::CalendarCheck
        ));
        assert!(
            clustered.contains("a member of `WebsiteCluster` shows in the cluster's sub-navigation"),
            "{clustered}"
        );
        for name in ["navigation_parent_item", "navigation_active_icon"] {
            let argument: TokenStream = match name {
                "navigation_parent_item" => quote!(navigation_parent_item = PostResource),
                _ => quote!(navigation_active_icon = Icon::Eye),
            };
            let record = expand(
                quote!(resource = PostResource, #argument),
                quote!(impl halogen::RecordPage for SeoPreviewPage { fn components(form: Form<SearchListing>) -> Form<SearchListing> { form } }),
            )
            .unwrap_err()
            .to_string();
            assert!(record.contains(&format!("takes no `{name}`")), "{record}");
        }
    }

    #[test]
    fn the_page_sets_its_content_width() {
        let tokens = expand(
            quote!(policy = SettingsPolicy::view, max_content_width = Width::Full),
            quote!(
                impl halogen::Page for SettingsPage {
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
    fn a_page_says_whether_it_needs_the_tenants_subscription() {
        let page = quote!(
            impl halogen::Page for StyleGuidePage {
                fn components(form: Form<()>) -> Form<()> {
                    form
                }
            }
        );
        let tokens = expand(
            quote!(policy = StylePolicy::view, requires_tenant_subscription = false),
            page.clone(),
        )
        .unwrap()
        .to_string();
        assert!(
            tokens.contains("const REQUIRES_TENANT_SUBSCRIPTION : :: core :: option :: Option < bool > = :: core :: option :: Option :: Some (false)"),
            "{tokens}"
        );
        let unset = expand(quote!(policy = StylePolicy::view), page).unwrap().to_string();
        assert!(!unset.contains("REQUIRES_TENANT_SUBSCRIPTION"), "{unset}");
        let record = expand(
            quote!(resource = PostResource, requires_tenant_subscription = true),
            quote!(impl halogen::RecordPage for SeoPreviewPage { fn components(form: Form<SearchListing>) -> Form<SearchListing> { form } }),
        )
        .unwrap_err()
        .to_string();
        assert!(record.contains("the subscription that its resource needs"), "{record}");
    }

    #[test]
    fn a_record_page_takes_its_resource_and_leaves_its_policy_to_it() {
        let tokens = expand(
            quote!(resource = PostResource, title = "SEO preview"),
            quote!(
                impl halogen::RecordPage for SeoPreviewPage {
                    fn components(form: Form<SearchListing>) -> Form<SearchListing> {
                        form
                    }

                    async fn mount(_user: &User, post: &Post) -> laravel::Result<SearchListing> {
                        Ok(SearchListing::of(post))
                    }
                }
            ),
        )
        .unwrap()
        .to_string();
        assert!(
            tokens.contains("impl halogen :: RecordPage for SeoPreviewPage"),
            "{tokens}"
        );
        assert!(tokens.contains("type Resource = PostResource"), "{tokens}");
        assert!(
            tokens.contains("const SLUG : & 'static str = \"seo-preview\""),
            "{tokens}"
        );
        assert!(!tokens.contains("PanelPage"), "{tokens}");
        assert!(!tokens.contains("fn authorize"), "{tokens}");
        assert!(!tokens.contains("HAS_SUBMIT"), "{tokens}");

        let unnamed = expand(
            quote!(),
            quote!(impl halogen::RecordPage for SeoPreviewPage { fn components(form: Form<SearchListing>) -> Form<SearchListing> { form } }),
        )
        .unwrap_err()
        .to_string();
        assert!(unnamed.starts_with("a record page names its resource"), "{unnamed}");
        let navigation = expand(
            quote!(resource = PostResource, navigation_group = Desk::Content),
            quote!(impl halogen::RecordPage for SeoPreviewPage { fn components(form: Form<SearchListing>) -> Form<SearchListing> { form } }),
        )
        .unwrap_err()
        .to_string();
        assert!(navigation.contains("takes no `navigation_group`"), "{navigation}");
    }

    #[test]
    fn components_must_take_a_form() {
        let error = expand(
            quote!(policy = SettingsPolicy::view),
            quote!(
                impl halogen::Page for SettingsPage {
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
