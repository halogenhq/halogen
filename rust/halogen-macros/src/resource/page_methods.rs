use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};

use super::Declaration;
use super::projection::column_name;

pub(super) fn record_titles(declaration: &Declaration) -> syn::Result<TokenStream> {
    let own_title = match declaration
        .function("record_title")
        .filter(|_| declaration.manager.is_none())
    {
        Some(hook) => {
            let call = declaration.call(hook);
            quote!(::core::option::Option::Some(#call(record)))
        }
        None => quote!({
            let _ = record;
            ::core::option::Option::None
        }),
    };
    let has_own_title = declaration.manager.is_none() && declaration.function("record_title").is_some();
    let narrows_query =
        declaration.manager.is_some() || declaration.args.parent.is_some() || declaration.function("query").is_some();
    let reported_column = match &declaration.args.record_title_attribute {
        Some(column) => {
            let name = column_name(column);
            let is_masked = quote_spanned!(column.span()=> (&Mask(ResourceModel::#column)).is_masked());
            quote! {
                if #is_masked || passwords().holds(#name) {
                    ::core::option::Option::None
                } else {
                    ::core::option::Option::Some(#name)
                }
            }
        }
        None => quote!(::core::option::Option::None),
    };
    Ok(quote! {
        const HAS_OWN_TITLE: bool = #has_own_title;
        const NARROWS_QUERY: bool = #narrows_query;

        /// The title that the resource's `record_title` gives `record`, which its pages' records carry.
        fn own_title(record: &ResourceModel) -> ::core::option::Option<::std::string::String> {
            #own_title
        }

        /// The column that titles the records in their write events, or none when it is a secret column or a password.
        fn reported_column() -> ::core::option::Option<&'static str> {
            #[allow(unused_imports)]
            use ::halogen::macro_support::{Mask, PlainColumn as _, SecretColumn as _};
            #reported_column
        }

        /// The title of `record` as its write events carry it.
        fn reported_title(
            record: &::halogen::ErasedRecord<'_>,
        ) -> ::laravel::Result<::core::option::Option<::std::string::String>> {
            let record = record.downcast_ref::<ResourceModel>()?;
            ::core::result::Result::Ok(match (own_title(record), reported_column()) {
                (::core::option::Option::Some(title), _) => ::core::option::Option::Some(title),
                (::core::option::Option::None, ::core::option::Option::Some(name)) => {
                    ::halogen::macro_support::option_text(&::halogen::macro_support::attribute_of(record, name)?)
                }
                (::core::option::Option::None, ::core::option::Option::None) => ::core::option::Option::None,
            })
        }
    })
}

/// The typed resource's `page_heading`, with whether the resource words its records' pages: its
/// `page_heading` words the list and the create page, and its `record_heading` the edit and View
/// pages, which load their record for it.
pub(super) fn page_heading(declaration: &Declaration) -> syn::Result<(TokenStream, bool)> {
    if declaration.manager.is_some() {
        return Ok((TokenStream::new(), false));
    }
    let configuration = match &declaration.args.configuration {
        Some(_) => quote!(&self.configuration),
        None => quote!(&()),
    };
    let user = declaration.user;
    let (page_heading, record_heading) = (
        declaration.function("page_heading"),
        declaration.function("record_heading"),
    );
    if page_heading.is_none() && record_heading.is_none() {
        return Ok((TokenStream::new(), false));
    }
    let default = quote!(::core::result::Result::Ok(::core::default::Default::default()));
    let record_less = |page: TokenStream| match page_heading {
        Some(hook) => {
            let call = declaration.call(hook);
            quote!(#call(::halogen::macro_support::RecordLessPage::#page, user, #configuration).await)
        }
        None => default.clone(),
    };
    let with_record = |operation: TokenStream| match record_heading {
        Some(hook) => {
            let call = declaration.call(hook);
            quote! {
                #call(
                    ::halogen::form::Operation::#operation,
                    record.downcast_ref::<ResourceModel>()?,
                    user,
                    #configuration,
                )
                .await
            }
        }
        None => default.clone(),
    };
    let (index, create) = (record_less(quote!(Index)), record_less(quote!(Create)));
    let (edit, view) = (with_record(quote!(Edit)), with_record(quote!(View)));
    let method = quote! {
        fn page_heading<'a>(
            &'a self,
            user: &'a #user,
            page: ::halogen::ResourcePage<'a, ::halogen::ErasedRecord<'a>>,
        ) -> ::core::option::Option<::halogen::macro_support::BoxFuture<'a, ::halogen::schema::PageHeading>> {
            ::core::option::Option::Some(::std::boxed::Box::pin(async move {
                match page {
                    ::halogen::ResourcePage::Index => #index,
                    ::halogen::ResourcePage::Create => #create,
                    ::halogen::ResourcePage::Edit(record) => #edit,
                    ::halogen::ResourcePage::View(record) => #view,
                    _ => #default,
                }
            }))
        }
    };
    Ok((method, record_heading.is_some()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resource::declared;

    #[test]
    fn a_resource_words_its_record_less_pages_and_its_records_pages_with_a_hook_each() {
        let hooks = quote!(
            impl halogen::ResourceHooks for PostResource {
                async fn page_heading(page: RecordLessPage, user: &User, _: &()) -> laravel::Result<PageHeading> {
                    Ok(PageHeading::default())
                }

                async fn record_heading(
                    operation: Operation,
                    post: &Post,
                    user: &User,
                    _: &(),
                ) -> laravel::Result<PageHeading> {
                    Ok(PageHeading::default())
                }
            }
        );
        declared(quote!(model = Post, policy = PostPolicy), hooks, |declaration| {
            let (_, words_records) = page_heading(declaration).unwrap();
            assert!(words_records);
        });
        let record_less = quote!(
            impl halogen::ResourceHooks for PostResource {
                async fn page_heading(page: RecordLessPage, user: &User, _: &()) -> laravel::Result<PageHeading> {
                    Ok(PageHeading::default())
                }
            }
        );
        declared(quote!(model = Post, policy = PostPolicy), record_less, |declaration| {
            let (_, words_records) = page_heading(declaration).unwrap();
            assert!(!words_records);
        });
    }
}
