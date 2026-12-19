use darling::FromMeta;
use darling::util::{Flag, PreservedStrExpr};
use halogen_schema::names;
use proc_macro2::{Span, TokenStream};
use quote::{ToTokens, quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{
    Expr, FnArg, GenericArgument, ImplItem, ImplItemFn, ItemImpl, LitBool, LitInt, LitStr, Path, PathArguments, Type,
};

use crate::action::derived_id;
use crate::args::Navigation;
use crate::resource::generic_self_type;
use crate::resource::generics::unit_struct;

const USAGE: &str = "expected `#[halogen::page(policy = SettingsPolicy::view)]`";

struct Args {
    policy: Option<Path>,
    user: Option<Path>,
    resource: Option<Type>,
    store: Option<Type>,
    slug: Option<LitStr>,
    title: Option<Expr>,
    navigation_label: Option<Expr>,
    navigation_icon: Option<Expr>,
    navigation_group: Option<Expr>,
    navigation_sort: Option<LitInt>,
    navigation_parent_item: Option<Type>,
    navigation_active_icon: Option<Expr>,
    navigation: bool,
    max_content_width: Option<Expr>,
    cluster: Option<Path>,
    discussions: bool,
    without_activity_log: bool,
    requires_tenant_subscription: Option<LitBool>,
}

#[derive(FromMeta)]
struct PageArgs {
    policy: Option<Path>,
    user: Option<Path>,
    #[darling(map = Some)]
    resource: Option<Type>,
    #[darling(map = Some)]
    store: Option<Type>,
    slug: Option<LitStr>,
    title: Option<PreservedStrExpr>,
    navigation_label: Option<PreservedStrExpr>,
    max_content_width: Option<PreservedStrExpr>,
    cluster: Option<Path>,
    discussions: Flag,
    without_activity_log: Flag,
    requires_tenant_subscription: Option<LitBool>,
    #[darling(flatten)]
    navigation: Navigation<()>,
}

impl Args {
    fn parse(tokens: TokenStream, record: bool) -> syn::Result<Self> {
        let PageArgs {
            policy,
            user,
            resource,
            store,
            slug,
            title,
            navigation_label,
            max_content_width,
            cluster,
            discussions,
            without_activity_log,
            requires_tenant_subscription,
            navigation,
        } = crate::args::parse(tokens)?;
        if let Some(store) = store.as_ref().filter(|_| record) {
            return Err(syn::Error::new_spanned(
                store,
                "a record page saves its record through its resource, so it takes no `store`",
            ));
        }
        let (navigation, ()) = navigation.split()?;
        let discussions = discussions.is_present();
        let without_activity_log = without_activity_log.is_present();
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
            (Some(_), true) if without_activity_log => {
                return Err(syn::Error::new(
                    Span::call_site(),
                    "a record page takes no `without_activity_log`: its saves are its record's updates, which its resource's \
                     `without_activity_log` leaves out",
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
                    ("navigation_group", navigation.group.is_some()),
                    ("navigation_sort", navigation.sort.is_some()),
                    ("navigation_parent_item", navigation.parent_item.is_some()),
                    ("navigation_active_icon", navigation.active_icon.is_some()),
                    ("navigation", navigation.shown.is_some()),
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
                navigation.parent_item.as_ref(),
                navigation.active_icon.as_ref(),
                (navigation.shown == Some(false)).then_some("`navigation = false` leaves out"),
                cluster.as_ref(),
            )?,
        }
        Ok(Self {
            policy,
            user,
            resource,
            store,
            slug,
            title: crate::args::expr(title),
            navigation_label: crate::args::expr(navigation_label),
            navigation_icon: navigation.icon,
            navigation_group: navigation.group,
            navigation_sort: navigation.sort,
            navigation_parent_item: navigation.parent_item,
            navigation_active_icon: navigation.active_icon,
            navigation: navigation.shown.unwrap_or(true),
            max_content_width: crate::args::expr(max_content_width),
            cluster,
            discussions,
            without_activity_log,
            requires_tenant_subscription,
        })
    }
}

pub(crate) fn expand(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let mut block: ItemImpl = syn::parse2(item)?;
    let record = matches!(
        &block.trait_,
        Some((path, _)) if path.segments.last().is_some_and(|segment| segment.ident == "RecordPage")
    );
    let hooks = if record { "RecordPage" } else { "Page" };
    let args = Args::parse(args, record)?;
    let (page, parameters) = generic_self_type(&block, "#[halogen::page]", hooks, "SettingsPage", false)?;
    let page = page.clone();
    if !record {
        panel_page_items_stay_out(&block)?;
    }
    let user = match (&parameters, &args.user) {
        (Some(parameters), Some(user)) => {
            return Err(syn::Error::new_spanned(
                user,
                format!(
                    "a page generic over the host's user takes its user from its parameter `{}`: remove `user`",
                    parameters.declared_user()
                ),
            ));
        }
        (Some(parameters), None) => parameters.declared_user().clone().into(),
        (None, Some(user)) => user.clone(),
        (None, None) => syn::parse_quote!(crate::models::User),
    };
    let added = added_items(&args, &block, &page, record)?;
    block.items.extend(added);
    let declared = unit_struct(&page, parameters.as_ref());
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

fn navigation_label(args: &Args) -> Option<TokenStream> {
    args.navigation_label.as_ref().map(|label| {
        quote! {
            fn navigation_label() -> ::halogen::i18n::Label {
                ::core::convert::Into::into(#label)
            }
        }
    })
}

fn navigation_icon(args: &Args) -> Option<TokenStream> {
    args.navigation_icon.as_ref().map(|icon| {
        quote_spanned!(icon.span()=>
            const NAVIGATION_ICON: ::core::option::Option<::halogen::Icon> = ::core::option::Option::Some(#icon);
        )
    })
}

fn slug(args: &Args, page: &syn::Ident) -> syn::Result<LitStr> {
    match &args.slug {
        Some(slug) => Ok(slug.clone()),
        None => derived_id(page, "halogen::page", "slug", &base_name(page)),
    }
}

fn base_name(page: &syn::Ident) -> String {
    let name = page.to_string();
    match name.strip_suffix("Page").filter(|base| !base.is_empty()) {
        Some(base) => base.to_owned(),
        None => name,
    }
}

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
    let data = if declares_type("Data") {
        None
    } else {
        let components = function("components").ok_or_else(|| {
            syn::Error::new_spanned(
                page,
                "`#[halogen::page]` needs `fn components(form: Form<Data>) -> Form<Data>` in this `impl`, where \
                 `Data` derives `halogen::Input`, or is `()` for a page without fields",
            )
        })?;
        let data = form_data(components)?;
        Some(quote!(type Data = #data;))
    };
    let max_content_width = args.max_content_width.as_ref().map(|width| {
        quote_spanned!(width.span()=>
            const MAX_CONTENT_WIDTH: ::core::option::Option<::halogen::Width> = ::core::option::Option::Some(#width);
        )
    });
    let store = args.store.as_ref();
    if store.is_some()
        && let Some(hook) = ["mount", "version", "submit"].into_iter().find_map(function)
    {
        return Err(syn::Error::new_spanned(
            &hook.sig.ident,
            format!(
                "a page over a store takes its `{}` from the store: remove it here, or drop `store`",
                hook.sig.ident
            ),
        ));
    }
    let has_submit = (function("submit").is_some() || store.is_some()).then(|| {
        quote!(
            const HAS_SUBMIT: bool = true;
        )
    });
    if let Some(version) = function("version").filter(|_| function("submit").is_none() && !record) {
        return Err(syn::Error::new_spanned(
            &version.sig.ident,
            "a page's `version` checks its saves, and it has no `submit` to save: add `submit`, or remove `version`",
        ));
    }
    let has_version = (!record && (function("version").is_some() || store.is_some())).then(|| {
        quote!(
            const HAS_VERSION: bool = true;
        )
    });
    let store_hooks = store.map(store_hooks);
    // The page's own `authorize_submit` is named by its type, which the panel lists and its hooks answer.
    let submit_ability = function("authorize_submit").map(|declared| {
        let ability = policy_ability(&quote!(::core::stringify!(#page)), &quote!("authorize_submit"), record);
        quote_spanned! {declared.sig.ident.span()=>
            fn submit_ability() -> ::core::option::Option<::halogen::PolicyAbility> {
                ::core::option::Option::Some(#ability)
            }
        }
    });
    let common = quote!(#data #max_content_width #has_submit #has_version #store_hooks #submit_ability);
    let items = match (record, &args.resource) {
        (true, Some(resource)) => {
            let slug = slug(args, page)?;
            let title = function("title").is_none().then(|| title(args, page));
            let navigation_label = navigation_label(args);
            let navigation_icon = navigation_icon(args);
            // The page's own policy method, which the panel lists under the resource and its `authorize_with`
            // hooks answer first.
            let authorize = args.policy.as_ref().map(|policy| {
                let ability = named_policy(policy, true);
                quote_spanned! {policy.span()=>
                    #ability

                    async fn authorize(
                        user: &<#resource as ::halogen::ModelResource>::User,
                        record: &<#resource as ::halogen::ModelResource>::Model,
                    ) -> ::laravel::Result<::laravel::auth::Access> {
                        ::halogen::macro_support::hooked(
                            <Self as ::halogen::RecordPage>::ability(),
                            ::core::option::Option::Some(user),
                            ::std::boxed::Box::pin(::laravel::auth::Ability::check(#policy, ::core::option::Option::Some(user), record)),
                        )
                        .await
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

// The page's `mount`, `version` and `submit` from its store, whose `Data` must be the page's.
fn store_hooks(store: &Type) -> TokenStream {
    quote_spanned! {store.span()=>
        fn mount(
            user: &Self::User,
        ) -> impl ::core::future::Future<Output = ::laravel::Result<::core::option::Option<Self::Data>>> + ::core::marker::Send {
            <#store as ::halogen::PageStore<Self::User>>::mount(user)
        }

        fn version(
            user: &Self::User,
        ) -> impl ::core::future::Future<Output = ::laravel::Result<::core::option::Option<::std::string::String>>> + ::core::marker::Send {
            <#store as ::halogen::PageStore<Self::User>>::version(user)
        }

        async fn submit(user: &Self::User, data: Self::Data) -> ::laravel::Result<::halogen::ActionResult> {
            <#store as ::halogen::PageStore<Self::User>>::save(user, data).await?;
            ::core::result::Result::Ok(::halogen::ActionResult::none())
        }
    }
}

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
    let without_activity_log = args.without_activity_log.then(|| {
        quote!(
            const HAS_ACTIVITY_LOG: bool = false;
        )
    });
    let policy = args
        .policy
        .as_ref()
        .expect("`Args::parse` requires a schema page's policy");
    // The policy method names the ability that the panel's `authorize_with` hooks answer first and that
    // `AnyPanel::abilities` lists, by its path's last two segments, which a function of one segment lacks.
    let ability = named_policy(policy, false);
    let authorize = quote_spanned! {policy.span()=>
        #ability

        fn authorize(
            user: &Self::User,
        ) -> impl ::core::future::Future<Output = ::laravel::Result<::laravel::auth::Access>> + ::core::marker::Send {
            ::halogen::macro_support::hooked(
                <Self as ::halogen::Page>::ability(),
                ::core::option::Option::Some(user),
                ::std::boxed::Box::pin(::laravel::auth::Ability::check(#policy, ::core::option::Option::Some(user), ())),
            )
        }
    };
    quote! {
        #common
        #requires_tenant_subscription
        #discussions
        #without_activity_log
        #authorize
    }
}

// The page's `fn ability`, named by the last two segments of its policy method's path: none for a function of one
// segment, which names no owner.
fn named_policy(policy: &Path, takes_record: bool) -> Option<TokenStream> {
    let (owner, method) = crate::ability::owner_and_method(policy)?;
    let ability = policy_ability(
        &quote!(::core::stringify!(#owner)),
        &quote!(::core::stringify!(#method)),
        takes_record,
    );
    Some(quote_spanned! {policy.span()=>
        fn ability() -> ::core::option::Option<::halogen::PolicyAbility> {
            ::core::option::Option::Some(#ability)
        }
    })
}

fn policy_ability(owner: &TokenStream, method: &TokenStream, takes_record: bool) -> TokenStream {
    if takes_record {
        quote!(::halogen::PolicyAbility::of_record(#owner, #method))
    } else {
        quote!(::halogen::PolicyAbility::new(#owner, #method))
    }
}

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
    fn a_version_checks_the_saves_of_a_page_that_submits() {
        let page = |submit: TokenStream| {
            expand(
                quote!(policy = SettingsPolicy::view),
                quote!(
                    impl halogen::Page for SettingsPage {
                        fn components(form: Form<Settings>) -> Form<Settings> {
                            form
                        }

                        async fn version(_user: &User) -> laravel::Result<Option<String>> {
                            Ok(None)
                        }

                        #submit
                    }
                ),
            )
        };
        let refused = page(TokenStream::new()).unwrap_err().to_string();
        assert_eq!(
            refused,
            "a page's `version` checks its saves, and it has no `submit` to save: add `submit`, or remove `version`"
        );
        page(quote!(
            async fn submit(_user: &User, _settings: Settings) -> laravel::Result<ActionResult> {
                Ok(ActionResult::none())
            }
        ))
        .unwrap();
    }

    #[test]
    fn a_store_gives_the_page_its_mount_version_and_submit() {
        let page = quote!(
            impl halogen::Page for SettingsPage {
                fn components(form: Form<Settings>) -> Form<Settings> {
                    form
                }
            }
        );
        // Spaced as the tokens print, which splits `>>` or not by how syn and proc-macro2 build them.
        let tokens = expand(
            quote!(policy = SettingsPolicy::view, store = SiteSettings),
            page.clone(),
        )
        .unwrap()
        .to_string()
        .replace(' ', "");
        for expected in [
            "constHAS_SUBMIT:bool=true;",
            "<SiteSettingsas::halogen::PageStore<Self::User>>::mount(user)",
            "<SiteSettingsas::halogen::PageStore<Self::User>>::version(user)",
            "<SiteSettingsas::halogen::PageStore<Self::User>>::save(user,data).await?",
        ] {
            assert!(tokens.contains(expected), "{expected} in {tokens}");
        }

        // A store's type with several arguments, whose comma doesn't end the argument.
        let tenant = expand(
            quote!(store = TenantStore<Settings, Shop>, policy = SettingsPolicy::view),
            page.clone(),
        )
        .unwrap()
        .to_string()
        .replace(' ', "");
        assert!(
            tenant.contains("<TenantStore::<Settings,Shop>as::halogen::PageStore<Self::User>>::mount(user)"),
            "{tenant}"
        );

        let written = expand(
            quote!(policy = SettingsPolicy::view, store = SiteSettings),
            quote!(
                impl halogen::Page for SettingsPage {
                    fn components(form: Form<Settings>) -> Form<Settings> {
                        form
                    }

                    async fn version(_user: &User) -> laravel::Result<Option<String>> {
                        Ok(None)
                    }
                }
            ),
        )
        .unwrap_err()
        .to_string();
        assert_eq!(
            written,
            "a page over a store takes its `version` from the store: remove it here, or drop `store`"
        );

        let record = expand(
            quote!(resource = PostResource, store = SiteSettings),
            quote!(impl halogen::RecordPage for PublishPage { fn components(form: Form<()>) -> Form<()> { form } }),
        )
        .unwrap_err()
        .to_string();
        assert_eq!(
            record,
            "a record page saves its record through its resource, so it takes no `store`"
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
                ":: halogen :: PolicyAbility :: new (:: core :: stringify ! (SettingsPolicy) , :: core :: stringify ! \
                 (view))"
            ),
            "{tokens}"
        );
        assert!(tokens.contains(":: halogen :: macro_support :: hooked"), "{tokens}");

        // A function of one segment names no owner, so the page names no ability and its check runs as written.
        let tokens = expand(quote!(policy = can_view_settings), page).unwrap().to_string();
        assert!(!tokens.contains("fn ability"), "{tokens}");

        let record = expand(
            quote!(resource = StaffResource, policy = UserPolicy::view_access),
            quote!(impl halogen::RecordPage for AccessPage { fn components(form: Form<Access>) -> Form<Access> { form } }),
        )
        .unwrap()
        .to_string();
        assert!(record.contains("fn ability ()"), "{record}");
        assert!(record.contains(":: halogen :: macro_support :: hooked"), "{record}");
    }

    #[test]
    fn a_page_that_declares_its_submit_check_names_it() {
        let tokens = expand(
            quote!(policy = SettingsPolicy::view),
            quote!(
                impl halogen::Page for SettingsPage {
                    fn components(form: Form<()>) -> Form<()> {
                        form
                    }

                    async fn authorize_submit(user: &User) -> laravel::Result<Access> {
                        Ok(SettingsPolicy::update(user))
                    }
                }
            ),
        )
        .unwrap()
        .to_string();
        assert!(
            tokens.contains(
                ":: halogen :: PolicyAbility :: new (:: core :: stringify ! (SettingsPage) , \"authorize_submit\")"
            ),
            "{tokens}"
        );

        let tokens = expand(
            quote!(policy = SettingsPolicy::view),
            quote!(impl halogen::Page for SettingsPage { fn components(form: Form<()>) -> Form<()> { form } }),
        )
        .unwrap()
        .to_string();
        assert!(!tokens.contains("fn submit_ability"), "{tokens}");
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
