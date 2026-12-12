//! The functions that run a bulk action on the selected records, which a resource and a relation
//! manager share.

use proc_macro2::TokenStream;
use quote::quote;

use super::Context;

/// What a bulk run reports of each record that it ran on, beside its `record` and what it was
/// `before`: `version`, the record's version that its undo compares, and `changes`, what the run
/// changed, as the write events carry it. A resource reads both by its own rules, and a relation
/// manager by its related resource's, under whose slug its undo puts the records back.
pub(crate) struct RunReport {
    pub(crate) version: TokenStream,
    pub(crate) changes: TokenStream,
}

/// The functions that run a bulk action on the selected records, which a resource and a relation
/// manager share: beside the action's own `authorize`, `allows` is whether the user may run it on
/// `record`, and `write` runs it on the locked `record`. `title` is the name of the column that titles
/// a record, as an `Option<&str>`.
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
        /// Runs a bulk action on the selected record whose route key is `key`, read again, locked,
        /// and authorized again inside its run's transaction, as a record action's is: `false` when
        /// it is gone, or the action no longer allows it. A record that changed since the user
        /// selected it is skipped, for an action that requires versions.
        async fn run_bulk_key(
            resource: &#resource,
            slug: &str,
            user: &#user,
            run: &::halogen::macro_support::BulkRun<'_, #resource>,
            trace: ::halogen::macro_support::Trace<'_>,
            key: &str,
            scope: Scope<'_>,
        ) -> ::laravel::Result<bool> {
            let ::core::option::Option::Some(mut record) = find_locked(user, key, scope).await? else {
                return ::core::result::Result::Ok(false);
            };
            if !trace.authorize(run.allows(user, &record)).await? || !#allows {
                return ::core::result::Result::Ok(false);
            }
            if run.requires_version() {
                run.check_version(key, current_version(resource, &record)?.as_ref()).await?;
            }
            let before = ::core::clone::Clone::clone(&record);
            #write
            bulk_action_ran(resource, scope, slug, user, run.name(), &before, &record).await?;
            ::core::result::Result::Ok(true)
        }

        /// Dispatches `BulkActionRan` with what the bulk action named `action` changed in the form's
        /// columns of `record`, which was `before`, and keeps the version that the run left `record` at,
        /// inside its transaction, for an undoable run's undo.
        async fn bulk_action_ran(
            resource: &#resource,
            scope: Scope<'_>,
            slug: &str,
            user: &#user,
            action: &str,
            before: &ResourceModel,
            record: &ResourceModel,
        ) -> ::laravel::Result<()> {
            let _ = (resource, scope);
            let (panel, actor, origin) = ::halogen::macro_support::written_by(user)?;
            let key = key_value(record)?;
            ::halogen::macro_support::keep_undo_version(slug, &key, || #version)?;
            ::laravel::event::dispatch(::halogen::events::BulkActionRan {
                panel,
                resource: ::std::string::String::from(slug),
                key,
                actor,
                origin,
                action: ::std::string::String::from(action),
                changes: #changes,
            })
            .await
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
            ::core::result::Result::Ok(match &to_json(record)?[name] {
                Value::Null => ::core::option::Option::None,
                Value::String(title) => ::core::option::Option::Some(::core::clone::Clone::clone(title)),
                title => ::core::option::Option::Some(::std::string::ToString::to_string(title)),
            })
        }
    }
}

/// The body of `run_bulk_action`, which a resource and a relation manager share: each runs its
/// `toolbar_actions` on the records of its scope, with `bulk_items`' functions. The outcome holds each
/// selected key once: a key that finds no record in the scope stays rejected.
pub(crate) fn bulk_run(database_transactions: &TokenStream, user: &syn::Path, allows: &TokenStream) -> TokenStream {
    quote! {
        let bulk_action = self.toolbar_actions.find(action)?;
        let slug = ::halogen::ResourceIdentity::<#user>::slug(self);
        let trace = ::halogen::macro_support::Trace::new(slug, bulk_action.name());
        bulk_action.throttle(user, slug).await?;
        let relationships = ::halogen::action::Relationships::new(self, related);
        let run = bulk_action.prepare(user, input, &relationships).await?.versions(versions);
        let enabled = #database_transactions;
        let route_key_name = <ResourceModel as ::laravel::model::Model>::META.route_key;
        let mut outcome = run.outcome(keys);
        // An atomic run and a collection's run take the records that the action allows together,
        // in one transaction, once the selection is read.
        let together = run.is_atomic() || run.is_all_records();
        let mut allowed = ::std::vec::Vec::new();
        // A run during the request stops between two records once it has spent its time, rather
        // than meet the request's timeout halfway, and the toast tells what it didn't get to.
        let budget = ::halogen::macro_support::TimeBudget::start::<#user>().await?;
        for (index, chunk) in keys.chunks(::halogen::macro_support::BULK_CHUNK).enumerate() {
            if !together && budget.is_spent() {
                for key in &keys[index * ::halogen::macro_support::BULK_CHUNK..] {
                    outcome.set(key, ::core::option::Option::None, budget.not_attempted());
                }
                break;
            }
            let keys: ::std::vec::Vec<RouteKey> =
                chunk.iter().filter_map(|key| ::halogen::macro_support::parse_key(key).ok()).collect();
            let records = trace.query(scoped(user, scope).filter(column(route_key_name).is_in(keys)).get()).await?;
            for record in records {
                let key = route_key(&to_json(&record)?)?;
                let title = record_title(&record)?;
                if let ::core::option::Option::Some(rejected) = trace.authorize(run.rejection(user, &record)).await? {
                    outcome.set(&key, title, rejected);
                    continue;
                }
                if !#allows {
                    outcome.set(&key, title, ::halogen::action::RecordOutcome::Rejected(::core::option::Option::None));
                    continue;
                }
                if together {
                    // Not attempted until the run gets to it.
                    outcome.set(&key, title, ::halogen::action::RecordOutcome::NotAttempted(::core::option::Option::None));
                    allowed.push(key);
                    continue;
                }
                if budget.is_spent() {
                    outcome.set(&key, title, budget.not_attempted());
                    continue;
                }
                // A run that fails, such as a delete that a foreign key restricts, rolls its
                // record back, so that the outcome still tells what the others did.
                let ran = transaction(enabled, async || run_bulk_key(self, slug, user, &run, trace, &key, scope).await).await;
                outcome.record(&key, title, ran);
            }
        }
        if allowed.is_empty() {
            return ::core::result::Result::Ok(outcome);
        }
        if run.is_all_records() {
            let ran = transaction(enabled, async || {
                let mut records = ::std::vec::Vec::with_capacity(allowed.len());
                let mut ran_on = ::std::vec::Vec::with_capacity(allowed.len());
                for key in &allowed {
                    let ::core::option::Option::Some(record) = find_locked(user, key, scope).await? else {
                        continue;
                    };
                    if trace.authorize(run.allows(user, &record)).await? && #allows {
                        if run.requires_version() && run.is_stale(key, current_version(self, &record)?.as_ref()) {
                            continue;
                        }
                        records.push(record);
                        ran_on.push(::core::clone::Clone::clone(key));
                    }
                }
                let before = ::core::clone::Clone::clone(&records);
                let result = trace.write(run.run_all(user, &mut records)).await?;
                for (before, record) in before.iter().zip(&records) {
                    bulk_action_ran(self, scope, slug, user, run.name(), before, record).await?;
                }
                ::core::result::Result::Ok((ran_on, result))
            })
            .await;
            match ran {
                ::core::result::Result::Ok((ran_on, result)) => {
                    // A record that changed or left the user's reach since the selection was read
                    // stays rejected.
                    for key in allowed.iter().filter(|key| !ran_on.contains(key)) {
                        outcome.set(key, ::core::option::Option::None, ::halogen::action::RecordOutcome::Rejected(::core::option::Option::None));
                    }
                    outcome.collect(&ran_on, result);
                }
                ::core::result::Result::Err(error) => outcome.fail_all(&allowed, &error),
            }
            return ::core::result::Result::Ok(outcome);
        }
        // Each record of an atomic run writes in a savepoint of the run's transaction, so that a
        // `Skip` rolls back its record alone, and any other error the whole run, which then
        // fails the record it came from, and leaves the others not attempted. The run promises
        // that, so it takes its transaction even where the resource's writes run without one.
        let mut failed = ::core::option::Option::None;
        let ran = transaction(true, async || {
            for key in &allowed {
                match transaction(true, async || run_bulk_key(self, slug, user, &run, trace, key, scope).await).await {
                    ::core::result::Result::Err(error) if !error.is::<::halogen::action::Skip>() => {
                        failed = ::core::option::Option::Some(::core::clone::Clone::clone(key));
                        return ::core::result::Result::Err(error);
                    }
                    ran => outcome.record(key, ::core::option::Option::None, ran),
                }
            }
            ::core::result::Result::Ok(())
        })
        .await;
        if let ::core::result::Result::Err(error) = ran {
            outcome.roll_back(&allowed, failed.as_deref(), &error);
        }
        ::core::result::Result::Ok(outcome)
    }
}
