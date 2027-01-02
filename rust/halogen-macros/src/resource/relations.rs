use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::{Ident, LitStr};

use super::engine::{column_fact, described_column};
use crate::columns::{EntryRelation, RelatedColumn, RelationColumn, RelationValue};

pub(super) fn entry_relation(entry: &EntryRelation) -> TokenStream {
    let span = entry.relation.span();
    let relation = &entry.relation;
    let key = LitStr::new(&entry.key(), span);
    if let Some(Aggregate { value, .. }) = entry.value.as_ref().and_then(|value| Aggregate::of(value, span)) {
        return quote_spanned!(span=>
            ::halogen::entries::EntryRelation::aggregate(ResourceModel::#relation, #value, #key)
        );
    }
    match &entry.value {
        Some(RelationValue::Trend(RelatedColumn { model, column })) => quote_spanned!(span=>
            ::halogen::entries::EntryRelation::aggregate(
                ResourceModel::#relation,
                ::halogen::table::RelationValue::Trend(::laravel::model::Column::name(&#model::#column)),
                #key,
            )
        ),
        Some(RelationValue::Column(RelatedColumn { model, column })) => quote_spanned!(span=>
            ::halogen::entries::EntryRelation::column(
                ResourceModel::#relation,
                #model::#column,
                #key,
                |model: &ResourceModel| {
                    ::halogen::json::to_value(model.#relation.try_loaded()).map_or(Value::Null, ::halogen::macro_support::to_wire)
                },
            )
            .relates_one({
                #[allow(unused_imports)]
                use ::halogen::macro_support::{RelatedTitle, RelatesOne as _, RelatesSeveral as _};
                (&&RelatedTitle::new(
                    ResourceModel::#relation,
                    |record: &ResourceModel| &record.#relation,
                    #model::#column,
                ))
                    .relates_one()
            })
        ),
        _ => quote_spanned!(span=>
            ::halogen::entries::EntryRelation::records(
                ResourceModel::#relation,
                #key,
                |model: &ResourceModel| model.#relation.try_loaded().unwrap_or_default(),
            )
        ),
    }
}

pub(super) struct Aggregate<'a> {
    pub(super) method: TokenStream,
    pub(super) column: Option<&'a RelatedColumn>,
    pub(super) value: TokenStream,
}

impl<'a> Aggregate<'a> {
    pub(super) fn of(value: &'a RelationValue, span: Span) -> Option<Self> {
        let name = |RelatedColumn { model, column }: &RelatedColumn| quote_spanned!(span=> ::laravel::model::Column::name(&#model::#column));
        let (method, column, value) = match value {
            RelationValue::Column(_) | RelationValue::Trend(_) => return None,
            RelationValue::Count => (quote!(with_count), None, quote!(Count)),
            RelationValue::Exists => (quote!(with_exists), None, quote!(Exists)),
            RelationValue::Sum(related) => {
                let name = name(related);
                (quote!(with_sum), Some(related), quote!(Sum(#name)))
            }
            RelationValue::Avg(related) => {
                let name = name(related);
                (quote!(with_avg), Some(related), quote!(Avg(#name)))
            }
            RelationValue::Max(related) => {
                let name = name(related);
                (quote!(with_max), Some(related), quote!(Max(#name)))
            }
            RelationValue::Min(related) => {
                let name = name(related);
                (quote!(with_min), Some(related), quote!(Min(#name)))
            }
        };
        Some(Self {
            method,
            column,
            value: quote_spanned!(span=> ::halogen::table::RelationValue::#value),
        })
    }
}

pub(super) fn load_entry_relations(user: &syn::Path, entries: &[EntryRelation]) -> TokenStream {
    fn distinct<'a>(entries: impl Iterator<Item = &'a EntryRelation>) -> Vec<&'a Ident> {
        let mut relations: Vec<&Ident> = Vec::new();
        for entry in entries {
            if !relations.contains(&&entry.relation) {
                relations.push(&entry.relation);
            }
        }
        relations
    }
    let relations = distinct(entries.iter().filter(|entry| !entry.is_aggregate()));
    let named = distinct(entries.iter());
    let loads = relations.iter().map(|relation| {
        let name = relation_name(relation);
        quote_spanned!(relation.span()=>
            if infolist.shows_relation(ResourceModel::#relation, section) {
                match related.iter().find(|(relation, _)| *relation == #name) {
                    ::core::option::Option::Some((_, resource)) => {
                        if resource.authorization().can_view_any(user).await? {
                            let visible = || ::laravel::model::Relation::query(ResourceModel::#relation, |query| {
                                resource.authorization().scope(user, ::halogen::ModelQuery::new(query)).downcast()
                            });
                            #[allow(unused_imports)]
                            use ::halogen::macro_support::{RequiresNoRecord as _, RequiresRecord as _};
                            let finds = (&&::halogen::macro_support::RelationField(
                                |record: &ResourceModel| &record.#relation,
                            ))
                                .finds();
                            let forget = |model: &mut ResourceModel| {
                                if model.#relation.try_loaded().is_some() {
                                    model.#relation = ::core::default::Default::default();
                                }
                            };
                            ::halogen::macro_support::load_related(&mut *models, finds, forget, visible).await?;
                        } else {
                            is_loaded = false;
                            // The resource's own query may have loaded the relation already.
                            for model in models.iter_mut() {
                                model.#relation = ::core::default::Default::default();
                            }
                        }
                    }
                    ::core::option::Option::None => {
                        ::laravel::model::ModelList::load(&mut *models, ResourceModel::#relation).await?;
                    }
                }
            }
        )
    });
    let types = named.iter().map(|relation| {
        let name = relation_name(relation);
        quote_spanned!(relation.span()=> (#name, related_model(ResourceModel::#relation)))
    });
    let related_model = (!named.is_empty()).then(|| {
        quote! {
            fn related_model<R: ::laravel::model::Relation<ResourceModel>>(_: R) -> ::halogen::macro_support::ModelType {
                ::halogen::macro_support::ModelType::of::<R::Related>()
            }
        }
    });
    quote! {
        /// Loads into the records the relations that the infolist's relationship entries show with a
        /// record, or with the lazy section whose key is `section`, through their related models'
        /// resources in `related`, and answers whether the user may view the records of each.
        async fn load_entry_relations(
            models: &mut [ResourceModel],
            infolist: &::halogen::macro_support::InfolistSpec,
            section: ::core::option::Option<&str>,
            user: ::core::option::Option<&#user>,
            related: &[(&str, &dyn ::halogen::Resource<#user>)],
        ) -> ::laravel::Result<bool> {
            let _ = (&models, infolist, section, user, related);
            #[allow(unused_mut)]
            let mut is_loaded = true;
            #(#loads)*
            ::core::result::Result::Ok(is_loaded)
        }

        /// The relations of the infolist's relationship and aggregate entries, with their related
        /// models.
        fn entry_relations() -> ::std::vec::Vec<(&'static str, ::halogen::macro_support::ModelType)> {
            #related_model
            ::std::vec![#(#types),*]
        }
    }
}

pub(super) fn relation_name(relation: &Ident) -> LitStr {
    LitStr::new(&relation.unraw().to_string(), relation.span())
}

pub(super) struct Relations {
    pub(super) keys: Vec<TokenStream>,
    pub(super) columns: Vec<TokenStream>,
}

// A trend has a key alone, since the list reads it apart from the rows' query.
// The value comes from the relation field, so a model's `serde(rename_all)` doesn't change its key.
pub(super) fn relations(shown: &[RelationColumn], exported: &[RelationColumn]) -> Relations {
    let exported = exported
        .iter()
        .filter(|column| shown.iter().all(|shown| shown.key() != column.key()));
    let (keys, columns): (_, Vec<_>) = shown
        .iter()
        .map(|column| relation_column(column, &TokenStream::new()))
        .chain(exported.map(|column| relation_column(column, &quote!(.only_exported()))))
        .unzip();
    Relations {
        keys,
        columns: columns.into_iter().flatten().collect(),
    }
}

fn relation_column(column: &RelationColumn, place: &TokenStream) -> (TokenStream, Option<TokenStream>) {
    let span = column.span();
    let relation = &column.relation;
    let name = relation_name(relation);
    let key = LitStr::new(&column.key(), span);
    let title = |RelatedColumn { model, column }: &RelatedColumn| quote_spanned!(span=> ::laravel::model::Column::name(&#model::#column));
    let (value, column) = match &column.value {
        RelationValue::Trend(related) => {
            let date = title(related);
            (quote!(Trend(#date)), None)
        }
        RelationValue::Column(related @ RelatedColumn { model, column }) => {
            let title = title(related);
            let fact = column_fact(&quote!(#model), column, &title);
            let related = quote_spanned!(span=> (&&RelatedTitle::new(
                ResourceModel::#relation,
                |record: &ResourceModel| &record.#relation,
                #model::#column,
            )));
            (
                quote!(Column(#title)),
                Some(quote_spanned!(span=> column(
                    #key,
                    #name,
                    ResourceModel::#relation,
                    #fact,
                    #related.alone(),
                    #related.relates_one(),
                    (&&RelationField(|record: &ResourceModel| &record.#relation)).finds(),
                    |record: &ResourceModel| ::halogen::json::to_value(record.#relation.try_loaded()),
                )
                .shown_if(|record: &ResourceModel| record.#relation.exists()))),
            )
        }
        RelationValue::Count => (
            quote!(Count),
            Some(
                quote_spanned!(span=> count(#key, #name, ResourceModel::#relation, |record: &ResourceModel| {
                    ::core::result::Result::Ok(Value::from(record.#relation.count()))
                })),
            ),
        ),
        RelationValue::Exists => (
            quote!(Exists),
            Some(
                quote_spanned!(span=> exists(#key, #name, ResourceModel::#relation, |record: &ResourceModel| {
                    ::core::result::Result::Ok(Value::from(record.#relation.exists()))
                })),
            ),
        ),
        RelationValue::Sum(related @ RelatedColumn { model, column }) => {
            let title = title(related);
            (
                quote!(Sum(#title)),
                Some(quote_spanned!(span=>
                    sum(#key, #name, ResourceModel::#relation, #model::#column, |record: &ResourceModel| {
                        ::halogen::json::to_value(record.#relation.sum(#model::#column))
                    })
                )),
            )
        }
        RelationValue::Avg(related @ RelatedColumn { model, column }) => {
            let title = title(related);
            (
                quote!(Avg(#title)),
                Some(quote_spanned!(span=>
                    avg(#key, #name, ResourceModel::#relation, #model::#column, |record: &ResourceModel| {
                        ::halogen::json::to_value(record.#relation.avg(#model::#column))
                    })
                )),
            )
        }
        RelationValue::Max(related @ RelatedColumn { model, column }) => {
            let title = title(related);
            let described = described_column(&quote_spanned!(column.span()=> #model::#column));
            (
                quote!(Max(#title)),
                Some(quote_spanned!(span=>
                    max(#key, #name, ResourceModel::#relation, #model::#column, #described, |record: &ResourceModel| {
                        ::halogen::json::to_value(record.#relation.max(#model::#column))
                    })
                )),
            )
        }
        RelationValue::Min(related @ RelatedColumn { model, column }) => {
            let title = title(related);
            let described = described_column(&quote_spanned!(column.span()=> #model::#column));
            (
                quote!(Min(#title)),
                Some(quote_spanned!(span=>
                    min(#key, #name, ResourceModel::#relation, #model::#column, #described, |record: &ResourceModel| {
                        ::halogen::json::to_value(record.#relation.min(#model::#column))
                    })
                )),
            )
        }
    };
    (
        quote_spanned!(span=>
            ::halogen::table::RelationKey::new(ResourceModel::#relation, ::halogen::table::RelationValue::#value, #key)
        ),
        column.map(|column| quote_spanned!(span=> RelationColumn::#column #place)),
    )
}
