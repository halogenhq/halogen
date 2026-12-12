//! The code of a resource's import (P17, P39): its durable workflow, the workflow's jobs and batch
//! callback, and its methods of `Resource`, which write a row, record it with its write, and start
//! the workflow.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Ident, LitStr, Path};

/// An import's code: the items beside the resource, and its methods of `Resource`.
pub(crate) struct ImportCode {
    pub items: TokenStream,
    pub methods: TokenStream,
}

/// The import's code of `resource`, whose panel's user is `user`. It names the helpers that
/// `#[halogen::resource]` generates beside the resource: `connection`, `transaction`, `scoped`,
/// `first`, `lookup_literal`, `route_key`, `to_json` and `Notifies`.
pub(crate) fn import_code(resource: &Ident, user: &Path) -> ImportCode {
    let workflow = format_ident!("{resource}Import");
    let chunk = format_ident!("{resource}ImportChunk");
    let batch_finished = format_ident!("{resource}ImportBatchFinished");
    // Runs in flight find their workflow by its name, which a stable one keeps across a move of the
    // resource to another module.
    let name = LitStr::new(&format!("halogen.import.{resource}"), resource.span());
    let items = quote! {
        /// The durable run of an import into the resource's records, as `halogen::import` describes
        /// it: a queue batch for each ten chunks of the file, which the run waits for once, and the
        /// notification of how it went.
        #[derive(::laravel::queue::Queueable)]
        pub struct #workflow {
            user: #user,
            import: ::halogen::import::QueuedImport,
        }

        #[::laravel::workflow::workflow(name = #name)]
        impl #workflow {
            async fn handle(self, run: &::laravel::workflow::Run) -> ::laravel::Result<()> {
                let import = &self.import;
                let batches = run
                    .step("plan", async { ::core::result::Result::Ok(import.batches()) })
                    .await?;
                for (batch, chunks) in batches.into_iter().enumerate() {
                    let token = import.batch_token(batch);
                    run.step(::std::format!("dispatch batch {batch}"), async {
                        let jobs: ::std::vec::Vec<#chunk> = chunks
                            .clone()
                            .map(|chunk| #chunk {
                                run: run.id(),
                                user: ::core::clone::Clone::clone(&self.user),
                                import: ::core::clone::Clone::clone(import),
                                chunk,
                            })
                            .collect();
                        let batch = ::laravel::queue::batch(jobs)
                            .name(import.batch_name())
                            .allow_failures()
                            .finally(#batch_finished {
                                import: ::core::clone::Clone::clone(import),
                                token: ::core::clone::Clone::clone(&token),
                            });
                        // On the `sync` queue the batch's jobs run inside this step, so the step
                        // holds its dispatch by pointer.
                        ::halogen::macro_support::boxed(|| ::core::future::IntoFuture::into_future(batch)).await?;
                        ::core::result::Result::Ok(())
                    })
                    .await?;
                    run.wait_for::<()>(&token).await?;
                    run.step(
                        ::std::format!("complete batch {batch}"),
                        import.complete(run.id(), &self.user, chunks),
                    )
                    .await?;
                }
                // The files stay until the user is told, so that a notification that fails sends
                // again from them.
                run.step("finish", async {
                    let notification = import.finish(&self.user).await?;
                    (&Notifies(&self.user)).send(notification).await
                })
                .await?;
                run.step("forget", import.discard()).await
            }

            // A failed run keeps its files and the record of its rows, which `workflow:retry`
            // resumes it from, until `halogen:prune` deletes them past the retention.
            async fn failed(self, error: &::laravel::Error) -> ::laravel::Result<()> {
                let _ = error;
                let notification = self.import.fail::<#user>().await?;
                (&Notifies(&self.user)).send(notification).await
            }
        }

        impl ::halogen::import::DurableImport for #resource {
            type Workflow = #workflow;

            fn workflow(user: #user, import: ::halogen::import::QueuedImport) -> #workflow {
                #workflow { user, import }
            }
        }

        /// A job of an import, which writes the rows of one chunk of the file.
        #[derive(::laravel::queue::Queueable)]
        struct #chunk {
            run: ::laravel::workflow::RunId,
            user: #user,
            import: ::halogen::import::QueuedImport,
            chunk: u64,
        }

        // Once at most: a job reclaimed from a stopped worker fails rather than running again, and
        // the run's `complete batch` step writes what it left, skipping the rows that it wrote.
        #[::laravel::queue::job(tries = 1)]
        impl #chunk {
            async fn handle(self) -> ::laravel::Result<()> {
                ::halogen::macro_support::boxed(|| self.import.run_chunk(self.run, &self.user, self.chunk)).await
            }
        }

        /// The callback of a batch of an import, which resumes the run waiting for it, or, when the
        /// run was cancelled, deletes the import's files.
        #[derive(::laravel::queue::Queueable)]
        struct #batch_finished {
            import: ::halogen::import::QueuedImport,
            token: ::std::string::String,
        }

        #[::laravel::queue::callback]
        impl #batch_finished {
            async fn finally(self) -> ::laravel::Result<()> {
                let resumed = ::laravel::workflow::resume(self.token, ()).await?;
                if resumed == ::laravel::workflow::Resumed::NotFound {
                    self.import.discard().await?;
                }
                ::core::result::Result::Ok(())
            }
        }
    };
    let methods = quote! {
        fn importer(&self) -> ::core::option::Option<&::halogen::import::Importer> {
            self.import.as_ref().map(::halogen::import::ImportAction::importer)
        }

        fn import_row<'a>(
            &'a self,
            user: &'a #user,
            mut input: Map<String, Value>,
            related: &'a [(&'a str, &'a dyn ::halogen::Resource<#user>)],
            database_transactions: bool,
            imported: ::core::option::Option<::halogen::import::ImportedRow<'a>>,
        ) -> ::halogen::macro_support::BoxFuture<'a, bool> {
            ::std::boxed::Box::pin(async move {
                let ::core::option::Option::Some(import) = &self.import else {
                    return ::core::result::Result::Err(::laravel::abort(404));
                };
                let importer = import.importer();
                // The value of the column that resolves the row's record, as the form's field writes it,
                // such as an address lowercased.
                let resolve = match importer.resolve_column() {
                    ::core::option::Option::Some(name) => {
                        let value = input.get(name).cloned().unwrap_or(Value::Null);
                        let value = match self.form.fields().find(|field| field.name() == name) {
                            ::core::option::Option::Some(field) => field.dehydrate_state(value),
                            ::core::option::Option::None => value,
                        };
                        lookup_literal(name, ::core::clone::Clone::clone(&value)).map(|literal| (name, value, literal))
                    }
                    ::core::option::Option::None => ::core::option::Option::None,
                };
                // Rows of chunks that run at once, and of imports that overlap, find and write their
                // record one at a time, so that two rows of one record create it once. The lock is taken
                // before the row's transaction and outlives its commit.
                let lock = match &resolve {
                    ::core::option::Option::Some((name, value, _)) => ::core::option::Option::Some(
                        ::halogen::import::record_lock(::halogen::ResourceIdentity::slug(::halogen::Resource::<#user>::identity(self)), name, value)?,
                    ),
                    ::core::option::Option::None => ::core::option::Option::None,
                };
                // Boxed, as the transaction's closure holds it: on the `sync` queue the whole run
                // nests inside the request that starts it, and the stack holds every level of it.
                let write = ::std::boxed::Box::pin(async move {
                    let scope = self.current_scope();
                    let resolved = match resolve {
                        ::core::option::Option::Some((name, _, literal)) => {
                            first(scoped(user, scope).filter(column(name).eq(literal))).await?
                        }
                        ::core::option::Option::None => ::core::option::Option::None,
                    };
                    match resolved {
                        ::core::option::Option::Some(record) => {
                            // The update writes the file's columns alone, and the record keeps the rest.
                            let key = route_key(&to_json(&record)?)?;
                            let names: ::std::vec::Vec<::std::string::String> = input.keys().cloned().collect();
                            let imported: ::std::vec::Vec<&str> =
                                names.iter().map(::std::string::String::as_str).collect();
                            self.update_input(user, &key, input, related, database_transactions, ::core::option::Option::Some(&imported))
                                .await?;
                        }
                        ::core::option::Option::None if import.is_update_only() => {
                            return ::core::result::Result::Ok(false);
                        }
                        ::core::option::Option::None => {
                            importer.fill(&mut input);
                            self.store_input(&self.form, user, input, related, database_transactions, ::core::option::Option::Some(&importer.names()), ::core::option::Option::None)
                                .await?;
                        }
                    }
                    ::core::result::Result::Ok(true)
                });
                // The row is recorded with its write, so that a chunk that runs again skips it.
                let recorded = async move || match imported {
                    ::core::option::Option::None => write.await,
                    ::core::option::Option::Some(imported) => {
                        transaction(true, async move || {
                            let written = write.await?;
                            if written {
                                connection()?
                                    .table(::halogen::import::IMPORTED_ROWS_TABLE)
                                    .insert(::laravel::db::values! {
                                        import_id: imported.import,
                                        line: i64::try_from(imported.line).unwrap_or(i64::MAX),
                                    })
                                    .await?;
                            }
                            ::core::result::Result::Ok(written)
                        })
                        .await
                    }
                };
                match &lock {
                    ::core::option::Option::Some(lock) => {
                        let wait = ::laravel::time::ToSpan::seconds(::halogen::import::RECORD_LOCK_SECONDS);
                        lock.block(wait).get(recorded).await
                    }
                    ::core::option::Option::None => recorded().await,
                }
            })
        }

        fn imported_lines<'a>(
            &'a self,
            import: &'a str,
            lines: ::core::ops::Range<u64>,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::std::vec::Vec<u64>> {
            ::std::boxed::Box::pin(async move {
                let line = |line: u64| i64::try_from(line).unwrap_or(i64::MAX);
                let written: ::std::vec::Vec<i64> = connection()?
                    .table(::halogen::import::IMPORTED_ROWS_TABLE)
                    .filter(::laravel::db::col("import_id").eq(import))
                    .filter(::laravel::db::col("line").ge(line(lines.start)))
                    .filter(::laravel::db::col("line").lt(line(lines.end)))
                    .pluck("line")
                    .await?;
                ::core::result::Result::Ok(written.into_iter().filter_map(|line| u64::try_from(line).ok()).collect())
            })
        }

        fn prune_imported_rows<'a>(&'a self, before: &'a str) -> ::halogen::macro_support::BoxFuture<'a, ()> {
            ::std::boxed::Box::pin(async move {
                connection()?
                    .table(::halogen::import::IMPORTED_ROWS_TABLE)
                    .filter(::laravel::db::col("import_id").lt(before))
                    .delete()
                    .await?;
                ::core::result::Result::Ok(())
            })
        }

        fn queue_import<'a>(
            &'a self,
            user: &'a #user,
            import: ::halogen::import::QueuedImport,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::workflow::RunId> {
            ::std::boxed::Box::pin(async move {
                let workflow = #workflow {
                    user: ::core::clone::Clone::clone(user),
                    import: ::core::clone::Clone::clone(&import),
                };
                let start = ::laravel::workflow::Workflow::start(workflow).unique(import.unique_key());
                let start = import.tokens().into_iter().fold(start, |start, token| start.claim(token));
                // The sync queue runs the entire workflow inline, so give it a stack apart from the HTTP request.
                let started = ::laravel::task::spawn(async move { start.await }).await??;
                match started {
                    ::laravel::workflow::Started::Existing(_) => {
                        import.discard().await?;
                        ::core::result::Result::Err(::halogen::import::QueuedImport::already_running::<#user>().await?)
                    }
                    started => ::core::result::Result::Ok(started.id()),
                }
            })
        }

        fn has_imported_rows_table(&self) -> ::halogen::macro_support::BoxFuture<'_, bool> {
            ::std::boxed::Box::pin(async move {
                connection()?.schema().has_table(::halogen::import::IMPORTED_ROWS_TABLE).await
            })
        }

        fn imported_rows_connection(&self) -> ::core::option::Option<&'static str> {
            <ResourceModel as ::laravel::model::Model>::META.connection
        }
    };
    ImportCode { items, methods }
}
