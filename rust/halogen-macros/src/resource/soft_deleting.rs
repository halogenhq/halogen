use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};

use super::{Context, Declaration};
use crate::args::Args;

pub(super) struct SoftDeleting {
    pub(super) items: TokenStream,
    pub(super) delete: TokenStream,
    pub(super) model_resource: TokenStream,
    pub(super) soft_deletes_impl: TokenStream,
    pub(super) hidden_actions: TokenStream,
    pub(super) trash: TokenStream,
}

pub(super) fn soft_deleting(args: &Args, context: &Context) -> SoftDeleting {
    let Context {
        resource, user, labels, ..
    } = *context;
    let deleted_at = args
        .soft_deletes
        .as_ref()
        .map(|column| quote_spanned!(column.span()=> ResourceModel::#column));
    let outside_trash = match &deleted_at {
        Some(deleted_at) => quote!(builder.filter(#deleted_at.is_null())),
        None => quote!(builder),
    };
    let untrashed = quote! {
        /// `builder` without the records in the trash.
        fn untrashed(builder: ::laravel::db::Builder<ResourceModel>) -> ::laravel::db::Builder<ResourceModel> {
            #outside_trash
        }
    };
    let (Some(column), Some(deleted_at)) = (&args.soft_deletes, deleted_at) else {
        return SoftDeleting {
            items: untrashed,
            delete: quote!(record.delete()),
            model_resource: TokenStream::new(),
            soft_deletes_impl: TokenStream::new(),
            hidden_actions: quote!(::halogen::macro_support::ActionsSpec::default()),
            trash: quote!(::core::option::Option::None),
        };
    };
    SoftDeleting {
        items: quote! {
            // The trash's column is a nullable time, which a delete sets and a restore clears.
            const _: fn() = || {
                let _: ::laravel::model::Column<ResourceModel, ::core::option::Option<::laravel::time::Timestamp>> =
                    #deleted_at;
            };

            #untrashed

            async fn put_in_trash(mut record: ResourceModel) -> ::laravel::Result<()> {
                record.update().#column(::laravel::now()).await
            }
        },
        delete: quote!(put_in_trash(record)),
        model_resource: quote! {
            const SOFT_DELETES: bool = true;

            fn is_trashed(record: &ResourceModel) -> bool {
                record.#column.is_some()
            }
        },
        soft_deletes_impl: quote! {
            impl ::halogen::SoftDeletes for #resource {
                async fn restore(user: &#user, record: &ResourceModel) -> ::laravel::Result<()> {
                    let slug: &str = &::halogen::macro_support::bound_slug(&(#labels).slug);
                    let record = ::halogen::ErasedRecord::owned(slug, ::core::clone::Clone::clone(record));
                    let deleting = ::halogen::macro_support::Deleting { slug, model: model_facts(), writes: write_facts(), passwords: passwords(), title: ::halogen::macro_support::event_title::<ResourceModel>(&record, reported_title(&record)?, reported_column()).await? };
                    ::halogen::macro_support::restore(deleting, &TrashHooks { user }, ::halogen::macro_support::written_by(user), record).await
                }

                async fn force_delete(user: &#user, record: &ResourceModel) -> ::laravel::Result<()> {
                    let slug: &str = &::halogen::macro_support::bound_slug(&(#labels).slug);
                    let record = ::halogen::ErasedRecord::owned(slug, ::core::clone::Clone::clone(record));
                    let deleting = ::halogen::macro_support::Deleting { slug, model: model_facts(), writes: write_facts(), passwords: passwords(), title: ::halogen::macro_support::event_title::<ResourceModel>(&record, reported_title(&record)?, reported_column()).await? };
                    let writer = ::halogen::macro_support::Writing::new(user, &[]);
                    ::halogen::macro_support::force_delete(deleting, &TrashHooks { user }, &writer, record).await
                }
            }
        },
        hidden_actions: quote!(::halogen::macro_support::ActionsSpec::from(
            ::halogen::action::Actions::<#resource>::new().add::<::halogen::action::RestoreAction>(),
        )),
        trash: quote!(::core::option::Option::Some(::halogen::macro_support::Trash::new::<ResourceModel>(
            |record: ResourceModel| -> ::halogen::macro_support::BoxFuture<'static, ()> {
                ::std::boxed::Box::pin(put_in_trash(record))
            },
            |mut record: ResourceModel| -> ::halogen::macro_support::BoxFuture<'static, ResourceModel> {
                ::std::boxed::Box::pin(async move {
                    record.update().#column(::core::option::Option::None::<::laravel::time::Timestamp>).await?;
                    ::core::result::Result::Ok(record)
                })
            },
            |record: ResourceModel| -> ::halogen::macro_support::BoxFuture<'static, ()> {
                ::std::boxed::Box::pin(record.delete())
            },
        ))),
    }
}

/// The hooks around a restore and a delete for good, and the engine's method that gives them.
#[derive(Default)]
pub(super) struct TrashHooks {
    pub(super) items: TokenStream,
    pub(super) engine_method: TokenStream,
}

impl TrashHooks {
    pub(super) fn of(declaration: &Declaration) -> syn::Result<Self> {
        let Declaration {
            args, user, manager, ..
        } = *declaration;
        let declared = [
            "before_restore",
            "after_restore",
            "before_force_delete",
            "after_force_delete",
        ]
        .into_iter()
        .filter_map(|name| declaration.function(name));
        if args.soft_deletes.is_none() {
            return match declared.into_iter().next().filter(|_| manager.is_none()) {
                Some(hook) => Err(syn::Error::new_spanned(
                    &hook.sig.ident,
                    format!(
                        "`{}` runs on a record in the trash, which needs `soft_deletes = ..` in `#[halogen::resource]`",
                        hook.sig.ident
                    ),
                )),
                None => Ok(Self::default()),
            };
        }
        let methods = declared.map(|hook| {
            let (name, call) = (&hook.sig.ident, declaration.call(hook));
            quote! {
                fn #name<'a>(
                    &'a self,
                    record: &'a ::halogen::ErasedRecord<'a>,
                ) -> ::core::option::Option<::halogen::macro_support::BoxFuture<'a, ()>> {
                    ::core::option::Option::Some(::std::boxed::Box::pin(async move {
                        #call(record.downcast_ref()?, self.user).await
                    }))
                }
            }
        });
        Ok(Self {
            items: quote! {
                /// The hooks that a restore and a delete for good by `user` run.
                struct TrashHooks<'a> {
                    #[allow(dead_code)]
                    user: &'a #user,
                }

                impl ::halogen::macro_support::TrashHooks for TrashHooks<'_> {
                    #(#methods)*
                }
            },
            engine_method: quote! {
                fn trash_hooks(
                    &self,
                ) -> ::laravel::Result<::std::boxed::Box<dyn ::halogen::macro_support::TrashHooks + '_>> {
                    let user = self.user.ok_or_else(|| ::laravel::abort(403))?;
                    ::core::result::Result::Ok(::std::boxed::Box::new(TrashHooks { user }))
                }
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hook_of_the_trash_needs_soft_deletes() {
        let resource = |args: TokenStream, name: &str| {
            let hook = quote::format_ident!("{name}");
            crate::resource::expand(
                quote!(model = Post, policy = PostPolicy, #args),
                quote!(
                    impl halogen::ResourceHooks for PostResource {
                        fn table(table: Table<Post>) -> Table<Post> {
                            table
                        }

                        async fn #hook(post: &Post, user: &User) -> laravel::Result<()> {
                            Ok(())
                        }
                    }
                ),
            )
        };
        for name in [
            "before_restore",
            "after_restore",
            "before_force_delete",
            "after_force_delete",
        ] {
            assert!(resource(quote!(soft_deletes = Post::deleted_at), name).is_ok());
            let error = resource(TokenStream::new(), name).expect_err("refused").to_string();
            assert!(
                error.contains(&format!(
                    "`{name}` runs on a record in the trash, which needs `soft_deletes"
                )),
                "{error}"
            );
        }
    }
}
