use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::spanned::Spanned;

use super::Declaration;

pub(super) struct Lifecycle {
    // The type of the resource's extra input, which a create or save hook takes before the user.
    pub(super) input: TokenStream,
    pub(super) extra_input_columns: Option<TokenStream>,
    pub(super) form_locked: TokenStream,
    pub(super) has_form_locked: bool,
    // The paths of the write hooks that the resource declares.
    pub(super) before_create: Option<TokenStream>,
    pub(super) after_create: Option<TokenStream>,
    pub(super) before_save: Option<TokenStream>,
    pub(super) after_save: Option<TokenStream>,
    pub(super) mutate_before_create: Option<TokenStream>,
    pub(super) mutate_before_save: Option<TokenStream>,
    pub(super) before_delete: Option<TokenStream>,
    pub(super) after_delete: Option<TokenStream>,
    pub(super) replaced_create: Option<TokenStream>,
    pub(super) replaced_save: Option<TokenStream>,
    pub(super) replaced_delete: Option<TokenStream>,
    pub(super) mutate_before_fill: TokenStream,
    pub(super) has_fill: bool,
}

impl Lifecycle {
    pub(super) fn of(declaration: &Declaration) -> Self {
        let Declaration { model, args, .. } = *declaration;
        let extra_input = &args.input;
        let function = |name: &str| declaration.function(name);
        // Each hook runs inside the write's transaction, and its error halts the write.
        let hook = |name: &str, arguments: TokenStream| match function(name) {
            Some(hook) => {
                let call = declaration.call(hook);
                quote!(#call(#arguments).await?;)
            }
            None => TokenStream::new(),
        };
        let input = match extra_input {
            Some(input) => quote_spanned!(input.span()=> #input),
            None => quote!(()),
        };
        let call = |name: &str| function(name).map(|hook| declaration.call(hook));
        // The extra inputs' keys are columns of the form's model too, so that its fields take them.
        let extra_input_columns = extra_input.as_ref().map(|input| {
            quote_spanned!(input.span()=>
                impl ::halogen::macro_support::InputOf<#model> for #input {}
            )
        });
        // The reason that locks the record's form, which the edit page shows and an update answers with.
        let form_locked = match function("form_locked") {
            Some(hook) => {
                let call = declaration.call(hook);
                quote!(#call(record, user).await)
            }
            None => quote!({
                let _ = record;
                ::core::option::Option::None
            }),
        };
        // S-AC-27: the resource's `create_record`, `save_record` and `delete_record` write in place of the
        // model, inside the generated path, as an action's `save_with` or `delete_with` does for that action alone.
        let replaced = |name: &str, arguments: TokenStream| {
            function(name).map(|write| {
                let call = declaration.call(write);
                quote!(#call(#arguments).await)
            })
        };
        let replaced_create = replaced("create_record", quote!(data, input, user));
        let replaced_save = replaced(
            "save_record",
            quote!(::core::clone::Clone::clone(&*record), data, input, user),
        );
        let replaced_delete = replaced("delete_record", quote!(record, user));
        let mutate_before_fill = hook("mutate_before_fill", quote!(&mut data, record, user));
        let has_fill = !mutate_before_fill.is_empty();
        let mutate_before_fill = if has_fill {
            quote! {
                let mut data = ::halogen::macro_support::form_data::<ResourceModel>(::core::mem::take(values));
                #mutate_before_fill
                *values = ::halogen::macro_support::form_values(data);
            }
        } else {
            quote!(let _ = (values, record, user);)
        };
        Self {
            input,
            extra_input_columns,
            form_locked,
            has_form_locked: function("form_locked").is_some(),
            before_create: call("before_create"),
            after_create: call("after_create"),
            before_save: call("before_save"),
            after_save: call("after_save"),
            mutate_before_create: call("mutate_before_create"),
            mutate_before_save: call("mutate_before_save"),
            before_delete: call("before_delete"),
            after_delete: call("after_delete"),
            replaced_create,
            replaced_save,
            replaced_delete,
            mutate_before_fill,
            has_fill,
        }
    }
}

pub(super) struct AfterSave {
    pub(super) create_page_redirect: TokenStream,
    pub(super) edit_page_redirect: TokenStream,
    pub(super) created_notification: TokenStream,
    pub(super) saved_notification: TokenStream,
}

impl AfterSave {
    // A relation manager saves in a modal that stays on its page, so it has no redirect.
    pub(super) fn of(declaration: &Declaration, labels: &TokenStream) -> syn::Result<Self> {
        let Declaration { user, manager, .. } = *declaration;
        let function = |name: &str| declaration.function(name);
        let redirect = |name: &str| match function(name).filter(|_| manager.is_none()) {
            Some(hook) => {
                let call = declaration.call(hook);
                quote!(::core::option::Option::Some(::halogen::macro_support::current_url::<#user, _>(
                    #call(record),
                    &#labels.slug,
                    false,
                )?))
            }
            None => quote!(::core::option::Option::None),
        };
        let create_page_redirect = redirect("create_page_redirect");
        let edit_page_redirect = redirect("edit_page_redirect");
        let notification = |name: &str| match function(name) {
            Some(hook) => {
                let call = declaration.call(hook);
                quote!(::core::option::Option::Some(#call(record)))
            }
            None => quote!(::core::option::Option::None),
        };
        let created_notification = notification("created_notification");
        let saved_notification = notification("saved_notification");
        Ok(Self {
            create_page_redirect,
            edit_page_redirect,
            created_notification,
            saved_notification,
        })
    }
}
