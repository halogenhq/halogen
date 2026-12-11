//! The list's export and import (P17), which a relation manager's table doesn't offer: the hooks
//! that configure them, the export's runs, queued in jobs over the records that its plan froze, and
//! the ability that the policy grants to use either.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::Ident;

use super::Declaration;
use crate::columns::{RelationColumn, shown_columns};

/// The resource's `export` and `import` hooks.
pub(super) struct Exchange {
    pub(super) export: Option<Ident>,
    pub(super) import: Option<Ident>,
    /// The relation columns that the export adds, which its `columns` names as the table's do.
    pub(super) export_relations: Vec<RelationColumn>,
}

impl Exchange {
    pub(super) fn of(declaration: &Declaration) -> syn::Result<Self> {
        let model_name = declaration.model_name;
        let list_action = |name: &str, action: &str| match declaration.function(name) {
            Some(function) if declaration.manager.is_some() => Err(syn::Error::new_spanned(
                &function.sig.ident,
                format!(
                    "a relation manager's table offers no {name}: declare `{name}` in the related model's resource"
                ),
            )),
            Some(function) if function.sig.asyncness.is_some() => Err(syn::Error::new_spanned(
                function.sig.asyncness,
                format!(
                    "`{name}` configures the {name} rather than running it, so it isn't `async`: \
                     `fn {name}(action: {action}<{model_name}>) -> {action}<{model_name}>`"
                ),
            )),
            Some(function) => Ok(Some(function.sig.ident.clone())),
            None => Ok(None),
        };
        let export = list_action("export", "ExportAction")?;
        let export_relations = match (&export, declaration.function("export")) {
            (Some(_), Some(export)) => shown_columns(declaration.model, export).relations,
            _ => Vec::new(),
        };
        let import = list_action("import", "ImportAction")?;
        Ok(Self {
            export,
            import,
            export_relations,
        })
    }

    /// The export's action, which reads the relation columns of `relation_keys`, as the constructor
    /// builds it.
    pub(super) fn export_action(&self, relation_keys: &[TokenStream]) -> TokenStream {
        match &self.export {
            Some(name) => quote!(::core::option::Option::Some(Self::#name(
                ::halogen::export::ExportAction::with_relation_keys([#(#relation_keys),*])
            ))),
            None => quote!(::core::option::Option::None),
        }
    }

    /// The import's action, as the constructor builds it.
    pub(super) fn import_action(&self) -> TokenStream {
        match &self.import {
            Some(name) => quote!(::core::option::Option::Some(Self::#name(::halogen::import::ImportAction::new()))),
            None => quote!(::core::option::Option::None),
        }
    }

    /// `can`, whether the user may use the export or the import: the resource offers it, and the
    /// policy's ability lets the user in.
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
                        ::core::result::Result::Ok(is_offered && resource_access(user, ability, is_update_only).await?.allowed())
                    })
                }
            }
        })
    }
}

/// The export's items, its plan and its queued jobs, and its `Resource` methods.
pub(super) struct ExportCode {
    pub(super) items: Option<TokenStream>,
    pub(super) methods: Option<TokenStream>,
}

/// The export's code, when the resource has one.
pub(super) fn export_code(declaration: &Declaration, exchange: &Exchange) -> ExportCode {
    let Declaration {
        resource, model, user, ..
    } = *declaration;
    let export_plan = format_ident!("{resource}ExportPlan");
    let export_chunk = format_ident!("{resource}ExportChunk");
    let export_finished = format_ident!("{resource}ExportFinished");
    let items = exchange.export.as_ref().map(|_| {
        quote! {
            /// The pages of the records whose keys are `keys`, in that order, among `matching`'s:
            /// those of a queued export's job, which its plan froze, with each page's related
            /// records' titles in `titles` until the next one is read, and their aggregates without
            /// the related records in `trash`. A record that left `matching` since, as one deleted,
            /// out of the user's scope or of the export's filters now, is left out.
            fn frozen_pages(
                matching: ::laravel::db::Builder<ResourceModel>,
                keys: ::std::vec::Vec<<ResourceModel as ::laravel::model::Model>::Key>,
                (shown, trash): (::std::vec::Vec<::std::string::String>, RelatedTrash),
                (slug, titles): (::std::string::String, ::std::sync::Arc<::std::sync::Mutex<RelatedTitles>>),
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
                        let read = related_titles(&page, &shown).await?;
                        // The job writes a page's rows before it asks for the next page.
                        *titles.lock().unwrap_or_else(::std::sync::PoisonError::into_inner) = read;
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
                    #resource::new().queue_export_batch(&self.user, self.export).await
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
                    #resource::new().export_chunk(&self.user, &self.export, self.chunk).await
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
                /// Plans `export` once the panel's access rule and the policy's export ability still
                /// let `user` in, and queues its batch: a job for each range of its records, then the
                /// callback.
                async fn queue_export_batch(
                    &self,
                    user: &#user,
                    export: ::halogen::export::QueuedExport,
                ) -> ::laravel::Result<()> {
                    export.authorize(user).await?;
                    ::halogen::macro_support::Trace::new(::halogen::ResourceIdentity::<#user>::slug(self), "export")
                        .authorize(resource_access(user, ::halogen::ResourceAbility::Export, false))
                        .await?
                        .authorize()?;
                    let export = self.plan_export(user, export).await?;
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
                }

                /// `export` with its records frozen: their keys, in the list's order, which one query
                /// reads, split into ranges of `RANGE_ROWS`, one for each job.
                async fn plan_export(
                    &self,
                    user: &#user,
                    export: ::halogen::export::QueuedExport,
                ) -> ::laravel::Result<::halogen::export::QueuedExport> {
                    let scope = self.current_scope();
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

                /// Writes the rows of the queued export's job `chunk`, the records of its range, once
                /// the panel's access rule and the policy's export ability still let `user` in, with
                /// the columns they see.
                async fn export_chunk(
                    &self,
                    user: &#user,
                    export: &::halogen::export::QueuedExport,
                    chunk: u64,
                ) -> ::laravel::Result<()> {
                    export.authorize(user).await?;
                    let ::core::option::Option::Some(action) = &self.export else {
                        return ::core::result::Result::Err(::laravel::abort(404));
                    };
                    let scope = self.current_scope();
                    let slug = ::halogen::ResourceIdentity::<#user>::slug(self);
                    let trace = ::halogen::macro_support::Trace::new(slug, "export");
                    trace
                        .authorize(resource_access(user, ::halogen::ResourceAbility::Export, false))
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
                    let titles = ::std::sync::Arc::new(::std::sync::Mutex::new(RelatedTitles::default()));
                    let pages = frozen_pages(
                        matching,
                        export.keys(chunk).await?,
                        (::core::clone::Clone::clone(&shown), trash),
                        (::std::string::String::from(slug), ::std::sync::Arc::clone(&titles)),
                    );
                    export
                        .write_part(chunk, sheet, pages, move |model: &ResourceModel| {
                            let shown: ::std::vec::Vec<&str> = shown.iter().map(::std::string::String::as_str).collect();
                            let titles = titles.lock().unwrap_or_else(::std::sync::PoisonError::into_inner);
                            let mut record = to_json(model)?;
                            let values = relation_values(model, &record, &shown, &titles)?;
                            if let Value::Object(attributes) = &mut record {
                                attributes.extend(values);
                            }
                            ::core::result::Result::Ok(record)
                        })
                        .await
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
                        .authorize(resource_access(user, ::halogen::ResourceAbility::Export, false))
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
                    // until it ends, so that the relation columns load with each page; each after the
                    // last record of the one before it, rather than at an offset that reads every
                    // record before it again.
                    let names = shown.iter().map(|name| ::std::string::String::from(*name)).collect();
                    let slug = ::std::string::String::from(::halogen::ResourceIdentity::<#user>::slug(self));
                    let sort = Sort::of(&table, query, related_trash(::core::option::Option::Some(user)).await?)?;
                    let titles = ::std::sync::Arc::new(::std::sync::Mutex::new(RelatedTitles::default()));
                    let pages = keyset_pages(matching, sort, names, (slug, ::std::sync::Arc::clone(&titles)));
                    let export = action.prepare((sheet, format), rows, request, pages, move |model: &ResourceModel| {
                        let titles = titles.lock().unwrap_or_else(::std::sync::PoisonError::into_inner);
                        let mut record = to_json(model)?;
                        let values = relation_values(model, &record, &shown, &titles)?;
                        if let Value::Object(attributes) = &mut record {
                            attributes.extend(values);
                        }
                        ::core::result::Result::Ok(record)
                    });
                    ::core::result::Result::Ok(::core::option::Option::Some(export))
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resource::declared;

    #[test]
    fn an_export_queues_its_chunks_and_the_policy_lets_the_user_use_it() {
        let block = quote!(
            impl PostResource {
                fn export(action: ExportAction<Post>) -> ExportAction<Post> {
                    action
                }
            }
        );
        declared(quote!(model = Post, policy = PostPolicy), block, |declaration| {
            let exchange = Exchange::of(declaration).unwrap();
            assert_eq!(exchange.export.as_ref().unwrap().to_string(), "export");
            assert!(exchange.import.is_none());
            let ExportCode { items, methods } = export_code(declaration, &exchange);
            let items = items.unwrap().to_string();
            assert!(items.contains("pub struct PostResourceExportChunk"), "{items}");
            assert!(items.contains("async fn plan_export"), "{items}");
            let methods = methods.unwrap().to_string();
            assert!(methods.contains("fn queue_export"), "{methods}");
            let ability = exchange.ability_method(declaration.user).unwrap().to_string();
            assert!(
                ability.contains("resource_access (user , ability , is_update_only)"),
                "{ability}"
            );
        });
    }

    #[test]
    fn an_export_is_configured_rather_than_run() {
        let block = quote!(
            impl PostResource {
                async fn export(action: ExportAction<Post>) -> ExportAction<Post> {
                    action
                }
            }
        );
        declared(quote!(model = Post, policy = PostPolicy), block, |declaration| {
            let error = Exchange::of(declaration).err().unwrap().to_string();
            assert!(
                error.starts_with("`export` configures the export rather than running it"),
                "{error}"
            );
        });
    }

    #[test]
    fn a_resource_without_an_export_or_an_import_has_no_ability_of_them() {
        declared(
            quote!(model = Post, policy = PostPolicy),
            quote!(impl PostResource {}),
            |declaration| {
                let exchange = Exchange::of(declaration).unwrap();
                assert!(exchange.ability_method(declaration.user).is_none());
                assert_eq!(
                    exchange.import_action().to_string(),
                    ":: core :: option :: Option :: None"
                );
                assert!(export_code(declaration, &exchange).items.is_none());
            },
        );
    }
}
