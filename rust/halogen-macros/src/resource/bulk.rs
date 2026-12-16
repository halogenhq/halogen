use proc_macro2::TokenStream;
use quote::quote;

use super::Context;

pub(crate) struct RunReport {
    pub(crate) version: TokenStream,
    pub(crate) changes: TokenStream,
}

/// A bulk action's run as the engine drives it: the typed run behind the records that the engine
/// reads. `allows` is what the declaration asks of a record beside the action, `write` the run on
/// `record`, `&mut ResourceModel`, in a span of `trace`, and `title` the column that titles the
/// records in the outcome.
pub(crate) fn bulk_items(
    context: &Context,
    allows: TokenStream,
    write: TokenStream,
    title: TokenStream,
    report: RunReport,
) -> TokenStream {
    let RunReport { version, changes } = report;
    let Context { resource, user, .. } = *context;
    quote! {
        struct BulkActionRun<'a> {
            resource: &'a #resource,
            slug: &'a str,
            user: &'a #user,
            run: ::halogen::macro_support::BulkRun<'a, #resource>,
            scope: Scope<'a>,
        }

        impl ::halogen::macro_support::BulkRuns for BulkActionRun<'_> {
            fn name(&self) -> &str {
                self.run.name()
            }

            fn is_atomic(&self) -> bool {
                self.run.is_atomic()
            }

            fn is_all_records(&self) -> bool {
                self.run.is_all_records()
            }

            fn requires_version(&self) -> bool {
                self.run.requires_version()
            }

            fn is_stale(&self, key: &str, current: ::core::option::Option<&Value>) -> bool {
                self.run.is_stale(key, current)
            }

            fn check_version<'a>(
                &'a self,
                key: &'a str,
                current: ::core::option::Option<&'a Value>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ()> {
                ::std::boxed::Box::pin(self.run.check_version(key, current))
            }

            fn outcome(&self, keys: &[::std::string::String]) -> ::halogen::action::BulkOutcome {
                self.run.outcome(keys)
            }

            fn time_budget(&self) -> ::halogen::macro_support::BoxFuture<'_, ::halogen::macro_support::TimeBudget> {
                ::std::boxed::Box::pin(::halogen::macro_support::TimeBudget::start::<#user>())
            }

            fn rejection<'a>(
                &'a self,
                record: &'a ::halogen::ErasedRecord<'a>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::core::option::Option<::halogen::action::RecordOutcome>> {
                ::std::boxed::Box::pin(async move {
                    let (user, run, scope) = (self.user, &self.run, self.scope);
                    let _ = scope;
                    let record: &ResourceModel = record.downcast_ref()?;
                    if let ::core::option::Option::Some(rejected) = run.rejection(user, record).await? {
                        return ::core::result::Result::Ok(::core::option::Option::Some(rejected));
                    }
                    if !#allows {
                        return ::core::result::Result::Ok(::core::option::Option::Some(
                            ::halogen::action::RecordOutcome::Rejected(::core::option::Option::None),
                        ));
                    }
                    ::core::result::Result::Ok(::core::option::Option::None)
                })
            }

            fn allows<'a>(&'a self, record: &'a ::halogen::ErasedRecord<'a>) -> ::halogen::macro_support::BoxFuture<'a, bool> {
                ::std::boxed::Box::pin(async move {
                    let (user, run, scope) = (self.user, &self.run, self.scope);
                    let _ = scope;
                    let record: &ResourceModel = record.downcast_ref()?;
                    ::core::result::Result::Ok(run.allows(user, record).await? && #allows)
                })
            }

            fn run<'a>(
                &'a self,
                trace: ::halogen::macro_support::Trace<'a>,
                record: &'a mut ::halogen::ErasedRecord<'static>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ()> {
                ::std::boxed::Box::pin(async move {
                    let (user, run, scope) = (self.user, &self.run, self.scope);
                    let _ = scope;
                    let record: &mut ResourceModel = record.downcast_mut()?;
                    #write
                    ::core::result::Result::Ok(())
                })
            }

            fn run_all<'a>(
                &'a self,
                records: &'a mut ::std::vec::Vec<::halogen::ErasedRecord<'static>>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::ActionResult> {
                ::std::boxed::Box::pin(async move {
                    let mut typed = ::std::vec::Vec::with_capacity(records.len());
                    for record in ::core::mem::take(records) {
                        typed.push(record.downcast::<ResourceModel>()?);
                    }
                    let result = self.run.run_all(self.user, &mut typed).await;
                    records.extend(typed.into_iter().map(|record| ::halogen::ErasedRecord::owned(self.slug, record)));
                    result
                })
            }

            fn title(
                &self,
                record: &::halogen::ErasedRecord<'_>,
            ) -> ::laravel::Result<::core::option::Option<::std::string::String>> {
                record_title(record.downcast_ref()?)
            }

            fn version(&self, record: &::halogen::ErasedRecord<'_>) -> ::laravel::Result<::core::option::Option<Value>> {
                let (resource, scope) = (self.resource, self.scope);
                let _ = (resource, scope);
                let record: &ResourceModel = record.downcast_ref()?;
                #version
            }

            fn changes(
                &self,
                before: &::halogen::ErasedRecord<'_>,
                record: &::halogen::ErasedRecord<'_>,
            ) -> ::laravel::Result<::std::vec::Vec<::halogen::events::FieldChange>> {
                let scope = self.scope;
                let _ = scope;
                let (before, record): (&ResourceModel, &ResourceModel) = (before.downcast_ref()?, record.downcast_ref()?);
                ::core::result::Result::Ok(#changes)
            }

            fn written_by(&self) -> ::laravel::Result<(::std::string::String, Value, ::halogen::events::Origin)> {
                ::halogen::macro_support::written_by(self.user)
            }
        }

        /// The record's title, as a bulk action's outcome names it: the one that the resource's
        /// `record_title` gives it, or else the value of the column that titles the records, as text.
        fn record_title(record: &ResourceModel) -> ::laravel::Result<::core::option::Option<::std::string::String>> {
            if let ::core::option::Option::Some(title) = own_title(record) {
                return ::core::result::Result::Ok(::core::option::Option::Some(title));
            }
            let name: ::core::option::Option<&str> = #title;
            let ::core::option::Option::Some(name) = name else {
                return ::core::result::Result::Ok(::core::option::Option::None);
            };
            ::core::result::Result::Ok(match ::halogen::macro_support::attribute_of(record, name)? {
                Value::Null => ::core::option::Option::None,
                Value::String(title) => ::core::option::Option::Some(title),
                title => ::core::option::Option::Some(::std::string::ToString::to_string(&title)),
            })
        }
    }
}

/// The body of `run_bulk_action`, which hands the typed run to the engine.
pub(crate) fn bulk_run(database_transactions: &TokenStream, user: &syn::Path) -> TokenStream {
    quote! {
        let bulk_action = self.toolbar_actions.find(action)?;
        let slug = ::halogen::ResourceIdentity::<#user>::slug(self);
        bulk_action.throttle(user, slug).await?;
        let relationships = ::halogen::action::Relationships::new(self, related);
        let run = bulk_action.prepare(user, input, &relationships).await?.versions(versions);
        let run = BulkActionRun {
            resource: self,
            slug,
            user,
            run,
            scope,
        };
        let engine = self.engine(::core::option::Option::Some(user));
        ::halogen::macro_support::run_bulk(engine, &run, keys, #database_transactions).await
    }
}
