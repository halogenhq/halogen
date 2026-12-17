use proc_macro2::TokenStream;
use quote::quote;

use super::Declaration;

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
    Ok(quote! {
        /// The title that the resource's `record_title` gives `record`, which its pages' records carry.
        fn own_title(record: &ResourceModel) -> ::core::option::Option<::std::string::String> {
            #own_title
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
