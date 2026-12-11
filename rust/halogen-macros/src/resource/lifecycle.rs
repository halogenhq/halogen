//! The resource's hooks around its writes: those that run before and after a create, a save and a
//! delete, those that change the form's values, the writes that replace the model's, the lock of
//! the record's form, and where the page goes and what it toasts once it saves.

use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::spanned::Spanned;

use super::Declaration;

/// The calls of the resource's write hooks, each empty, or `None`, when the resource has no such hook.
pub(super) struct Lifecycle {
    /// Takes the resource's extra input, as `input = ..` declares it, from the form.
    pub(super) take_extra_input: Option<TokenStream>,
    /// The extra input's keys as columns of the form's model, so that its fields take them.
    pub(super) extra_input_columns: Option<TokenStream>,
    /// The reason that locks the record's form, which the edit page shows and an update answers with.
    pub(super) form_locked: TokenStream,
    pub(super) has_form_locked: bool,
    pub(super) before_create: TokenStream,
    pub(super) after_create: TokenStream,
    pub(super) before_save: TokenStream,
    pub(super) after_save: TokenStream,
    pub(super) before_delete: TokenStream,
    pub(super) after_delete: TokenStream,
    /// Keeps a copy of the record that `after_delete` sees, since the model's `delete` takes it.
    pub(super) keep_deleted: Option<TokenStream>,
    pub(super) replaced_create: Option<TokenStream>,
    pub(super) replaced_save: Option<TokenStream>,
    pub(super) replaced_delete: Option<TokenStream>,
    pub(super) mutate_before_create: Option<TokenStream>,
    pub(super) mutate_before_save: Option<TokenStream>,
    pub(super) mutate_before_fill: Option<TokenStream>,
}

impl Lifecycle {
    pub(super) fn of(declaration: &Declaration) -> Self {
        let Declaration {
            resource, model, args, ..
        } = *declaration;
        let extra_input = &args.input;
        let function = |name: &str| declaration.function(name);
        // Each hook runs inside the write's transaction, and its error halts the write. A hook may be
        // `async`, to query the database.
        let hook = |name: &str, arguments: TokenStream| match function(name) {
            Some(hook) => {
                let name = &hook.sig.ident;
                let call = quote!(#resource::#name(#arguments));
                match hook.sig.asyncness {
                    Some(_) => quote!(#call.await?;),
                    None => quote!(#call?;),
                }
            }
            None => TokenStream::new(),
        };
        // A write hook with one argument more than `arguments` and the user takes the resource's extra
        // input before the user, as `input = ..` declares it.
        let write_hook = |name: &str, arguments: &[TokenStream]| {
            let Some(function) = function(name) else {
                return TokenStream::new();
            };
            let mut arguments = arguments.to_vec();
            if function.sig.inputs.len() == arguments.len() + 2 {
                if extra_input.is_none() {
                    return syn::Error::new_spanned(
                        &function.sig.inputs,
                        format!(
                            "`{name}` takes the resource's extra input before the user, which needs \
                             `#[halogen::resource(.., input = PostInput)]`"
                        ),
                    )
                    .to_compile_error();
                }
                arguments.push(quote!(&extra_input));
            }
            hook(name, quote!(#(#arguments,)* user))
        };
        let take_extra_input = extra_input.as_ref().map(|input| {
            quote_spanned!(input.span()=>
                let extra_input: #input = form.take_input()?;
                let _ = &extra_input;
            )
        });
        // The extra inputs' keys are columns of the form's model too, so that its fields take them.
        let extra_input_columns = extra_input.as_ref().map(|input| {
            quote_spanned!(input.span()=>
                impl ::halogen::macro_support::InputOf<#model> for #input {}
            )
        });
        // The reason that locks the record's form, which the edit page shows and an update answers with.
        let form_locked = match function("form_locked") {
            Some(hook) => {
                let name = &hook.sig.ident;
                let call = quote!(#resource::#name(record, user));
                match hook.sig.asyncness {
                    Some(_) => quote!(#call.await),
                    None => call,
                }
            }
            None => quote!({
                let _ = record;
                ::core::option::Option::None
            }),
        };
        let before_create = write_hook("before_create", &[]);
        let after_create = write_hook("after_create", &[quote!(&record)]);
        let before_save = write_hook("before_save", &[quote!(&record)]);
        let after_save = write_hook("after_save", &[quote!(&record)]);
        let before_delete = hook("before_delete", quote!(&record, user));
        // The model's `delete` takes the record, so the hook sees a copy of it as it was.
        let after_delete = hook("after_delete", quote!(&deleted, user));
        let keep_deleted =
            (!after_delete.is_empty()).then(|| quote!(let deleted = ::core::clone::Clone::clone(&record);));
        // S-AC-27: the resource's `create_record`, `save_record` and `delete_record` write in place of the
        // model, inside the generated path, as an action's `save_with` or `delete_with` does for that action alone.
        let replaced = |name: &str, arguments: TokenStream| {
            function(name).map(|write| {
                let ident = &write.sig.ident;
                let call = quote!(#resource::#ident(#arguments));
                match write.sig.asyncness {
                    Some(_) => quote!(#call.await),
                    None => call,
                }
            })
        };
        let replaced_create = replaced("create_record", quote!(data, user));
        let replaced_save = replaced("save_record", quote!(::core::clone::Clone::clone(&*record), data, user));
        let replaced_delete = replaced("delete_record", quote!(record, user));
        // A `mutate_before_*` hook changes the form's values, typed by the model, once they are valid
        // and before the model's setters take them.
        let mutate = |name: &str, arguments: &[TokenStream]| {
            let call = write_hook(name, arguments);
            (!call.is_empty()).then(|| {
                quote! {
                    let mut data = form.take_data::<ResourceModel>();
                    #call
                    form.put_data(data);
                }
            })
        };
        let mutate_before_create = mutate("mutate_before_create", &[quote!(&mut data)]);
        let mutate_before_save = mutate("mutate_before_save", &[quote!(&mut data), quote!(&record)]);
        let mutate_before_fill = hook("mutate_before_fill", quote!(&mut data, model, user));
        let mutate_before_fill = (!mutate_before_fill.is_empty()).then(|| {
            quote! {
                if let Value::Object(values) = &mut record {
                    let mut data = ::halogen::macro_support::form_data::<ResourceModel>(::core::mem::take(values));
                    #mutate_before_fill
                    *values = ::halogen::macro_support::form_values(data);
                }
            }
        });
        Self {
            take_extra_input,
            extra_input_columns,
            form_locked,
            has_form_locked: function("form_locked").is_some(),
            before_create,
            after_create,
            before_save,
            after_save,
            before_delete,
            after_delete,
            keep_deleted,
            replaced_create,
            replaced_save,
            replaced_delete,
            mutate_before_create,
            mutate_before_save,
            mutate_before_fill,
        }
    }
}

/// What the page does once it saves: where it goes, which a relation manager's modal doesn't
/// choose, and the toast.
pub(super) struct AfterSave {
    pub(super) create_page_redirect: TokenStream,
    pub(super) edit_page_redirect: TokenStream,
    pub(super) created_notification: TokenStream,
    pub(super) saved_notification: TokenStream,
}

impl AfterSave {
    /// The resource's redirects and toasts, under the slug of its `labels`.
    pub(super) fn of(declaration: &Declaration, labels: &TokenStream) -> syn::Result<Self> {
        let Declaration {
            resource,
            user,
            manager,
            ..
        } = *declaration;
        let function = |name: &str| declaration.function(name);
        let redirect = |name: &str| match function(name) {
            Some(hook) if manager.is_some() => Err(syn::Error::new_spanned(
                &hook.sig.ident,
                format!("a relation manager saves in a modal that stays on its page, so it has no `{name}`"),
            )),
            Some(hook) => {
                let name = &hook.sig.ident;
                Ok(
                    quote!(::core::option::Option::Some(::halogen::macro_support::current_url::<#user, _>(
                    #resource::#name(record),
                    &#labels.slug,
                    false,
                )?)),
                )
            }
            None => Ok(quote!(::core::option::Option::None)),
        };
        let create_page_redirect = redirect("create_page_redirect")?;
        let edit_page_redirect = redirect("edit_page_redirect")?;
        let notification = |name: &str| match function(name) {
            Some(hook) => {
                let name = &hook.sig.ident;
                quote!(::core::option::Option::Some(#resource::#name(record)))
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resource::declared;

    #[test]
    fn a_hook_runs_with_the_extra_input_and_awaits_when_async() {
        let hooks = quote!(
            impl PostResource {
                async fn before_create(input: &PostInput, user: &User) -> laravel::Result<()> {
                    Ok(())
                }

                fn after_save(post: &Post, user: &User) -> laravel::Result<()> {
                    Ok(())
                }
            }
        );
        declared(
            quote!(model = Post, policy = PostPolicy, input = PostInput),
            hooks,
            |declaration| {
                let lifecycle = Lifecycle::of(declaration);
                assert_eq!(
                    lifecycle.before_create.to_string(),
                    "PostResource :: before_create (& extra_input , user) . await ? ;"
                );
                assert_eq!(
                    lifecycle.after_save.to_string(),
                    "PostResource :: after_save (& record , user) ? ;"
                );
                assert!(lifecycle.before_save.is_empty() && lifecycle.keep_deleted.is_none());
                assert!(lifecycle.take_extra_input.is_some() && !lifecycle.has_form_locked);
            },
        );
    }

    #[test]
    fn a_relation_manager_has_no_redirect_and_a_resource_redirects_under_its_slug() {
        let hooks = quote!(
            impl PostResource {
                fn edit_page_redirect(post: &Post) -> ResourcePage<'_, i64> {
                    ResourcePage::Index
                }
            }
        );
        declared(quote!(model = Post, policy = PostPolicy), hooks, |declaration| {
            let after = AfterSave::of(declaration, &quote!(labels)).unwrap();
            assert_eq!(
                after.create_page_redirect.to_string(),
                ":: core :: option :: Option :: None"
            );
            assert!(
                after
                    .edit_page_redirect
                    .to_string()
                    .contains("PostResource :: edit_page_redirect (record) , & labels . slug")
            );
        });
    }
}
