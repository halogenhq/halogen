//! The capabilities that a resource adds to its records' pages, each the `Resource` methods and the
//! items of a feature of its own: the export and the import, saved views, AI access, what it opens
//! to the panel's clients, the activity log, discussions, queued actions, the global search and the
//! reordering. A relation manager's tab has none of them but its queued actions and the global
//! search's check.

use proc_macro2::TokenStream;
use quote::quote;

use super::Declaration;
use super::export::{Exchange, ExportCode, export_code};
use super::global_search::{GlobalSearchCode, global_search};
use super::queued::{Queued, notify, queued};
use super::reordering::{Reordering, reordering};
use crate::import::{ImportCode, import_code};

/// The capabilities' code.
pub(super) struct Capabilities {
    /// The items of the expansion's `const` block.
    pub(super) items: TokenStream,
    /// The methods of the `impl Resource`.
    pub(super) methods: TokenStream,
}

pub(super) fn capabilities(declaration: &Declaration, exchange: &Exchange) -> syn::Result<Capabilities> {
    let Declaration {
        args,
        resource,
        user,
        user_parameter,
        manager,
        items,
        ..
    } = *declaration;
    let is_resource = manager.is_none();
    // A queue restores a job by its type, so a resource or a manager generic over the user queues no
    // run: its queued actions answer `404`.
    let queues = user_parameter.is_none();
    let notify = queues.then(notify);
    let (queued_items, queue_method) = match queues.then(|| queued(resource, user)) {
        Some(Queued { items, methods }) => (Some(items), Some(methods)),
        None => (None, None),
    };
    let ExportCode {
        items: export_items,
        methods: export_method,
    } = export_code(declaration, exchange);
    let share_views_method = is_resource.then(|| crate::saved_view::share_views_method(user));
    let revoke_ai_access_method = is_resource.then(|| crate::access_token::revoke_ai_access_method(user));
    let exposure_methods = is_resource.then(|| super::exposure::methods(user));
    let activity_methods =
        (is_resource && !args.without_activity_log).then(|| crate::activity_log::resource_methods(user));
    let discussion_methods = (is_resource && args.discussions).then(|| crate::discussion::resource_methods(user));
    let ability_method = exchange.ability_method(user);
    let ImportCode {
        items: import_items,
        methods: import_methods,
    } = match &exchange.import {
        Some(_) => import_code(resource, user),
        None => ImportCode {
            items: TokenStream::new(),
            methods: TokenStream::new(),
        },
    };
    let GlobalSearchCode {
        items: global_search_items,
        methods: global_search_methods,
    } = global_search(args, resource, user, items, manager.is_some())?;
    let Reordering {
        items: reorder_items,
        methods: reorder_methods,
    } = reordering(declaration)?;
    Ok(Capabilities {
        items: quote! {
            #notify

            #export_items
            #queued_items

            #import_items

            #global_search_items

            #reorder_items
        },
        methods: quote! {
            #ability_method
            #share_views_method
            #revoke_ai_access_method
            #exposure_methods
            #activity_methods
            #discussion_methods
            #export_method
            #queue_method

            #import_methods
            #global_search_methods
            #reorder_methods
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resource::declared;

    #[test]
    fn a_resource_has_the_capabilities_that_it_declares() {
        let args = quote!(model = Post, policy = PostPolicy, discussions);
        declared(args, quote!(impl PostResource {}), |declaration| {
            let exchange = Exchange::of(declaration).unwrap();
            let Capabilities { items, methods } = capabilities(declaration, &exchange).unwrap();
            let (items, methods) = (items.to_string(), methods.to_string());
            assert!(items.contains("struct Notifies"), "{items}");
            assert!(items.contains("pub struct PostResourceQueuedRun"), "{items}");
            assert!(methods.contains("fn queue_run"), "{methods}");
            assert!(!methods.contains("fn export <"), "{methods}");
        });
    }
}
