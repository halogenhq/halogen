use proc_macro2::TokenStream;
use quote::quote;

use super::Declaration;
use super::export::{Exchange, ExportCode, export_code};
use super::global_search::{GlobalSearchCode, global_search};
use super::queued::{Queued, notify, queued};
use super::reordering::{Reordering, reordering};
use crate::import::{ImportCode, import_code};

pub(super) struct Capabilities {
    pub(super) items: TokenStream,
    /// The capabilities' methods of `TypedResource`.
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
    let development_methods = (is_resource && cfg!(feature = "dev-mcp")).then(|| super::development::find_user(user));
    let activity_methods =
        (is_resource && !args.without_activity_log).then(|| crate::activity_log::activity_reach(user));
    let discussion_methods = (is_resource && args.discussions).then(|| crate::discussion::typed_methods(user));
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
    } = global_search(args, (resource, user), &declaration.policy(), items, manager.is_some())?;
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
            #development_methods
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
