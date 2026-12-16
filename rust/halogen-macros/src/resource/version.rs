use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::spanned::Spanned;

use super::Declaration;

pub(super) struct Version {
    pub(super) is_checked: bool,
    // The name of the column whose value is a record's version token (D24).
    pub(super) column: TokenStream,
    pub(super) increment: TokenStream,
    pub(super) increment_saved: Option<TokenStream>,
    pub(super) check_field: Option<TokenStream>,
}

impl Version {
    pub(super) fn of(declaration: &Declaration) -> Self {
        let Declaration {
            args,
            resource,
            attribute,
            ..
        } = *declaration;
        let version_check = !args.without_version_check;
        let column = match (&args.version, version_check) {
            (_, false) => quote!(::core::option::Option::None),
            (Some(column), true) => quote_spanned!(column.span()=> {
                let column: ::laravel::model::Column<ResourceModel, _> = #column;
                ::core::option::Option::Some(::laravel::model::Column::name(&column))
            }),
            (None, true) => quote!(
                <ResourceModel as ::laravel::model::Model>::META
                    .updated_at
                    .map(|stamp| stamp.name)
            ),
        };
        // A version column counts the saves, so each one increments it, a replaced save's too.
        let increment = match &args.version {
            Some(column) => quote_spanned!(column.span()=> let update = update.increment(#column, 1);),
            None => TokenStream::new(),
        };
        let increment_saved = args.version.as_ref().map(|column| {
            quote_spanned!(column.span()=>
                record.update().increment(#column, 1).await?;
            )
        });
        let check_field = version_check.then(|| {
            quote! {
                if form.fields().any(|field| field.name() == "version") {
                    problems.push(::std::format!(
                        "{} can't show a field named `version`: the edit page's record holds the record's version there. \
                         Add `without_version_check` to `{}`",
                        ::core::stringify!(#resource),
                        #attribute,
                    ));
                }
            }
        });
        Self {
            is_checked: version_check,
            column,
            increment,
            increment_saved,
            check_field,
        }
    }
}
