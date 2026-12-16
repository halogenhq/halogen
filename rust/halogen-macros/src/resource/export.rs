use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use super::Declaration;
use crate::columns::{RelationColumn, shown_columns};

pub(super) struct Exchange {
    pub(super) export: Option<TokenStream>,
    pub(super) import: Option<TokenStream>,
    pub(super) export_relations: Vec<RelationColumn>,
}

impl Exchange {
    pub(super) fn of(declaration: &Declaration) -> syn::Result<Self> {
        let call = |name: &str| declaration.function(name).map(|function| declaration.call(function));
        let export_relations = match declaration.function("export") {
            Some(export) => shown_columns(declaration.model, export).relations,
            None => Vec::new(),
        };
        Ok(Self {
            export: call("export"),
            import: call("import"),
            export_relations,
        })
    }

    pub(super) fn export_action(&self, relation_keys: &[TokenStream]) -> TokenStream {
        match &self.export {
            Some(call) => quote!(::core::option::Option::Some(::halogen::export::ExportSpec::from(#call(
                ::halogen::export::ExportAction::with_relation_keys([#(#relation_keys),*])
            )))),
            None => quote!(::core::option::Option::None),
        }
    }

    pub(super) fn import_action(&self) -> TokenStream {
        match &self.import {
            Some(call) => quote!(::core::option::Option::Some(#call(::halogen::import::ImportAction::new()))),
            None => quote!(::core::option::Option::None),
        }
    }

    pub(super) fn ability_method(&self, user: &syn::Path) -> Option<TokenStream> {
        (self.export.is_some() || self.import.is_some()).then(|| {
            quote! {
                fn can<'a>(
                    &'a self,
                    user: &'a #user,
                    ability: ::halogen::ResourceAbility,
                ) -> ::halogen::macro_support::BoxFuture<'a, bool> {
                    ::std::boxed::Box::pin(async move {
                        let is_offered = match ability {
                            ::halogen::ResourceAbility::ViewAny | ::halogen::ResourceAbility::Create => true,
                            ::halogen::ResourceAbility::Export => self.export.is_some(),
                            ::halogen::ResourceAbility::Import => self.import.is_some(),
                        };
                        let is_update_only = self.import.as_ref().is_some_and(::halogen::import::ImportAction::is_update_only);
                        let scope = self.current_scope();
                        ::core::result::Result::Ok(is_offered && exchange_access(user, scope, ability, is_update_only).await?.allowed())
                    })
                }
            }
        })
    }
}

pub(super) struct ExportCode {
    pub(super) items: Option<TokenStream>,
    pub(super) methods: Option<TokenStream>,
}

pub(super) fn export_code(declaration: &Declaration, exchange: &Exchange) -> ExportCode {
    let Declaration { resource, user, .. } = *declaration;
    let export_plan = format_ident!("{resource}ExportPlan");
    let export_chunk = format_ident!("{resource}ExportChunk");
    let export_finished = format_ident!("{resource}ExportFinished");
    let items = exchange.export.as_ref().map(|_| {
        quote! {
            impl ::halogen::export::ExportJobs for #resource {
                type Plan = #export_plan;
                type Chunk = #export_chunk;
                type Finished = #export_finished;
            }

            /// The job that a queued export starts with, which freezes its records' keys and queues
            /// the batch that writes them, or, when it fails, tells the user who asked for the export
            /// and deletes the keys that it froze.
            #[derive(::core::clone::Clone, ::laravel::queue::Queueable)]
            pub struct #export_plan {
                user: #user,
                export: ::halogen::export::QueuedExport,
            }

            #[::laravel::queue::job(timeout = ::halogen::export::PLAN_TIMEOUT)]
            impl #export_plan {
                async fn handle(self) -> ::laravel::Result<()> {
                    self.export.plan(&self.user).await
                }

                async fn failed(self, error: &::laravel::Error) -> ::laravel::Result<()> {
                    let _ = error;
                    let cleaned = self.export.clean_up().await;
                    let notification = self.export.fail::<#user>().await?;
                    (&Notifies(&self.user)).send(notification).await?;
                    cleaned
                }
            }

            /// A job of a queued export, which writes the rows of one range of the records.
            #[derive(::core::clone::Clone, ::laravel::queue::Queueable)]
            pub struct #export_chunk {
                user: #user,
                export: ::halogen::export::QueuedExport,
                chunk: u64,
            }

            #[::laravel::queue::job]
            impl #export_chunk {
                async fn handle(self) -> ::laravel::Result<()> {
                    self.export.write_chunk(&self.user, self.chunk).await
                }
            }

            /// The callback of a queued export's batch, which writes the file and notifies the user who
            /// asked for it, and once every job has run, deletes the jobs' parts.
            #[derive(::core::clone::Clone, ::laravel::queue::Queueable)]
            pub struct #export_finished {
                user: #user,
                export: ::halogen::export::QueuedExport,
            }

            #[::laravel::queue::callback]
            impl #export_finished {
                async fn then(self) -> ::laravel::Result<()> {
                    // The file's format is one of the export's, which the resource declares.
                    let resource = #resource::new();
                    let action = resource
                        .export
                        .as_ref()
                        .ok_or_else(|| ::laravel::Error::msg("the resource no longer has an export"))?;
                    let notification = self.export.finish::<#user>(action).await?;
                    (&Notifies(&self.user)).send(notification).await
                }

                async fn catch(self, error: &::laravel::Error) -> ::laravel::Result<()> {
                    let _ = error;
                    let notification = self.export.fail::<#user>().await?;
                    (&Notifies(&self.user)).send(notification).await
                }

                async fn finally(self) -> ::laravel::Result<()> {
                    self.export.clean_up().await
                }
            }
        }
    });
    let methods = exchange.export.as_ref().map(|_| {
        quote! {
            fn export<'a>(
                &'a self,
                user: &'a #user,
                request: ::halogen::export::ExportRequest,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::core::option::Option<::halogen::export::Export>> {
                ::std::boxed::Box::pin(async move {
                    let ::core::option::Option::Some(action) = &self.export else {
                        return ::core::result::Result::Ok(::core::option::Option::None);
                    };
                    let scope = self.current_scope();
                    ::halogen::macro_support::Trace::new(::halogen::ResourceIdentity::<#user>::slug(self), "export")
                        .authorize(exchange_access(user, scope, ::halogen::ResourceAbility::Export, false))
                        .await?
                        .authorize()?;
                    let engine = self.engine(::core::option::Option::Some(user));
                    ::core::result::Result::Ok(::core::option::Option::Some(
                        ::halogen::macro_support::export(engine, action, request).await?,
                    ))
                })
            }

            fn queue_export_batch<'a>(
                &'a self,
                user: &'a #user,
                export: ::halogen::export::QueuedExport,
            ) -> ::halogen::macro_support::BoxFuture<'a, ()> {
                ::std::boxed::Box::pin(async move {
                    let scope = self.current_scope();
                    ::halogen::macro_support::Trace::new(::halogen::ResourceIdentity::<#user>::slug(self), "export")
                        .authorize(exchange_access(user, scope, ::halogen::ResourceAbility::Export, false))
                        .await?
                        .authorize()?;
                    let engine = self.engine(::core::option::Option::Some(user));
                    let export = ::halogen::macro_support::plan_export(engine, export).await?;
                    let jobs: ::std::vec::Vec<#export_chunk> = (0..export.chunks())
                        .map(|chunk| #export_chunk {
                            user: ::core::clone::Clone::clone(user),
                            export: ::core::clone::Clone::clone(&export),
                            chunk,
                        })
                        .collect();
                    let finished = || #export_finished {
                        user: ::core::clone::Clone::clone(user),
                        export: ::core::clone::Clone::clone(&export),
                    };
                    ::laravel::queue::batch(jobs)
                        .name(export.batch_name())
                        .then(finished())
                        .catch(finished())
                        .finally(finished())
                        .await?;
                    ::core::result::Result::Ok(())
                })
            }

            fn export_chunk<'a>(
                &'a self,
                user: &'a #user,
                export: &'a ::halogen::export::QueuedExport,
                chunk: u64,
            ) -> ::halogen::macro_support::BoxFuture<'a, ()> {
                ::std::boxed::Box::pin(async move {
                    let ::core::option::Option::Some(action) = &self.export else {
                        return ::core::result::Result::Err(::laravel::abort(404));
                    };
                    let scope = self.current_scope();
                    ::halogen::macro_support::Trace::new(::halogen::ResourceIdentity::<#user>::slug(self), "export")
                        .authorize(exchange_access(user, scope, ::halogen::ResourceAbility::Export, false))
                        .await?
                        .authorize()?;
                    let engine = self.engine(::core::option::Option::Some(user));
                    ::halogen::macro_support::export_chunk(engine, action, export, chunk).await
                })
            }

            fn export_file_disk(&self) -> ::core::option::Option<&str> {
                self.export.as_ref().and_then(::halogen::export::ExportSpec::file_disk_name)
            }

            fn export_content_type(&self, extension: &str) -> ::core::option::Option<&'static str> {
                self.export.as_ref().and_then(|export| export.file_content_type(extension))
            }

            fn has_queued_export(&self) -> bool {
                self.export.as_ref().is_some_and(::halogen::export::ExportSpec::can_queue)
            }

            fn queue_export<'a>(
                &'a self,
                user: &'a #user,
                export: ::halogen::export::QueuedExport,
            ) -> ::halogen::macro_support::BoxFuture<'a, ()> {
                ::std::boxed::Box::pin(async move {
                    let plan = #export_plan {
                        user: ::core::clone::Clone::clone(user),
                        export,
                    };
                    ::halogen::macro_support::enqueue(::laravel::queue::dispatch(plan)).await?;
                    ::core::result::Result::Ok(())
                })
            }
        }
    });
    ExportCode { items, methods }
}
