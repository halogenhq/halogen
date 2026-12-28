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
            Some(call) => quote!(::core::option::Option::Some(::halogen::macro_support::ExportSpec::from(#call(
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
}

pub(super) struct ExportCode {
    pub(super) items: Option<TokenStream>,
    pub(super) methods: Option<TokenStream>,
}

pub(super) fn export_code(declaration: &Declaration, exchange: &Exchange) -> ExportCode {
    let Declaration {
        resource,
        user,
        manager,
        ..
    } = *declaration;
    // A resource is a newtype of its declared resource, and a relation manager holds its parts beside its header.
    let parts = match manager {
        None => quote!(resource.0),
        Some(_) => quote!(resource.parts),
    };
    let export_plan = format_ident!("{resource}ExportPlan");
    let export_chunk = format_ident!("{resource}ExportChunk");
    let export_finished = format_ident!("{resource}ExportFinished");
    let export_finish = format_ident!("{resource}ExportFinish");
    let items = exchange.export.as_ref().map(|_| {
        quote! {
            impl ::halogen::export::ExportJobs for #resource {
                type Plan = #export_plan;
                type Chunk = #export_chunk;
                type Finished = #export_finished;
                type Finish = #export_finish;
            }

            /// The job that a queued export starts with, which freezes its records' keys and queues
            /// the batch that writes them, or, when it fails, queues the job that tells the user who
            /// asked for the export.
            #[derive(::core::clone::Clone, ::laravel::queue::Queueable)]
            pub struct #export_plan {
                user: #user,
                export: ::halogen::export::QueuedExport,
            }

            #[::laravel::queue::job(
                tries = 3,
                backoff = ::halogen::macro_support::RETRY_AFTER,
                timeout = ::halogen::macro_support::PLAN_TIMEOUT,
            )]
            impl #export_plan {
                async fn handle(self) -> ::laravel::Result<()> {
                    self.export.plan(&self.user).await
                }

                async fn failed(self, error: &::laravel::Error) -> ::laravel::Result<()> {
                    let _ = error;
                    #export_finish::queue(self.user, self.export, true).await
                }
            }

            /// A job of a queued export, which writes the rows of one range of the records.
            #[derive(::core::clone::Clone, ::laravel::queue::Queueable)]
            pub struct #export_chunk {
                user: #user,
                export: ::halogen::export::QueuedExport,
                chunk: u64,
            }

            #[::laravel::queue::job(
                tries = 3,
                backoff = ::halogen::macro_support::RETRY_AFTER,
                timeout = ::halogen::macro_support::CHUNK_TIMEOUT,
            )]
            impl #export_chunk {
                async fn handle(self) -> ::laravel::Result<()> {
                    self.export.write_chunk(&self.user, self.chunk).await
                }
            }

            /// The callback of a queued export's batch. It runs once and its error is only logged, so it
            /// queues the job that the queue tries again.
            #[derive(::core::clone::Clone, ::laravel::queue::Queueable)]
            pub struct #export_finished {
                user: #user,
                export: ::halogen::export::QueuedExport,
            }

            #[::laravel::queue::callback]
            impl #export_finished {
                async fn then(self) -> ::laravel::Result<()> {
                    #export_finish::queue(self.user, self.export, false).await
                }

                async fn catch(self, error: &::laravel::Error) -> ::laravel::Result<()> {
                    let _ = error;
                    #export_finish::queue(self.user, self.export, true).await
                }
            }

            /// The last job of a queued export, which writes the file and links the user who asked for
            /// it to it, or tells them that the export failed, and then deletes the jobs' parts.
            #[derive(::core::clone::Clone, ::laravel::queue::Queueable)]
            pub struct #export_finish {
                user: #user,
                export: ::halogen::export::QueuedExport,
                has_failed: bool,
            }

            impl #export_finish {
                async fn queue(
                    user: #user,
                    export: ::halogen::export::QueuedExport,
                    has_failed: bool,
                ) -> ::laravel::Result<()> {
                    let finish = Self { user, export, has_failed };
                    ::halogen::macro_support::enqueue(::laravel::queue::dispatch(finish)).await?;
                    ::core::result::Result::Ok(())
                }
            }

            #[::laravel::queue::job(
                tries = 3,
                backoff = ::halogen::macro_support::RETRY_AFTER,
                timeout = ::halogen::macro_support::PLAN_TIMEOUT,
            )]
            impl #export_finish {
                async fn handle(self) -> ::laravel::Result<()> {
                    if self.export.is_told().await? {
                        return ::core::result::Result::Ok(());
                    }
                    let notification = if self.has_failed {
                        self.export.fail::<#user>().await?
                    } else {
                        // The file's format is one of the export's, which the resource declares.
                        let resource = #resource::new();
                        let action = #parts
                            .export
                            .as_ref()
                            .ok_or_else(|| ::laravel::Error::msg("the resource no longer has an export"))?;
                        self.export.finish::<#user>(action).await?
                    };
                    (&Notifies(&self.user)).send(self.export.followed(), notification).await?;
                    self.export.clean_up().await;
                    ::core::result::Result::Ok(())
                }

                async fn failed(self, error: &::laravel::Error) -> ::laravel::Result<()> {
                    let _ = error;
                    if self.has_failed {
                        return ::core::result::Result::Ok(());
                    }
                    Self::queue(self.user, self.export, true).await
                }
            }
        }
    });
    let methods = exchange.export.as_ref().map(|_| {
        quote! {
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

            fn queue_export_batch<'a>(
                &'a self,
                user: &'a #user,
                export: ::halogen::export::QueuedExport,
            ) -> ::halogen::macro_support::BoxFuture<'a, ()> {
                ::std::boxed::Box::pin(async move {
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
                    let batch = ::laravel::queue::batch(jobs)
                        .name(export.batch_name())
                        .then(finished())
                        .catch(finished())
                        .await?;
                    export.follow_batch::<#user>(batch).await;
                    ::core::result::Result::Ok(())
                })
            }
        }
    });
    ExportCode { items, methods }
}
