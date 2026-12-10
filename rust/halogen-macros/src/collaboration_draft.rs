use proc_macro2::TokenStream;
use quote::quote;
use syn::{Fields, ItemStruct, Type};

/// The columns of the collaborative drafts' table, as `halogen:install --collaboration` writes its
/// model.
const COLUMNS: [&str; 9] = [
    "id",
    "panel",
    "resource",
    "record_key",
    "field",
    "state",
    "version",
    "created_at",
    "updated_at",
];

/// `#[halogen::collaboration_draft]` on the model of the collaborative drafts' table.
pub(crate) fn expand(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    if !args.is_empty() {
        return Err(syn::Error::new_spanned(
            args,
            "`#[halogen::collaboration_draft]` takes no arguments",
        ));
    }
    let model: ItemStruct = syn::parse2(item)?;
    let updated_at = updated_at_type(&model)?;
    let ident = &model.ident;

    // The draft of one document.
    let one = quote! {
        #ident::query()
            .filter(#ident::panel.eq(document.panel))
            .filter(#ident::resource.eq(document.resource))
            .filter(#ident::record_key.eq(document.key))
            .filter(#ident::field.eq(document.field))
    };

    Ok(quote! {
        #model

        impl ::halogen::collaboration::CollaborationDraftStore for #ident {
            async fn find(
                document: &::halogen::collaboration::Document<'_>,
            ) -> ::laravel::Result<::core::option::Option<::halogen::collaboration::Draft>> {
                let draft = #one.first().await?;
                ::core::result::Result::Ok(draft.map(|draft: #ident| ::halogen::collaboration::Draft {
                    state: draft.state,
                    version: draft.version,
                }))
            }

            async fn create(
                document: &::halogen::collaboration::Document<'_>,
                state: ::std::vec::Vec<u8>,
            ) -> ::laravel::Result<bool> {
                let created = ::laravel::model::create!(#ident {
                    panel: ::std::borrow::ToOwned::to_owned(document.panel),
                    resource: ::std::borrow::ToOwned::to_owned(document.resource),
                    record_key: ::std::borrow::ToOwned::to_owned(document.key),
                    field: ::std::borrow::ToOwned::to_owned(document.field),
                    state,
                    version: 1,
                })
                .await;
                match created {
                    ::core::result::Result::Ok(_) => ::core::result::Result::Ok(true),
                    ::core::result::Result::Err(error) if ::laravel::db::is_unique_violation(&error) => {
                        ::core::result::Result::Ok(false)
                    }
                    ::core::result::Result::Err(error) => ::core::result::Result::Err(error),
                }
            }

            async fn replace(
                document: &::halogen::collaboration::Document<'_>,
                version: i64,
                state: ::std::vec::Vec<u8>,
            ) -> ::laravel::Result<bool> {
                let replaced = ::laravel::model::update!(#one.filter(#ident::version.eq(version)) {
                    state: state,
                    version: version + 1,
                })
                .await?;
                ::core::result::Result::Ok(replaced > 0)
            }

            async fn prune(panel: &str, before: &str) -> ::laravel::Result<u64> {
                let before: #updated_at = ::halogen::json::from_value(::halogen::json::to_value(before)?)?;
                #ident::query()
                    .filter(#ident::panel.eq(panel))
                    .filter(#ident::updated_at.lt(before))
                    .delete()
                    .await
            }
        }
    })
}

/// The type of the model's `updated_at`, after checking that it has every column of the table.
fn updated_at_type(model: &ItemStruct) -> syn::Result<&Type> {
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
    match COLUMNS.iter().find(|name| field(name).is_none()) {
        Some(missing) => Err(syn::Error::new_spanned(
            &model.ident,
            format!(
                "the collaborative drafts' model has no `{missing}`: it needs `id: Ulid`, `panel: String`, \
                 `resource: String`, `record_key: String`, `field: String`, `state: Vec<u8>`, `version: i64`, \
                 `created_at: Timestamp` and `updated_at: Timestamp`, as `halogen:install --collaboration` writes \
                 them"
            ),
        )),
        None => Ok(&field("updated_at").expect("every column was found").ty),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model() -> TokenStream {
        quote!(
            pub struct CollaborationDraft {
                pub id: Ulid,
                pub panel: String,
                pub resource: String,
                pub record_key: String,
                pub field: String,
                pub state: Vec<u8>,
                pub version: i64,
                pub created_at: Timestamp,
                pub updated_at: Timestamp,
            }
        )
    }

    #[test]
    fn implements_the_store_by_document_and_replaces_by_version() {
        let tokens = expand(TokenStream::new(), model()).unwrap().to_string();
        assert!(
            tokens.contains(":: halogen :: collaboration :: CollaborationDraftStore for CollaborationDraft"),
            "{tokens}"
        );
        assert!(
            tokens.contains("filter (CollaborationDraft :: record_key . eq (document . key))"),
            "{tokens}"
        );
        assert!(
            tokens.contains("filter (CollaborationDraft :: version . eq (version))"),
            "{tokens}"
        );
        assert!(tokens.contains("is_unique_violation"), "{tokens}");
    }

    #[test]
    fn a_missing_column_or_an_argument_is_an_error() {
        let error = expand(
            TokenStream::new(),
            quote!(
                pub struct CollaborationDraft {
                    pub id: Ulid,
                    pub panel: String,
                }
            ),
        )
        .unwrap_err()
        .to_string();
        assert!(
            error.contains("the collaborative drafts' model has no `resource`"),
            "{error}"
        );
        let error = expand(quote!(user = User), model()).unwrap_err().to_string();
        assert!(error.contains("takes no arguments"), "{error}");
    }
}
