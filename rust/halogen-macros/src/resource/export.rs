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
            Some(call) => quote!(::core::option::Option::Some(#call(
                ::halogen::export::ExportAction::with_relation_keys([#(#relation_keys),*])
            ))),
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
    let Declaration {
        resource, model, user, ..
    } = *declaration;
    let export_plan = format_ident!("{resource}ExportPlan");
    let export_chunk = format_ident!("{resource}ExportChunk");
    let export_finished = format_ident!("{resource}ExportFinished");
    let items = exchange.export.as_ref().map(|_| {
        quote! {
            /// The pages of the first `row_cap` of `matching`'s records in `sort`'s order, with the
            /// relations of the `shown` columns: one query sorts them and reads their keys, and each
            /// page then loads its records by key.
            fn sorted_pages(
                matching: ::laravel::db::Builder<ResourceModel>,
                sort: Sort,
                row_cap: u64,
                shown: ::std::vec::Vec<::std::string::String>,
                slug: ::std::string::String,
            ) -> ::laravel::stream::BoxStream<'static, ::laravel::Result<::std::vec::Vec<ResourceModel>>> {
                ::std::boxed::Box::pin(::laravel::stream::try_stream! {
                    let keys = in_order(::core::clone::Clone::clone(&matching), &sort)
                        .limit(row_cap)
                        .select_column(qualified(<ResourceModel as ::laravel::model::Model>::META.key.name()));
                    let keys: ::std::vec::Vec<<ResourceModel as ::laravel::model::Model>::Key> =
                        ::halogen::macro_support::Trace::new(&slug, "export").query(keys.get()).await?;
                    let mut pages = frozen_pages(matching, keys, (shown, sort.trash), slug);
                    while let ::core::option::Option::Some(page) = ::laravel::stream::TryStreamExt::try_next(&mut pages).await? {
                        yield page;
                    }
                })
            }

            /// The pages of the records whose keys are `keys`, in that order, among `matching`'s, with
            /// their aggregates without the related records in `trash`. A record that left `matching`
            /// since, as one deleted, out of the user's scope or of the export's filters now, is left
            /// out.
            fn frozen_pages(
                matching: ::laravel::db::Builder<ResourceModel>,
                keys: ::std::vec::Vec<<ResourceModel as ::laravel::model::Model>::Key>,
                (shown, trash): (::std::vec::Vec<::std::string::String>, RelatedTrash),
                slug: ::std::string::String,
            ) -> ::laravel::stream::BoxStream<'static, ::laravel::Result<::std::vec::Vec<ResourceModel>>> {
                ::std::boxed::Box::pin(::laravel::stream::try_stream! {
                    let shown: ::std::vec::Vec<&str> = shown.iter().map(::std::string::String::as_str).collect();
                    let key = <ResourceModel as ::laravel::model::Model>::META.key;
                    for wanted in keys.chunks(::halogen::export::CHUNK_SIZE as usize) {
                        let builder = eager(::core::clone::Clone::clone(&matching), &shown, &trash).filter(key.is_in(wanted.to_vec()));
                        let found: ::std::vec::Vec<ResourceModel> =
                            ::halogen::macro_support::Trace::new(&slug, "export").query(builder.get()).await?;
                        let mut by_key = ::std::collections::HashMap::with_capacity(found.len());
                        for model in found {
                            by_key.insert(key_value(&model)?.to_string(), model);
                        }
                        let mut page = ::std::vec::Vec::with_capacity(by_key.len());
                        for wanted in wanted {
                            if let ::core::option::Option::Some(model) = by_key.remove(&::halogen::json::to_value(wanted)?.to_string()) {
                                page.push(model);
                            }
                        }
                        yield page;
                    }
                })
            }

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
                    let notification = self.export.finish::<#user, _>(action).await?;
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

            impl #resource {
                /// `export` with its records frozen: their keys, in the list's order, which one query
                /// reads, split into ranges of `RANGE_ROWS`, one for each job.
                async fn plan_export(
                    &self,
                    user: &#user,
                    export: ::halogen::export::QueuedExport,
                    scope: Scope<'_>,
                ) -> ::laravel::Result<::halogen::export::QueuedExport> {
                    let table = self.table.for_user(::core::option::Option::Some(user)).await?;
                    let mut request = ::core::clone::Clone::clone(export.request());
                    request.query = ::halogen::macro_support::validate_filters(&table, request.query).await?;
                    let sort = Sort::of(&table, &request.query, related_trash(::core::option::Option::Some(user)).await?)?;
                    let matching = self.exported(&table, &request, user, scope).await?;
                    let key = qualified(<ResourceModel as ::laravel::model::Model>::META.key.name());
                    let keys = in_order(matching, &sort)
                        .select_column(key)
                        .cursor::<<ResourceModel as ::laravel::model::Model>::Key>();
                    export.freeze(keys).await
                }

                /// The records that `request` exports: those that its query's search, filters and
                /// tab select, or of those, the selected ones.
                async fn exported(
                    &self,
                    table: &::halogen::table::Table<#model>,
                    request: &::halogen::export::ExportRequest,
                    user: &#user,
                    scope: Scope<'_>,
                ) -> ::laravel::Result<::laravel::db::Builder<ResourceModel>> {
                    let (matching, _) = filtered(table, &request.query, user, scope).await?;
                    let ::core::option::Option::Some(keys) = &request.keys else {
                        return ::core::result::Result::Ok(without_keys(matching, &request.except, self.table.selection_limit()));
                    };
                    let keys = Value::from(::core::clone::Clone::clone(keys));
                    let wanted: ::std::vec::Vec<RouteKey> =
                        ::halogen::macro_support::selected_keys(::core::option::Option::Some(keys), self.table.selection_limit())?;
                    let route_key_name = <ResourceModel as ::laravel::model::Model>::META.route_key;
                    ::core::result::Result::Ok(matching.filter(column(route_key_name).is_in(wanted)))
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
                    let trace = ::halogen::macro_support::Trace::new(::halogen::ResourceIdentity::<#user>::slug(self), "export");
                    trace
                        .authorize(exchange_access(user, scope, ::halogen::ResourceAbility::Export, false))
                        .await?
                        .authorize()?;
                    let table = self.table.for_user(::core::option::Option::Some(user)).await?;
                    let (sheet, format) = action.choose::<#user>(&table, &request).await?;
                    let mut request = request;
                    request.query = ::halogen::macro_support::validate_filters(&table, request.query).await?;
                    let shown = sheet.names();
                    let matching = self.exported(&table, &request, user, scope).await?;
                    let query = &request.query;
                    let rows = trace.query(::core::clone::Clone::clone(&matching).count()).await?;
                    // Pages rather than a cursor, which reads no relation and holds its connection
                    // until it ends, so that the relation columns load with each page.
                    let names = shown.iter().map(|name| ::std::string::String::from(*name)).collect();
                    let slug = ::std::string::String::from(::halogen::ResourceIdentity::<#user>::slug(self));
                    let sort = Sort::of(&table, query, related_trash(::core::option::Option::Some(user)).await?)?;
                    let pages = sorted_pages(matching, sort, action.row_cap(), names, slug);
                    let export = action.prepare((sheet, format), rows, request, pages, move |model: &ResourceModel| {
                        let mut record = to_json(model)?;
                        if let Value::Object(attributes) = &mut record {
                            attributes.extend(relation_values(model, &shown)?);
                        }
                        ::core::result::Result::Ok(record)
                    });
                    ::core::result::Result::Ok(::core::option::Option::Some(export))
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
                    let export = self.plan_export(user, export, scope).await?;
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
                    let slug = ::halogen::ResourceIdentity::<#user>::slug(self);
                    let trace = ::halogen::macro_support::Trace::new(slug, "export");
                    trace
                        .authorize(exchange_access(user, scope, ::halogen::ResourceAbility::Export, false))
                        .await?
                        .authorize()?;
                    let table = self.table.for_user(::core::option::Option::Some(user)).await?;
                    let sheet = export.sheet(action.sheet(&table))?;
                    let shown: ::std::vec::Vec<::std::string::String> =
                        sheet.names().into_iter().map(::std::string::String::from).collect();
                    let mut request = ::core::clone::Clone::clone(export.request());
                    request.query = ::halogen::macro_support::validate_filters(&table, request.query).await?;
                    let matching = self.exported(&table, &request, user, scope).await?;
                    let trash = related_trash(::core::option::Option::Some(user)).await?;
                    let pages = frozen_pages(
                        matching,
                        export.keys(chunk).await?,
                        (::core::clone::Clone::clone(&shown), trash),
                        ::std::string::String::from(slug),
                    );
                    export
                        .write_part(chunk, sheet, pages, move |model: &ResourceModel| {
                            let shown: ::std::vec::Vec<&str> = shown.iter().map(::std::string::String::as_str).collect();
                            let mut record = to_json(model)?;
                            if let Value::Object(attributes) = &mut record {
                                attributes.extend(relation_values(model, &shown)?);
                            }
                            ::core::result::Result::Ok(record)
                        })
                        .await
                })
            }

            fn export_file_disk(&self) -> ::core::option::Option<&str> {
                self.export.as_ref().and_then(::halogen::export::ExportAction::file_disk_name)
            }

            fn export_content_type(&self, extension: &str) -> ::core::option::Option<&'static str> {
                self.export.as_ref().and_then(|export| export.file_content_type(extension))
            }

            fn has_queued_export(&self) -> bool {
                self.export.as_ref().is_some_and(::halogen::export::ExportAction::can_queue)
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
                    ::laravel::queue::dispatch(plan).await?;
                    ::core::result::Result::Ok(())
                })
            }
        }
    });
    ExportCode { items, methods }
}
