use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Ident, Path};

pub(crate) struct ImportCode {
    pub items: TokenStream,
    pub methods: TokenStream,
}

pub(crate) fn import_code(resource: &Ident, user: &Path) -> ImportCode {
    let workflow = format_ident!("{resource}Import");
    let chunk = format_ident!("{resource}ImportChunk");
    let batch_finished = format_ident!("{resource}ImportBatchFinished");
    // The workflow, its job and its callback take laravel's names, their types' paths, so that two
    // resources of one name in two modules each import, as their jobs did.
    let items = quote! {
        /// The durable run of an import into the resource's records, as `halogen::import` describes
        /// it: a queue batch for each ten chunks of the file, which the run waits for once, and the
        /// notification of how it went.
        #[derive(::laravel::queue::Queueable)]
        pub struct #workflow {
            user: #user,
            import: ::halogen::import::QueuedImport,
        }

        #[::laravel::workflow::workflow]
        impl #workflow {
            async fn handle(self, run: &::laravel::workflow::Run) -> ::laravel::Result<()> {
                let run_id = run.id();
                let dispatch = |chunks: ::core::ops::Range<u64>, batch: usize| -> ::halogen::macro_support::BoxFuture<'static, ::laravel::queue::BatchId> {
                    let (user, import) = (::core::clone::Clone::clone(&self.user), ::core::clone::Clone::clone(&self.import));
                    ::std::boxed::Box::pin(async move {
                        let jobs: ::std::vec::Vec<#chunk> = chunks
                            .map(|chunk| #chunk {
                                run: run_id,
                                user: ::core::clone::Clone::clone(&user),
                                import: ::core::clone::Clone::clone(&import),
                                chunk,
                            })
                            .collect();
                        let pending = ::laravel::queue::batch(jobs)
                            .name(import.batch_name())
                            .allow_failures()
                            .finally(#batch_finished {
                                import: ::core::clone::Clone::clone(&import),
                                run: run_id,
                                batch,
                            });
                        ::halogen::macro_support::enqueue(pending).await
                    })
                };
                fn notify(user: &#user, notification: ::halogen::Notification) -> ::halogen::macro_support::BoxFuture<'_, ()> {
                    ::std::boxed::Box::pin(async move { (&Notifies(user)).send(notification).await })
                }
                self.import.run(run, &self.user, &dispatch, &notify).await
            }

            // A failed run keeps its files and the record of its rows, which "Try again" in the
            // panel and `workflow:retry` resume it from, until `halogen:prune` deletes them past the
            // retention.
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
            run: ::laravel::workflow::RunId,
            batch: usize,
        }

        #[::laravel::queue::callback]
        impl #batch_finished {
            async fn finally(self) -> ::laravel::Result<()> {
                self.import.finish_batch(self.run, self.batch).await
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
            input: Map<String, Value>,
            related: &'a [(&'a str, &'a dyn ::halogen::Resource<#user>)],
            imported: ::core::option::Option<::halogen::import::ImportedRow<'a>>,
        ) -> ::halogen::macro_support::BoxFuture<'a, bool> {
            let ::core::option::Option::Some(import) = &self.import else {
                return ::std::boxed::Box::pin(async { ::core::result::Result::Err(::laravel::abort(404)) });
            };
            ::halogen::macro_support::import_row(
                self.engine(::core::option::Option::Some(user)),
                ::std::boxed::Box::new(::halogen::macro_support::Writing::new(user, related)),
                import.importer(),
                import.is_update_only(),
                input,
                imported,
            )
        }

        fn imported_lines<'a>(
            &'a self,
            import: &'a str,
            lines: ::core::ops::Range<u64>,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::std::vec::Vec<u64>> {
            ::halogen::macro_support::imported_lines(model_facts(), import, lines)
        }

        fn prune_imported_rows<'a>(&'a self, imports: &'a [::std::string::String]) -> ::halogen::macro_support::BoxFuture<'a, ()> {
            ::halogen::macro_support::prune_imported_rows(model_facts(), imports)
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
                // A retry reads the list of a run that no worker has taken yet.
                let start = ::laravel::workflow::Workflow::start(workflow)
                    .unique(import.unique_key())
                    .attribute(::halogen::import::LIST_ATTRIBUTE, import.unique_key());
                let start = import.tokens().into_iter().fold(start, |start, token| start.claim(token));
                match ::halogen::macro_support::enqueue(start).await? {
                    ::laravel::workflow::Started::Existing(_) => {
                        import.discard().await?;
                        ::core::result::Result::Err(::halogen::import::QueuedImport::already_running::<#user>().await?)
                    }
                    started => ::core::result::Result::Ok(started.id()),
                }
            })
        }

        fn has_imported_rows_table(&self) -> ::halogen::macro_support::BoxFuture<'_, bool> {
            ::halogen::macro_support::has_imported_rows_table(model_facts())
        }

        fn imported_rows_connection(&self) -> ::core::option::Option<&'static str> {
            <ResourceModel as ::laravel::model::Model>::META.connection
        }
    };
    ImportCode { items, methods }
}
