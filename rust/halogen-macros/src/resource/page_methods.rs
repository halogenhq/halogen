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

/// The typed resource's `page_heading`, with whether the resource words its records' pages.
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
    let (hook, words_records) = match (page_heading, record_heading) {
        (Some(_), Some(hook)) => {
            return Err(two_headings(hook));
        }
        (None, None) => return Ok((TokenStream::new(), false)),
        (Some(hook), None) => (hook, false),
        (None, Some(hook)) => (hook, true),
    };
    let call = declaration.call(hook);
    // `page_heading` words the list and the create page alone, so the edit and View pages load no record for it.
    let page = if words_records {
        quote! {
            let page: ::halogen::ResourcePage<'a, ResourceModel> =
                page.try_map(::halogen::ErasedRecord::downcast_ref::<ResourceModel>)?;
        }
    } else {
        quote! {
            let page = match page {
                ::halogen::ResourcePage::Index => ::halogen::macro_support::RecordLessPage::Index,
                ::halogen::ResourcePage::Create => ::halogen::macro_support::RecordLessPage::Create,
                ::halogen::ResourcePage::Edit(_) | ::halogen::ResourcePage::View(_) => {
                    return ::core::result::Result::Ok(::core::default::Default::default());
                }
            };
        }
    };
    let method = quote! {
        fn page_heading<'a>(
            &'a self,
            user: &'a #user,
            page: ::halogen::ResourcePage<'a, ::halogen::ErasedRecord<'a>>,
        ) -> ::core::option::Option<::halogen::macro_support::BoxFuture<'a, ::halogen::schema::PageHeading>> {
            ::core::option::Option::Some(::std::boxed::Box::pin(async move {
                #page
                #call(page, user, #configuration).await
            }))
        }
    };
    Ok((method, words_records))
}

pub(crate) fn two_headings(record_heading: &syn::ImplItemFn) -> syn::Error {
    syn::Error::new_spanned(
        &record_heading.sig.ident,
        "`record_heading` words every page of the resource, the list and the create page too: remove `page_heading`",
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resource::declared;

    #[test]
    fn a_resource_words_its_pages_with_one_heading_hook() {
        let hooks = quote!(
            impl halogen::ResourceHooks for PostResource {
                async fn page_heading(page: RecordLessPage, user: &User, _: &()) -> laravel::Result<PageHeading> {
                    Ok(PageHeading::default())
                }

                async fn record_heading(
                    page: ResourcePage<'_, Post>,
                    user: &User,
                    _: &(),
                ) -> laravel::Result<PageHeading> {
                    Ok(PageHeading::default())
                }
            }
        );
        declared(quote!(model = Post, policy = PostPolicy), hooks, |declaration| {
            let error = page_heading(declaration).unwrap_err().to_string();
            assert!(error.starts_with("`record_heading` words every page"), "{error}");
        });
        let record = quote!(
            impl halogen::ResourceHooks for PostResource {
                async fn record_heading(
                    page: ResourcePage<'_, Post>,
                    user: &User,
                    _: &(),
                ) -> laravel::Result<PageHeading> {
                    Ok(PageHeading::default())
                }
            }
        );
        declared(quote!(model = Post, policy = PostPolicy), record, |declaration| {
            let (_, words_records) = page_heading(declaration).unwrap();
            assert!(words_records);
        });
    }
}
