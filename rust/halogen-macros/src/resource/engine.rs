use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{Ident, Path};

use super::Declaration;
use super::lifecycle::AfterSave;
use super::mode::Mode;
use super::projection::column_name;
use super::relations::relation_name;
use crate::args::{Args, GlobalColumn};
use crate::columns::{RelatedColumn, RelationColumn, RelationValue, Relationship};

/// A relation that the resource's table goes through, with its related model where the table searches
/// its records or a filter narrows them.
pub(super) struct NamedRelation<'a> {
    relation: &'a Ident,
    queried: Option<&'a Path>,
}

pub(super) fn named_relations<'a>(
    args: &'a Args,
    shown: &'a [RelationColumn],
    exported: &'a [RelationColumn],
    filters: &'a [Relationship],
    constrained: &'a [Ident],
) -> Vec<NamedRelation<'a>> {
    let shown = shown.iter().map(|column| {
        let queried = match &column.value {
            RelationValue::Column(RelatedColumn { model, .. }) => Some(model),
            _ => None,
        };
        (&column.relation, queried)
    });
    let exported = exported.iter().map(|column| (&column.relation, None));
    let filters = filters.iter().map(|Relationship { key, related }| (key, Some(related)));
    let constrained = constrained.iter().map(|relation| (relation, None));
    let global_columns = args.global_search.iter().flat_map(|global| &global.columns);
    let searched = global_columns.filter_map(|column| match column {
        GlobalColumn::Model(_) => None,
        GlobalColumn::Relation { relation, .. } => Some((relation, None)),
    });
    let mut named: Vec<NamedRelation> = Vec::new();
    for (relation, queried) in shown.chain(exported).chain(filters).chain(constrained).chain(searched) {
        match named.iter_mut().find(|named| named.relation == relation) {
            Some(known) => known.queried = known.queried.or(queried),
            None => named.push(NamedRelation { relation, queried }),
        }
    }
    named
}

/// What the engine reads of the model, through the types of the columns and the relations that the
/// declarations name, which only the host's crate knows.
pub(super) fn model_facts(
    args: &Args,
    columns: &[Ident],
    relations: &[NamedRelation],
    relation_columns: &[TokenStream],
) -> TokenStream {
    let deleted_at = args
        .soft_deletes
        .as_ref()
        .map(|column| quote_spanned!(column.span()=> .deleted_at(ResourceModel::#column)));
    let columns = columns
        .iter()
        .map(|column| column_fact(&quote!(ResourceModel), column, &column_name(column)));
    let global_columns = args.global_search.iter().flat_map(|global| &global.columns);
    let searched_related = global_columns.filter_map(|column| match column {
        GlobalColumn::Model(_) => None,
        GlobalColumn::Relation {
            relation,
            related: RelatedColumn { model, column },
        } => {
            let fact = column_fact(
                &quote!(#model),
                column,
                &quote_spanned!(column.span()=> ::laravel::model::Column::name(&#model::#column)),
            );
            let name = relation_name(relation);
            Some(quote!((#name, #fact)))
        }
    });
    let relations = relations.iter().map(|NamedRelation { relation, queried }| {
        let name = relation_name(relation);
        let queried = match queried {
            Some(related) => quote!(::core::option::Option::Some(#related::query)),
            None => quote!(::core::option::Option::None),
        };
        quote_spanned!(relation.span()=> RelationFact::new::<ResourceModel, _>(#name, ResourceModel::#relation, #queried))
    });
    quote! {
        fn model_facts() -> &'static ::halogen::macro_support::ModelFacts {
            #[allow(unused_imports)]
            use ::halogen::macro_support::{
                ColumnFact, ColumnType, NullableColumn as _, ReadsRelatedTitle as _, ReadsTitleAlone as _,
                RelatedTitle, RelationColumn, RelationFact, RequiredColumn as _, TextColumnType as _,
                TypedColumn as _, UnsearchedColumnType as _, UntypedColumn as _, ValueColumnType as _,
            };
            static FACTS: ::std::sync::LazyLock<::halogen::macro_support::ModelFacts> =
                ::std::sync::LazyLock::new(|| {
                    ::halogen::macro_support::ModelFacts::of(ResourceModel::query)
                        #deleted_at
                        .columns(::std::vec![#(#columns),*])
                        .relations(::std::vec![#(#relations),*])
                        .relation_columns(::std::vec![#(#relation_columns),*])
                        .searched_related(::std::vec![#(#searched_related),*])
                });
            &FACTS
        }
    }
}

pub(super) fn column_fact(model: &TokenStream, column: &Ident, name: &TokenStream) -> TokenStream {
    let column = quote_spanned!(column.span()=> #model::#column);
    quote!({
        let of = ColumnType::of(&#column);
        ColumnFact::new(#name, (&&&of).is_nullable(), (&&&of).literal(), (&&&of).search())
    })
}

pub(super) struct EngineParts<'a> {
    pub(super) mode: &'a Mode,
    pub(super) after_save: &'a AfterSave,
    pub(super) title_column: &'a TokenStream,
    pub(super) index_attributes: &'a TokenStream,
}

pub(super) fn engine(declaration: &Declaration, parts: EngineParts) -> TokenStream {
    let Declaration { resource, user, .. } = *declaration;
    let EngineParts {
        mode,
        after_save,
        title_column,
        index_attributes,
    } = parts;
    let Mode {
        authorize_view_any,
        authorize_create,
        row_states,
        engine_methods,
        ..
    } = mode;
    let AfterSave {
        create_page_redirect,
        edit_page_redirect,
        created_notification,
        saved_notification,
    } = after_save;
    let take_input = match &declaration.args.input {
        Some(input) => quote_spanned!(input.span()=> let input: #input = form.take_input()?;),
        None => quote! {
            let _ = form;
            let input = ();
        },
    };
    quote! {
        /// The resource as one request of `user`, or of a guest, reads it within `scope`.
        struct Engine<'e> {
            resource: &'e #resource,
            slug: &'e str,
            user: ::core::option::Option<&'e #user>,
            scope: Scope<'e>,
        }

        impl ::halogen::macro_support::ResourceEngine for Engine<'_> {
            fn slug(&self) -> &str {
                self.slug
            }

            fn table(&self) -> &::halogen::macro_support::TableSpec {
                &self.resource.table
            }

            fn model(&self) -> &'static ::halogen::macro_support::ModelFacts {
                model_facts()
            }

            fn index_attributes(&self) -> ::core::option::Option<&'static [&'static str]> {
                #index_attributes
            }

            fn title_attribute(&self) -> ::core::option::Option<&'static str> {
                #title_column
            }

            fn own_title(
                &self,
                record: &::halogen::ErasedRecord<'_>,
            ) -> ::laravel::Result<::core::option::Option<::std::string::String>> {
                ::core::result::Result::Ok(own_title(record.downcast_ref()?))
            }

            fn viewer(&self) -> &dyn ::halogen::macro_support::Viewer {
                &self.user
            }

            fn scoped(&self) -> ::halogen::ModelQuery {
                ::halogen::ModelQuery::new(scoped(self.user, self.scope))
            }

            fn versions(&self) -> ::halogen::macro_support::VersionedActions {
                ::halogen::macro_support::VersionedActions {
                    record_actions: self.resource.record_actions.requires_version(),
                    toolbar_actions: self.resource.toolbar_actions.requires_version(),
                }
            }

            fn authorize_view_any<'a>(
                &'a self,
                trace: ::halogen::macro_support::Trace<'a>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ()> {
                ::std::boxed::Box::pin(async move {
                    let (user, scope) = (self.user, self.scope);
                    let _ = scope;
                    #authorize_view_any
                    ::core::result::Result::Ok(())
                })
            }

            fn answers<'a>(
                &'a self,
                records: &'a ::halogen::macro_support::Records,
                shows_versions: bool,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::std::vec::Vec<::halogen::macro_support::RowAnswers>> {
                ::std::boxed::Box::pin(async move {
                    let (resource, user, scope) = (self.resource, self.user, self.scope);
                    let records = records.of::<ResourceModel>()?;
                    let mut answers = ::std::vec::Vec::with_capacity(records.len());
                    for model in records {
                        let version = if shows_versions {
                            current_version(resource, model)?
                        } else {
                            ::core::option::Option::None
                        };
                        let record = &::halogen::ErasedRecord::new(self.slug, model);
                        let row = ::halogen::macro_support::reading(user, model, async {
                            let mut row = ::halogen::macro_support::RowAnswers::default();
                            // A guest runs no action.
                            if let ::core::option::Option::Some(user) = user {
                                #row_states
                            }
                            row.can = abilities(user, model, scope).await?;
                            ::core::result::Result::<_, ::laravel::Error>::Ok(row)
                        })
                        .await?;
                        answers.push(::halogen::macro_support::RowAnswers { version, ..row });
                    }
                    ::core::result::Result::Ok(answers)
                })
            }

            fn edit_form(&self) -> ::halogen::macro_support::EditForm<'_> {
                edit_form(self.resource)
            }

            fn allows<'a>(
                &'a self,
                record: &'a ::halogen::ErasedRecord<'a>,
                ability: ::halogen::RecordAbility,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::laravel::auth::Access> {
                ::std::boxed::Box::pin(async move { allows(self.scope, self.user, record.downcast_ref()?, ability).await })
            }

            fn abilities<'a>(
                &'a self,
                record: &'a ::halogen::ErasedRecord<'a>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::macro_support::Abilities> {
                ::std::boxed::Box::pin(async move { abilities(self.user, record.downcast_ref()?, self.scope).await })
            }

            fn authorize_create<'a>(
                &'a self,
                trace: ::halogen::macro_support::Trace<'a>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ()> {
                ::std::boxed::Box::pin(async move {
                    let (resource, scope) = (self.resource, self.scope);
                    let user = self.user.ok_or_else(|| ::laravel::abort(403))?;
                    let _ = (resource, scope);
                    #authorize_create
                    ::core::result::Result::Ok(())
                })
            }

            fn form_locked<'a>(
                &'a self,
                record: &'a ::halogen::ErasedRecord<'a>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::core::option::Option<::std::string::String>> {
                ::std::boxed::Box::pin(async move {
                    let user = self.user.ok_or_else(|| ::laravel::abort(403))?;
                    ::core::result::Result::Ok(form_locked(record.downcast_ref()?, user).await)
                })
            }

            fn rules(
                &self,
                record: ::core::option::Option<&::halogen::ErasedRecord<'_>>,
            ) -> ::laravel::Result<::laravel::validation::Rules> {
                let user = self.user.ok_or_else(|| ::laravel::abort(403))?;
                let record = record.map(|record| record.downcast_ref::<ResourceModel>()).transpose()?;
                ::core::result::Result::Ok(rules(user, record))
            }

            fn unique_rule(&self, column: &str) -> ::core::option::Option<::laravel::validation::Unique> {
                unique_rule(column).map(tenant_unique)
            }

            fn decode(&self, form: &mut ::halogen::macro_support::FormInput) {
                decode(form);
            }

            fn save(
                &self,
                form: &mut ::halogen::macro_support::FormInput,
                replaceable: bool,
            ) -> ::laravel::Result<::std::boxed::Box<dyn ::halogen::macro_support::RecordSave + '_>> {
                let user = self.user.ok_or_else(|| ::laravel::abort(403))?;
                #take_input
                ::core::result::Result::Ok(::std::boxed::Box::new(Save {
                    resource: self.resource,
                    slug: self.slug,
                    user,
                    scope: self.scope,
                    replaceable,
                    input,
                }))
            }

            fn delete<'a>(
                &'a self,
                record: ::halogen::ErasedRecord<'static>,
                write: ::core::option::Option<::halogen::macro_support::DeleteWrite<'a>>,
            ) -> ::laravel::Result<::std::boxed::Box<dyn ::halogen::macro_support::RecordDelete + 'a>> {
                ::core::result::Result::Ok(::std::boxed::Box::new(Delete {
                    slug: self.slug,
                    user: self.user.ok_or_else(|| ::laravel::abort(403))?,
                    write,
                    record: ::core::option::Option::Some(record.downcast::<ResourceModel>()?),
                    deleted: ::core::option::Option::None,
                }))
            }

            #engine_methods

            fn saved_page(
                &self,
                record: &::halogen::ErasedRecord<'_>,
                created: bool,
            ) -> ::laravel::Result<::halogen::macro_support::SavedPage> {
                let (record, scope) = (record.downcast_ref::<ResourceModel>()?, self.scope);
                let _ = (record, scope);
                let (redirect, notification) = if created {
                    (#create_page_redirect, #created_notification)
                } else {
                    (#edit_page_redirect, #saved_notification)
                };
                ::core::result::Result::Ok(::halogen::macro_support::SavedPage { redirect, notification })
            }
        }
    }
}

/// The method of `target`, a resource or one bound to a record, that gives its engine.
pub(super) fn engine_of(target: &TokenStream, user: &Path) -> TokenStream {
    quote! {
        impl #target {
            fn engine<'e>(
                &'e self,
                user: ::core::option::Option<&'e #user>,
            ) -> ::std::boxed::Box<dyn ::halogen::macro_support::ResourceEngine + 'e> {
                ::std::boxed::Box::new(Engine {
                    resource: self,
                    slug: ::halogen::ResourceIdentity::<#user>::slug(self),
                    user,
                    scope: self.current_scope(),
                })
            }
        }
    }
}
