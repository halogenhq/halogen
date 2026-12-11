use proc_macro2::TokenStream;
use quote::quote;
use syn::meta::ParseNestedMeta;
use syn::parse::Parser;
use syn::{Fields, ItemStruct, Path, Type};

/// The columns of the saved views' table, as `halogen:install --saved-views` writes its model.
const COLUMNS: [&str; 10] = [
    "id",
    "user_id",
    "panel",
    "resource",
    "name",
    "state",
    "shared",
    "is_default",
    "created_at",
    "updated_at",
];

/// `#[halogen::saved_view(user = User)]` on the model of the saved views' table.
pub(crate) fn expand(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let user = parse_user(args)?;
    let model: ItemStruct = syn::parse2(item)?;
    let user_key = user_key_type(&model)?;
    let ident = &model.ident;

    let key = quote! {
        ::core::clone::Clone::clone(<#user as ::laravel::model::Model>::META.key.get(user))
    };
    // The views of one list.
    let list = quote! {
        #ident::query().filter(#ident::panel.eq(panel)).filter(#ident::resource.eq(resource))
    };
    // The user's own views of the list.
    let mine = quote! {
        #list.filter(#ident::user_id.eq(#key))
    };
    let one = quote! {
        #mine.filter(#ident::id.eq(::halogen::macro_support::parse_key::<<#ident as ::laravel::model::Model>::Key>(id)?))
    };
    // A view that becomes the default takes the place of the user's other default of the list.
    let clear_default = quote! {
        ::laravel::model::update!(#mine.filter(#ident::is_default.eq(true)) { is_default: false }).await?;
    };
    let to_view = quote! {
        |view: #ident| ::halogen::schema::props::SavedView {
            id: ::std::string::ToString::to_string(&view.id),
            is_own: view.user_id == key,
            name: view.name,
            state: view.state.0,
            shared: view.shared,
            is_default: view.is_default,
        }
    };

    Ok(quote! {
        #model

        impl ::halogen::SavedViewStore<#user> for #ident {
            async fn views(
                user: &#user,
                panel: &str,
                resource: &str,
            ) -> ::laravel::Result<::std::vec::Vec<::halogen::schema::props::SavedView>> {
                let key: #user_key = #key;
                let views = #list
                    .filter(#ident::user_id.eq(::core::clone::Clone::clone(&key)) | #ident::shared.eq(true))
                    .order_by(#ident::name.asc())
                    .order_by(#ident::id.asc())
                    .get()
                    .await?;
                let mut views: ::std::vec::Vec<_> = views.into_iter().map(#to_view).collect();
                views.sort_by_key(|view| !view.is_own);
                ::core::result::Result::Ok(views)
            }

            async fn default_view(
                user: &#user,
                panel: &str,
                resource: &str,
            ) -> ::laravel::Result<::core::option::Option<::halogen::schema::props::SavedView>> {
                let key: #user_key = #key;
                let view = #mine.filter(#ident::is_default.eq(true)).first().await?;
                ::core::result::Result::Ok(view.map(#to_view))
            }

            async fn create(
                user: &#user,
                panel: &str,
                resource: &str,
                view: ::halogen::NewSavedView,
            ) -> ::laravel::Result<::std::string::String> {
                if view.is_default {
                    #clear_default
                }
                let user_id: #user_key = #key;
                let created = ::laravel::model::create!(#ident {
                    user_id,
                    panel: ::std::borrow::ToOwned::to_owned(panel),
                    resource: ::std::borrow::ToOwned::to_owned(resource),
                    name: view.name,
                    state: ::laravel::db::Json(view.state),
                    shared: view.shared,
                    is_default: view.is_default,
                })
                .await?;
                ::core::result::Result::Ok(::std::string::ToString::to_string(&created.id))
            }

            async fn update(
                user: &#user,
                panel: &str,
                resource: &str,
                id: &str,
                changes: ::halogen::SavedViewChanges,
            ) -> ::laravel::Result<()> {
                if #one.first().await?.is_none() {
                    return ::core::result::Result::Err(::laravel::abort(404));
                }
                if changes.is_default == ::core::option::Option::Some(true) {
                    #clear_default
                }
                let mut update = #one.update();
                if let ::core::option::Option::Some(name) = changes.name {
                    update = update.name(name);
                }
                if let ::core::option::Option::Some(state) = changes.state {
                    update = update.state(::laravel::db::Json(state));
                }
                if let ::core::option::Option::Some(shared) = changes.shared {
                    update = update.shared(shared);
                }
                if let ::core::option::Option::Some(is_default) = changes.is_default {
                    update = update.is_default(is_default);
                }
                update.await?;
                ::core::result::Result::Ok(())
            }

            async fn delete(user: &#user, panel: &str, resource: &str, id: &str) -> ::laravel::Result<()> {
                match #one.delete().await? {
                    0 => ::core::result::Result::Err(::laravel::abort(404)),
                    _ => ::core::result::Result::Ok(()),
                }
            }

            async fn has_table() -> ::laravel::Result<bool> {
                let meta = <#ident as ::laravel::model::Model>::META;
                let connection = match meta.connection {
                    ::core::option::Option::Some(name) => ::laravel::db::connection(name)?,
                    ::core::option::Option::None => ::laravel::db::default_connection()?,
                };
                connection.schema().has_table(meta.table).await
            }
        }
    })
}

/// The items of a resource's expansion that ask its policy's optional `share_views` method, after
/// `view_any`, whether a user may share their saved views of the list: denied without the method.
/// A method of the policy's own comes first, and without one, the path names the constant of
/// `ShareViewsDefault`, which stands for the denial.
pub(crate) fn share_views_items(policy: &Path, user: &Path, view_any: &TokenStream) -> TokenStream {
    quote! {
        mod share_views_policy {
            #[derive(Clone, Copy)]
            pub struct Denied;

            pub struct ByDefault;

            #[allow(non_upper_case_globals, dead_code)]
            pub trait ShareViewsDefault {
                const share_views: Denied = Denied;
            }
        }

        impl share_views_policy::ShareViewsDefault for #policy {}

        /// The policy's `share_views`, or the denial that stands for a missing one.
        trait PickShareViews<M> {
            fn pick<'a>(self, user: &'a #user) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access>;
        }

        impl<A: ::laravel::auth::Ability<#user, (), M> + 'static, M: 'static> PickShareViews<(M,)> for A {
            fn pick<'a>(self, user: &'a #user) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access> {
                check(self, user)
            }
        }

        impl PickShareViews<share_views_policy::ByDefault> for share_views_policy::Denied {
            fn pick<'a>(self, user: &'a #user) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access> {
                let _ = user;
                ::std::boxed::Box::pin(async { ::core::result::Result::Ok(::laravel::auth::Access::from(false)) })
            }
        }

        /// What the policy says of sharing `user`'s saved views of the list.
        async fn share_views_access(user: &#user) -> ::laravel::Result<::laravel::auth::Access> {
            use share_views_policy::ShareViewsDefault as _;
            let listed = #view_any.await?;
            if !listed.allowed() {
                return ::core::result::Result::Ok(listed);
            }
            PickShareViews::pick(#policy::share_views, user).await
        }
    }
}

/// `ResourceAuthorization::can_share_views`, which [`share_views_items`] answers.
pub(crate) fn share_views_method(user: &Path) -> TokenStream {
    quote! {
        fn can_share_views<'a>(&'a self, user: &'a #user) -> ::halogen::macro_support::BoxFuture<'a, bool> {
            ::std::boxed::Box::pin(async move { ::core::result::Result::Ok(share_views_access(user).await?.allowed()) })
        }
    }
}

/// The `user = User` argument, `crate::models::User` without it.
fn parse_user(args: TokenStream) -> syn::Result<Path> {
    let mut user = None;
    syn::meta::parser(|meta: ParseNestedMeta| {
        if !meta.path.is_ident("user") {
            return Err(meta.error("expected `#[halogen::saved_view(user = User)]`"));
        }
        if user.is_some() {
            return Err(meta.error("duplicate argument"));
        }
        user = Some(meta.value()?.parse()?);
        Ok(())
    })
    .parse2(args)?;
    Ok(user.unwrap_or_else(|| syn::parse_quote!(crate::models::User)))
}

/// The type of the model's `user_id`, after checking that it has every column of the table.
fn user_key_type(model: &ItemStruct) -> syn::Result<&Type> {
    let Fields::Named(fields) = &model.fields else {
        return Err(syn::Error::new_spanned(
            model,
            "expected a `#[model]` struct with named fields",
        ));
    };
    let field = |name: &str| {
        fields
            .named
            .iter()
            .find(|field| field.ident.as_ref().is_some_and(|ident| ident == name))
    };
    if let Some(missing) = COLUMNS.iter().find(|name| field(name).is_none()) {
        return Err(syn::Error::new_spanned(
            &model.ident,
            format!(
                "the saved views' model has no `{missing}`: it needs `id: Ulid`, `user_id` of the user's key type, \
                 `panel: String`, `resource: String`, `name: String`, `state: Json<TableState>`, `shared: bool`, \
                 `is_default: bool`, `created_at: Timestamp` and `updated_at: Timestamp`, as `halogen:install \
                 --saved-views` writes them"
            ),
        ));
    }
    Ok(&field("user_id").expect("every column was found").ty)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model() -> TokenStream {
        quote!(
            pub struct SavedView {
                pub id: Ulid,
                pub user_id: i64,
                pub panel: String,
                pub resource: String,
                pub name: String,
                pub state: Json<TableState>,
                pub shared: bool,
                pub is_default: bool,
                pub created_at: Timestamp,
                pub updated_at: Timestamp,
            }
        )
    }

    #[test]
    fn implements_the_store_filtered_by_the_users_key() {
        let tokens = expand(quote!(user = User), model()).unwrap().to_string();
        assert!(
            tokens.contains(":: halogen :: SavedViewStore < User > for SavedView"),
            "{tokens}"
        );
        assert!(tokens.contains("let user_id : i64 ="), "{tokens}");
        assert!(
            tokens.contains("SavedView :: user_id . eq (:: core :: clone :: Clone :: clone (& key)) | SavedView :: shared . eq (true)"),
            "{tokens}"
        );
    }

    #[test]
    fn a_missing_column_is_an_error() {
        let error = expand(
            quote!(user = User),
            quote!(
                pub struct SavedView {
                    pub id: Ulid,
                    pub user_id: i64,
                }
            ),
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("the saved views' model has no `panel`"), "{error}");
        let error = expand(quote!(model = User), model()).unwrap_err();
        assert!(
            error
                .to_string()
                .contains("expected `#[halogen::saved_view(user = User)]`")
        );
    }
}
