//! The resource's infolist, which its View page shows in place of the read-only form, and the
//! relations that its entries load.

use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};

use super::Declaration;
use super::relations::{Aggregate, entry_relation, load_entry_relations, relation_name};
use crate::columns::{EntryRelation, RelatedColumn, entry_relations};

/// The infolist's code.
pub(super) struct Infolist {
    /// The infolist that the constructor builds, or `None`.
    pub(super) build: TokenStream,
    /// `load_entry_relations`, which loads the relations of its entries, and `find_viewed`, which
    /// finds the record with the aggregates that its entries show.
    pub(super) load_relations: TokenStream,
}

impl Infolist {
    pub(super) fn of(declaration: &Declaration) -> syn::Result<Self> {
        let Declaration {
            model,
            model_name,
            user,
            manager,
            ..
        } = *declaration;
        let function = |name: &str| declaration.function(name);
        // Without an infolist, the View page shows the form read-only.
        let mut infolist_relations = Vec::new();
        let infolist = match function("infolist") {
            Some(infolist) if manager.is_some() => {
                return Err(syn::Error::new_spanned(
                    &infolist.sig.ident,
                    "a relation manager shows its records in its table and modals, so it has no infolist: declare \
                     `infolist` in the related model's resource",
                ));
            }
            Some(infolist) if infolist.sig.asyncness.is_some() => {
                return Err(syn::Error::new_spanned(
                    infolist.sig.asyncness,
                    format!(
                        "`infolist` lays out the entries rather than reading them, so it isn't `async`: \
                         `fn infolist(infolist: Infolist<{model_name}>) -> Infolist<{model_name}>`"
                    ),
                ));
            }
            Some(infolist) => {
                let name = &infolist.sig.ident;
                infolist_relations = entry_relations(model, infolist);
                let relations = infolist_relations.iter().map(entry_relation);
                quote!(::core::option::Option::Some(Self::#name(
                    ::halogen::entries::Infolist::with_relations([#(#relations),*])
                )))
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

/// `find_viewed`, which finds the record that the View page shows as `find` does, with the
/// aggregates that the infolist's entries show with the record, or with the lazy section whose key is
/// `section`, computed by the same query. A relation whose related model has a resource in the panel,
/// in `related`, aggregates the records of that resource's `query` scope, outside its trash, as its
/// relationship entries load them, and none for a user whom its policy doesn't allow to `view_any`,
/// whose entry shows no value. Any other aggregates every related record.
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
                                            .scope(user, ::halogen::relation_manager::ModelQuery::new(query))
                                            .downcast()
                                    }) #column
                                );
                            }
                        }
                        ::core::option::Option::None => builder = builder.#method(ResourceModel::#relation #column),
                    }
                }
            ))
        })
        .collect();
    let body = match aggregates.is_empty() {
        true => quote! {
            let _ = (infolist, section, related);
            find(user, key, scope).await
        },
        false => quote! {
            let key = ::halogen::macro_support::parse_key::<RouteKey>(key)?;
            let mut builder = by_route_key(user, key, scope);
            if let ::core::option::Option::Some(infolist) = infolist {
                #(#aggregates)*
            }
            first(builder).await?.ok_or_else(|| ::laravel::abort(404))
        },
    };
    quote! {
        /// The record that the View page shows, found as `find` finds it, with the aggregates that the
        /// infolist's entries show with the record, or with the lazy section whose key is `section`,
        /// over the related records that the resources in `related` let the user reach.
        async fn find_viewed<'u>(
            user: ::core::option::Option<&'u #user>,
            key: &str,
            scope: Scope<'_>,
            infolist: ::core::option::Option<&::halogen::entries::Infolist<ResourceModel>>,
            section: ::core::option::Option<&str>,
            related: &[(&str, &dyn ::halogen::Resource<#user>)],
        ) -> ::laravel::Result<ResourceModel> {
            #body
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resource::declared;

    #[test]
    fn the_view_page_shows_the_infolist_with_the_relations_of_its_entries() {
        let infolist = quote!(
            impl PostResource {
                fn infolist(infolist: Infolist<Post>) -> Infolist<Post> {
                    infolist
                }
            }
        );
        declared(quote!(model = Post, policy = PostPolicy), infolist, |declaration| {
            let infolist = Infolist::of(declaration).unwrap();
            assert!(
                infolist
                    .build
                    .to_string()
                    .contains("Self :: infolist (:: halogen :: entries :: Infolist :: with_relations ([]))")
            );
        });
        declared(
            quote!(model = Post, policy = PostPolicy),
            quote!(impl PostResource {}),
            |declaration| {
                let infolist = Infolist::of(declaration).unwrap();
                assert_eq!(infolist.build.to_string(), ":: core :: option :: Option :: None");
            },
        );
    }

    #[test]
    fn the_view_pages_query_computes_an_aggregate_entrys_value_with_the_record() {
        let infolist = quote!(
            impl VenueResource {
                fn infolist(infolist: Infolist<Venue>) -> Infolist<Venue> {
                    infolist.components((
                        TextEntry::count(Venue::meetups).label("Meetups held"),
                        TextEntry::sum(Venue::meetups, Meetup::price),
                    ))
                }
            }
        );
        declared(quote!(model = Venue, policy = VenuePolicy), infolist, |declaration| {
            let infolist = Infolist::of(declaration).unwrap();
            let build = infolist.build.to_string();
            assert!(
                build.contains(
                    "EntryRelation :: aggregate (ResourceModel :: meetups , :: halogen :: table :: RelationValue :: \
                     Count , \"meetups_count\")"
                ),
                "{build}"
            );
            assert!(build.contains("\"meetups_sum_price\""), "{build}");
            let fns = infolist.load_relations.to_string();
            assert!(fns.contains("builder . with_count (ResourceModel :: meetups)"), "{fns}");
            assert!(
                fns.contains("builder . with_sum (ResourceModel :: meetups , Meetup :: price)"),
                "{fns}"
            );
            assert!(
                fns.contains("infolist . shows_aggregate (ResourceModel :: meetups"),
                "{fns}"
            );
            // The related resource's scope and policy bound what it counts.
            assert!(
                fns.contains("resource . authorization () . can_view_any (user)"),
                "{fns}"
            );
            assert!(
                fns.contains(". scope (user , :: halogen :: relation_manager :: ModelQuery :: new (query))"),
                "{fns}"
            );
            assert!(
                fns.contains("(\"meetups\" , related_model (ResourceModel :: meetups))"),
                "{fns}"
            );
            // An aggregate loads none of the related records.
            assert!(!fns.contains("ModelList :: load"), "{fns}");
        });
    }

    #[test]
    fn an_infolist_lays_out_its_entries_rather_than_reading_them() {
        let infolist = quote!(
            impl PostResource {
                async fn infolist(infolist: Infolist<Post>) -> Infolist<Post> {
                    infolist
                }
            }
        );
        declared(quote!(model = Post, policy = PostPolicy), infolist, |declaration| {
            let error = Infolist::of(declaration).err().unwrap().to_string();
            assert!(
                error.starts_with("`infolist` lays out the entries rather than reading them"),
                "{error}"
            );
        });
    }
}
