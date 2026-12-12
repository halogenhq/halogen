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
use crate::resource::generics::{declared_user, unit_struct};

const USAGE: &str = "expected `#[halogen::page(policy = SettingsPolicy::view)]`";

/// The arguments of `#[halogen::page(..)]`.
struct Args {
    /// The policy method that authorizes the page: a schema page's is required, and a record page's
    /// takes the record.
    policy: Option<Path>,
    /// The `user` argument, which a page generic over the user takes from its parameter.
    user: Option<Path>,
    /// The resource whose records a record page shows, which `record` marks.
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
    fn parse(tokens: TokenStream) -> syn::Result<Self> {
        let (mut policy, mut user, mut navigation_icon, mut navigation_group, mut navigation_sort, mut navigation) =
            (None, None, None, None, None, None);
        let (mut max_content_width, mut resource, mut record, mut cluster) = (None, None, false, None);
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
            for (name, flag) in [("record", &mut record), ("discussions", &mut discussions)] {
                if meta.path.is_ident(name) {
                    if *flag {
                        return Err(meta.error("duplicate argument"));
                    }
                    *flag = true;
                    return Ok(());
                }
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
                "unknown argument; expected `policy`, `user`, `resource`, `record`, `slug`, `title`, \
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
            (Some(_), false) | (None, true) => {
                return Err(syn::Error::new(
                    Span::call_site(),
                    "a record page names its resource and `record`: \
                     `#[halogen::page(resource = PostResource, record)]`",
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

/// Expands `#[halogen::page]`: declares the page's unit struct and implements `halogen::Page` for it
/// with the block's `components`, and its `mount` and `submit` when it has them. A page generic over
/// the host's user, as `impl<U: BoardUser> BoardPage<U>` is, declares its struct with the block's
/// generics, and each impl declares the parameter.
pub(crate) fn expand(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let mut args = Args::parse(args)?;
    let block: ItemImpl = syn::parse2(item)?;
    let (page, user_parameter) = generic_self_type(&block, "#[halogen::page]", "SettingsPage")?;
    let user = declared_user(args.user.as_ref(), user_parameter.as_ref())?;
    let Some(parameter) = &user_parameter else {
        let impls = impls(&args, &block, page, &user)?;
        return Ok(quote!(#block pub struct #page; #impls));
    };
    // The page's own arguments name the parameter as the block declares it, as
    // `resource = BoardResource<U>`, and the impls as the generated code does.
    for path in [&mut args.policy, &mut args.resource, &mut args.navigation_parent_item]
        .into_iter()
        .flatten()
    {
        *path = syn::parse2(parameter.internal_names(path.to_token_stream()))?;
    }
    let impls = parameter.forward(&[page], impls(&args, &block, page, &user)?)?;
    let declared = unit_struct(page, Some(parameter));
    Ok(quote!(#block #declared #impls))
}

/// The impls of `page`, the type that `block` declares, whose user is `user`.
fn impls(args: &Args, block: &ItemImpl, page: &syn::Ident, user: &Path) -> syn::Result<TokenStream> {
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
    let name = page.to_string();
    let base = name
        .strip_suffix("Page")
        .filter(|base| !base.is_empty())
        .unwrap_or(&name);
    let slug = match &args.slug {
        Some(slug) => slug.clone(),
        None => derived_id(page, "halogen::page", "slug", base)?,
    };
    let title = match &args.title {
        Some(title) => title.to_token_stream(),
        None => LitStr::new(&names::headline(base), page.span()).to_token_stream(),
    };
    let title = quote! {
        fn title() -> ::halogen::i18n::Label {
            ::core::convert::Into::into(#title)
        }
    };
    let navigation_label = args.navigation_label.as_ref().map(|label| {
        quote! {
            fn navigation_label() -> ::halogen::i18n::Label {
                ::core::convert::Into::into(#label)
            }
        }
    });
    let navigation_icon = args.navigation_icon.as_ref().map(|icon| {
        quote_spanned!(icon.span()=>
            const NAVIGATION_ICON: ::core::option::Option<::halogen::Icon> = ::core::option::Option::Some(#icon);
        )
    });
    let max_content_width = args.max_content_width.as_ref().map(|width| {
        quote_spanned!(width.span()=>
            const MAX_CONTENT_WIDTH: ::core::option::Option<::halogen::Width> = ::core::option::Option::Some(#width);
        )
    });
    let requires_tenant_subscription = args.requires_tenant_subscription.as_ref().map(|required| {
        quote_spanned!(required.span()=>
            const REQUIRES_TENANT_SUBSCRIPTION: ::core::option::Option<bool> = ::core::option::Option::Some(#required);
        )
    });
    let transaction = quote! {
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
    };

    if let Some(resource) = &args.resource {
        let mount = function("mount").ok_or_else(|| {
            syn::Error::new_spanned(
                page,
                "a record page needs `async fn mount(user: &User, record: &Post) -> laravel::Result<Data>`, which \
                 reads its form's data from the record",
            )
        })?;
        let mount = call(mount, quote!(user, record));
        let user = quote!(<#resource as ::halogen::ModelResource>::User);
        let model = quote!(<#resource as ::halogen::ModelResource>::Model);
        let authorize = args.policy.as_ref().map(|policy| {
            quote_spanned! {policy.span()=>
                fn authorize(
                    user: &#user,
                    record: &#model,
                ) -> impl ::core::future::Future<Output = ::laravel::Result<::laravel::auth::Access>> + ::core::marker::Send {
                    ::laravel::auth::Ability::check(#policy, ::core::option::Option::Some(user), record)
                }
            }
        });
        let submit = function("submit").map(|submit| {
            let call = call(submit, quote!(user, record, data));
            quote! {
                const HAS_SUBMIT: bool = true;

                async fn submit(
                    user: &#user,
                    record: &#model,
                    data: Self::Data,
                ) -> ::laravel::Result<::halogen::ActionResult> {
                    #call
                }
            }
        });
        let authorize_submit = function("authorize_submit").map(|authorize| {
            let call = call(authorize, quote!(user, record));
            quote! {
                async fn authorize_submit(user: &#user, record: &#model) -> ::laravel::Result<::laravel::auth::Access> {
                    ::laravel::auth::Decision::into_access(#call)
                }
            }
        });
        let title_fn = function("heading").map(|function| {
            let ident = &function.sig.ident;
            quote! {
                fn #ident(user: &#user, record: &#model, data: &Self::Data) -> ::std::string::String {
                    #page::#ident(user, record, data)
                }
            }
        });
        let unsupported = [
            "navigation_badge",
            "header_actions",
            "subheading",
            "submit_label",
            "header_widgets",
            "footer_widgets",
            "table",
        ];
        if let Some(function) = unsupported.into_iter().find_map(function) {
            return Err(syn::Error::new_spanned(
                &function.sig.ident,
                format!(
                    "a record page has no `{}`: it shows its form under its record's breadcrumbs and sub-navigation",
                    function.sig.ident
                ),
            ));
        }
        return Ok(quote! {
            impl ::halogen::RecordPage for #page {
                type Resource = #resource;
                type Data = #data;

                const SLUG: &'static str = #slug;
                #title
                #navigation_label
                #navigation_icon
                #max_content_width

                #authorize

                fn components(form: ::halogen::form::Form<Self::Data>) -> ::halogen::form::Form<Self::Data> {
                    #page::components(form)
                }

                async fn mount(user: &#user, record: &#model) -> ::laravel::Result<Self::Data> {
                    #mount
                }

                #submit
                #authorize_submit
                #title_fn
                #transaction
            }
        });
    }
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
    let discussions = args.discussions.then(|| {
        let moderate = function("moderate_discussion").map(|moderate| {
            let call = call(moderate, quote!(user));
            quote! {
                async fn moderate_discussion(user: &Self::User) -> ::laravel::Result<bool> {
                    ::core::result::Result::Ok(::laravel::auth::Decision::into_access(#call)?.allowed())
                }
            }
        });
        quote! {
            const HAS_DISCUSSIONS: bool = true;

            #moderate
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
    let title_fn = heading("heading", quote!(::std::string::String));
    let subheading = heading("subheading", quote!(::core::option::Option<::std::string::String>));
    let submit_label = heading("submit_label", quote!(::core::option::Option<::std::string::String>));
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

    let navigation_group = args.navigation_group.as_ref().map(|group| {
        quote_spanned!(group.span()=>
            const NAVIGATION_GROUP: ::core::option::Option<&'static (dyn ::halogen::HasLabel + ::core::marker::Sync)> =
                ::core::option::Option::Some(&#group);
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
    let cluster = args.cluster.as_ref().map(|cluster| {
        quote_spanned!(cluster.span()=>
            const CLUSTER: ::core::option::Option<::halogen::cluster::ClusterInfo> =
                ::core::option::Option::Some(::halogen::cluster::ClusterInfo::of::<#cluster>());
        )
    });
    let should_register_navigation = args.navigation;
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

    Ok(quote! {
        impl ::halogen::PanelPage for #page {
            type User = #user;

            const SLUG: &'static str = #slug;
            #cluster

            #transaction
        }

        impl ::halogen::Page for #page {
            type Data = #data;

            #title
            const SHOULD_REGISTER_NAVIGATION: bool = #should_register_navigation;
            #navigation_label
            #navigation_icon
            #navigation_group
            #navigation_sort
            #navigation_parent_item
            #navigation_active_icon
            #max_content_width
            #requires_tenant_subscription

            #authorize

            fn components(form: ::halogen::form::Form<Self::Data>) -> ::halogen::form::Form<Self::Data> {
                #page::components(form)
            }

            #mount
            #navigation_badge
            #header_actions
            #submit
            #authorize_submit
            #discussions
            #title_fn
            #subheading
            #submit_label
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
    fn the_page_names_its_policys_ability_which_the_panels_hooks_answer_first() {
        let page = quote!(
            impl SettingsPage {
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
        assert!(!tokens.contains("fn heading"), "{tokens}");
        assert!(
            tokens.contains(":: core :: option :: Option :: Some (SettingsPage :: table ())"),
            "{tokens}"
        );
        assert!(tokens.contains(":: laravel :: db :: transaction"), "{tokens}");
    }

    #[test]
    fn a_page_generic_over_the_user_forwards_its_parameter() {
        let tokens = expand(
            quote!(policy = BoardPolicy::view),
            quote!(
                impl<U: BoardUser> BoardPage<U> {
                    fn components(form: Form<Settings>) -> Form<Settings> {
                        form
                    }

                    async fn mount(user: &U) -> laravel::Result<Settings> {
                        Ok(Settings::default())
                    }
                }
            ),
        )
        .unwrap()
        .to_string();
        for expected in [
            "pub struct BoardPage < U : BoardUser > (:: core :: marker :: PhantomData < fn () -> U >) ;",
            "impl < HalogenU : BoardUser > :: halogen :: PanelPage for BoardPage < HalogenU >",
            "type User = HalogenU ;",
            "impl < HalogenU : BoardUser > :: halogen :: Page for BoardPage < HalogenU >",
            "BoardPage :: < HalogenU > :: components (form)",
            "BoardPage :: < HalogenU > :: mount (user) . await",
        ] {
            assert!(tokens.contains(expected), "{expected} in {tokens}");
        }

        let record = expand(
            quote!(resource = BoardResource<U>, record),
            quote!(
                impl<U: BoardUser> BoardHeadingPage<U> {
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
            record.contains("impl < HalogenU : BoardUser > :: halogen :: RecordPage for BoardHeadingPage < HalogenU >"),
            "{record}"
        );
        assert!(
            record.contains("type Resource = BoardResource < HalogenU >"),
            "{record}"
        );

        let user = expand(
            quote!(policy = BoardPolicy::view, user = User),
            quote!(
                impl<U: BoardUser> BoardPage<U> {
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
                impl SettingsPage {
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
            quote!(resource = PostResource, record, cluster = WebsiteCluster),
            quote!(impl SeoPreviewPage { fn components(form: Form<SearchListing>) -> Form<SearchListing> { form } }),
        )
        .unwrap_err()
        .to_string();
        assert!(record.contains("takes no `cluster`"), "{record}");
    }

    #[test]
    fn the_page_nests_its_item_under_its_parent_with_an_icon_of_its_own_while_active() {
        let page = quote!(
            impl AgendaPage {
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
                quote!(resource = PostResource, record, #argument),
                quote!(impl SeoPreviewPage { fn components(form: Form<SearchListing>) -> Form<SearchListing> { form } }),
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
    fn a_page_says_whether_it_needs_the_tenants_subscription() {
        let page = quote!(
            impl StyleGuidePage {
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
            quote!(resource = PostResource, record, requires_tenant_subscription = true),
            quote!(impl SeoPreviewPage { fn components(form: Form<SearchListing>) -> Form<SearchListing> { form } }),
        )
        .unwrap_err()
        .to_string();
        assert!(record.contains("the subscription that its resource needs"), "{record}");
    }

    #[test]
    fn a_record_page_reads_its_record_and_leaves_its_policy_to_the_resource() {
        let tokens = expand(
            quote!(resource = PostResource, record, title = "SEO preview"),
            quote!(
                impl SeoPreviewPage {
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
            tokens.contains("impl :: halogen :: RecordPage for SeoPreviewPage"),
            "{tokens}"
        );
        assert!(tokens.contains("type Resource = PostResource"), "{tokens}");
        assert!(
            tokens.contains("const SLUG : & 'static str = \"seo-preview\""),
            "{tokens}"
        );
        assert!(tokens.contains("SeoPreviewPage :: mount (user , record)"), "{tokens}");
        assert!(!tokens.contains("PanelPage"), "{tokens}");
        assert!(!tokens.contains("fn authorize"), "{tokens}");
        assert!(!tokens.contains("HAS_SUBMIT"), "{tokens}");
    }

    #[test]
    fn a_record_page_needs_its_mount_and_shows_no_page_furniture() {
        let page = |body: TokenStream| {
            expand(
                quote!(resource = PostResource, record),
                quote!(impl SeoPreviewPage { #body }),
            )
            .unwrap_err()
            .to_string()
        };
        let components = quote!(
            fn components(form: Form<SearchListing>) -> Form<SearchListing> {
                form
            }
        );
        assert!(page(components.clone()).starts_with("a record page needs `async fn mount"));
        assert_eq!(
            page(quote!(
                #components
                async fn mount(_user: &User, post: &Post) -> laravel::Result<SearchListing> {
                    Ok(SearchListing::of(post))
                }
                fn subheading(_user: &User, _data: Option<&SearchListing>) -> Option<String> {
                    None
                }
            )),
            "a record page has no `subheading`: it shows its form under its record's breadcrumbs and sub-navigation"
        );
        let navigation = expand(
            quote!(resource = PostResource, record, navigation_group = Desk::Content),
            quote!(impl SeoPreviewPage { #components }),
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
