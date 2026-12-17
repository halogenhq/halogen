use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};

use super::Declaration;
use super::relations::{Aggregate, entry_relation, load_entry_relations, relation_name};
use crate::columns::{EntryRelation, RelatedColumn, entry_relations};

pub(super) struct Infolist {
    pub(super) build: TokenStream,
    pub(super) load_relations: TokenStream,
}

impl Infolist {
    pub(super) fn of(declaration: &Declaration) -> syn::Result<Self> {
        let Declaration {
            model, user, manager, ..
        } = *declaration;
        // Without an infolist, the View page shows the form read-only. A relation manager shows its
        // records in its table and modals, and its trait has no `infolist`.
        let mut infolist_relations = Vec::new();
        let infolist = match declaration.function("infolist").filter(|_| manager.is_none()) {
            Some(infolist) => {
                let call = declaration.call(infolist);
                infolist_relations = entry_relations(model, infolist);
                let relations = infolist_relations.iter().map(entry_relation);
                quote!(::core::option::Option::Some(::halogen::macro_support::InfolistSpec::from(#call(
                    ::halogen::entries::Infolist::with_relations([#(#relations),*])
                ))))
            }
            None => quote!(::core::option::Option::None),
        };
        let loads = load_entry_relations(user, &infolist_relations);
        let find = find_viewed(user, &infolist_relations);
        Ok(Self {
            build: infolist,
            load_relations: quote!(#loads #find),
        })
    }
}

fn find_viewed(user: &syn::Path, entries: &[EntryRelation]) -> TokenStream {
    let aggregates: Vec<TokenStream> = entries
        .iter()
        .filter_map(|entry| {
            let span = entry.relation.span();
            let Aggregate { method, column, value } = Aggregate::of(entry.value.as_ref()?, span)?;
            let relation = &entry.relation;
            let name = relation_name(relation);
            let column = column.map(|RelatedColumn { model, column }| quote_spanned!(span=> , #model::#column));
            Some(quote_spanned!(span=>
                if infolist.shows_aggregate(ResourceModel::#relation, #value, section) {
                    match related.iter().find(|(relation, _)| *relation == #name) {
                        ::core::option::Option::Some((_, resource)) => {
                            if resource.authorization().can_view_any(user).await? {
                                builder = builder.#method(
                                    ::laravel::model::Relation::query(ResourceModel::#relation, |query| {
                                        resource
                                            .authorization()
                                            .scope(user, ::halogen::ModelQuery::new(query))
                                            .downcast()
                                    }) #column
                                );
                            } else {
                                is_loaded = false;
                            }
                        }
                        ::core::option::Option::None => builder = builder.#method(ResourceModel::#relation #column),
                    }
                }
            ))
        })
        .collect();
    let find = if aggregates.is_empty() {
        quote! {
            let _ = (infolist, section, related);
            find(user, key, scope).await
        }
    } else {
        quote! {
            let key = ::halogen::macro_support::parse_key::<RouteKey>(key)?;
            let (builder, _) = with_entry_aggregates(by_route_key(user, key, scope), infolist, section, user, related).await?;
            first(builder).await?.ok_or_else(|| ::laravel::abort(404))
        }
    };
    quote! {
        /// `builder`, with the aggregates that the infolist's entries show with a record, or with the lazy
        /// section whose key is `section`, over the related records that the resources in `related` let the
        /// user reach, and whether the user may view the records of each.
        async fn with_entry_aggregates<'u>(
            builder: ::laravel::db::Builder<ResourceModel>,
            infolist: ::core::option::Option<&::halogen::macro_support::InfolistSpec>,
            section: ::core::option::Option<&str>,
            user: ::core::option::Option<&'u #user>,
            related: &[(&str, &dyn ::halogen::Resource<#user>)],
        ) -> ::laravel::Result<(::laravel::db::Builder<ResourceModel>, bool)> {
            let _ = (infolist, section, user, related);
            #[allow(unused_mut)]
            let (mut builder, mut is_loaded) = (builder, true);
            if let ::core::option::Option::Some(infolist) = infolist {
                #(#aggregates)*
            }
            ::core::result::Result::Ok((builder, is_loaded))
        }

        /// The record that the View page shows, found as `find` finds it, with the aggregates of
        /// `with_entry_aggregates`.
        async fn find_viewed<'u>(
            user: ::core::option::Option<&'u #user>,
            key: &str,
            scope: Scope<'_>,
            infolist: ::core::option::Option<&::halogen::macro_support::InfolistSpec>,
            section: ::core::option::Option<&str>,
            related: &[(&str, &dyn ::halogen::Resource<#user>)],
        ) -> ::laravel::Result<ResourceModel> {
            #find
        }
    }
}
