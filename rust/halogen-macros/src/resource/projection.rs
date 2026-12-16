use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::ext::IdentExt;
use syn::{Ident, LitStr};

use crate::args::Args;
use crate::columns::RelationColumn;

pub(super) struct Projection {
    pub(super) keys: TokenStream,
    pub(super) attributes_fields: TokenStream,
    pub(super) construct: TokenStream,
    /// The names of the attributes that the list's rows carry, for `index_row_of`.
    pub(super) index_names: TokenStream,
    /// The row of the record `model`, with the values of its relation columns in `shown`.
    pub(super) index_row_of: TokenStream,
    /// The record `model` of the edit and View pages.
    pub(super) edit_record_of: TokenStream,
}

impl Projection {
    pub(super) fn whole(fields: &TokenStream) -> Self {
        Self {
            keys: TokenStream::new(),
            attributes_fields: TokenStream::new(),
            construct: quote!(Self {
                form,
                table,
                labels,
                #fields
            }),
            index_names: TokenStream::new(),
            index_row_of: quote!({
                let mut record = to_json(model)?;
                if let Value::Object(attributes) = &mut record {
                    attributes.extend(relation_values(model, &shown)?);
                    attributes.extend(record_states(
                        table,
                        &resource.labels.slug,
                        model,
                        narrowing.lazy_states(),
                    ));
                }
                record
            }),
            edit_record_of: quote!(to_json(model)?),
        }
    }

    // D11: only declared attributes reach a page, with the values of the model's own serializer, so its
    // `#[serde(skip)]` fields stay out.
    pub(super) fn rows(
        args: &Args,
        resource: &Ident,
        shown_columns: &[Ident],
        relation_columns: &[RelationColumn],
        form_columns: &[Ident],
        edit_relations: &[&Ident],
        fields: &TokenStream,
    ) -> syn::Result<Self> {
        let model = &args.model.segments.last().expect("a path has a segment").ident;
        let mut index = Vec::new();
        let mut edit = Vec::new();
        let title = args.record_title_attribute.as_ref().map(column_name);
        if let (Some(title), Some(name)) = (&args.record_title_attribute, &title) {
            Key::push(&mut index, title.clone(), name.clone());
            Key::push(&mut edit, title.clone(), name.clone());
        }
        for column in shown_columns {
            Key::push(&mut index, column.clone(), column_name(column));
        }
        for column in relation_columns {
            let key = LitStr::new(&column.key(), column.span());
            Key::push(&mut index, column.ident(), quote!(#key));
        }
        for column in form_columns {
            Key::push(&mut edit, column.clone(), column_name(column));
        }
        // `form_record` adds the keys that a `#[belongs_to_many]` field's relation links, and a
        // has-many repeater's related records.
        for &relation in edit_relations {
            let name = LitStr::new(&relation.unraw().to_string(), relation.span());
            Key::push(&mut edit, relation.clone(), quote!(#name));
        }
        let is_title = title.map(|title| quote!(|| key == #title));
        let index_keys = index.iter().map(|key| &key.name);
        let edit_keys = edit.iter().map(|key| &key.name);
        Ok(Self {
            keys: quote! {
                impl #resource {
                    /// The attributes that the list page may receive of a record: its route key, its
                    /// title and the table's columns.
                    const INDEX_KEYS: &'static [&'static str] =
                        &[<ResourceModel as ::laravel::model::Model>::META.route_key, #(#index_keys),*];

                    /// The attributes that the edit and View pages may receive of a record: its route
                    /// key, its title, and the form's fields.
                    const EDIT_KEYS: &'static [&'static str] =
                        &[<ResourceModel as ::laravel::model::Model>::META.route_key, #(#edit_keys),*];

                    /// The attributes that the list page receives of a record when it shows `table`: its
                    /// route key, its title, and the table's columns with the columns of their
                    /// descriptions.
                    fn index_names(table: &::halogen::macro_support::TableSpec) -> ::std::vec::Vec<&'static str> {
                        let is_shown = |key: &str| {
                            key == <ResourceModel as ::laravel::model::Model>::META.route_key
                                #is_title
                                || table.iter_columns().any(|column| {
                                    column.name() == key || column.description().is_some_and(|name| name == key)
                                })
                        };
                        Self::INDEX_KEYS.iter().copied().filter(|key| is_shown(key)).collect()
                    }
                }
            },
            attributes_fields: quote! {
                edit_attributes: ::std::vec::Vec<&'static str>,
            },
            construct: quote! {
                let mut resource = Self {
                    form,
                    table,
                    labels,
                    #fields
                    edit_attributes: ::std::vec::Vec::new(),
                };
                let schema = resource_schema(&resource);
                for name in &::halogen::macro_support::index_attributes(&schema) {
                    // A computed column's value, and a relation manager's join row's, isn't an attribute.
                    let is_attribute = !resource
                        .table
                        .iter_columns()
                        .any(|column| (column.is_computed() || column.join_row_type().is_some()) && column.name() == name);
                    if !Self::INDEX_KEYS.contains(&name.as_str()) && is_attribute {
                        resource.problems.push(::std::format!(
                            "{} can't show `{name}` on the list page: write its column as `{}::{name}` in `table()`",
                            ::core::stringify!(#resource),
                            ::core::stringify!(#model),
                        ));
                    }
                }
                let mut edit_attributes = ::halogen::macro_support::edit_attributes(&schema);
                // No column holds an extra input, so the record has none to show.
                let form = &resource.form;
                edit_attributes
                    .retain(|name| !form.fields().any(|field| field.name() == name && field.is_extra_input()));
                for name in &edit_attributes {
                    if !Self::EDIT_KEYS.contains(&name.as_str()) {
                        resource.problems.push(::std::format!(
                            "{} can't show `{name}` on the edit page: write its column as `{}::{name}` in `form()`",
                            ::core::stringify!(#resource),
                            ::core::stringify!(#model),
                        ));
                    }
                }
                resource.edit_attributes = Self::EDIT_KEYS
                    .iter()
                    .copied()
                    .filter(|key| edit_attributes.iter().any(|name| name == key))
                    .collect();
                resource
            },
            index_names: quote!(let names = #resource::index_names(table);),
            index_row_of: quote!({
                let relations = relation_values(model, &shown)?;
                let mut row = ::halogen::macro_support::attributes_of(model, &names, relations)?;
                row.extend(record_states(
                    table,
                    &resource.labels.slug,
                    model,
                    narrowing.lazy_states(),
                ));
                Value::Object(row)
            }),
            edit_record_of: quote!(Value::Object(::halogen::macro_support::attributes_of(
                model,
                &resource.edit_attributes,
                Map::new(),
            )?)),
        })
    }
}

struct Key {
    ident: Ident,
    name: TokenStream,
}

impl Key {
    fn push(keys: &mut Vec<Self>, ident: Ident, name: TokenStream) {
        if !keys.iter().any(|key| key.ident.unraw() == ident.unraw()) {
            keys.push(Self { ident, name });
        }
    }
}

pub(super) fn column_name(column: &Ident) -> TokenStream {
    quote_spanned!(column.span()=> ::laravel::model::Column::name(&ResourceModel::#column))
}
