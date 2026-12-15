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
    pub(super) index_names: TokenStream,
    pub(super) index_row_of: TokenStream,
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
                let mut record = record;
                if let Value::Object(attributes) = &mut record {
                    attributes.extend(record_states(table, model, narrowing.lazy_states()));
                }
                record
            }),
            edit_record_of: quote!(record),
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
        if let Some(title) = &args.record_title_attribute {
            Key::push(&mut index, title.clone(), column_name(title));
            Key::push(&mut edit, title.clone(), column_name(title));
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
                }
            },
            attributes_fields: quote! {
                index_attributes: ::std::vec::Vec<::std::string::String>,
                edit_attributes: ::std::vec::Vec<::std::string::String>,
            },
            construct: quote! {
                let mut resource = Self {
                    form,
                    table,
                    labels,
                    #fields
                    index_attributes: ::std::vec::Vec::new(),
                    edit_attributes: ::std::vec::Vec::new(),
                };
                let schema = resource_schema(&resource);
                resource.index_attributes = ::halogen::macro_support::index_attributes(&schema);
                for name in &resource.index_attributes {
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
                resource.edit_attributes = ::halogen::macro_support::edit_attributes(&schema);
                // No column holds an extra input, so the record has none to show.
                let form = &resource.form;
                resource
                    .edit_attributes
                    .retain(|name| !form.fields().any(|field| field.name() == name && field.is_extra_input()));
                for name in &resource.edit_attributes {
                    if !Self::EDIT_KEYS.contains(&name.as_str()) {
                        resource.problems.push(::std::format!(
                            "{} can't show `{name}` on the edit page: write its column as `{}::{name}` in `form()`",
                            ::core::stringify!(#resource),
                            ::core::stringify!(#model),
                        ));
                    }
                }
                resource
            },
            index_names: quote! {
                let names: ::std::vec::Vec<::std::string::String> = resource
                    .index_attributes
                    .iter()
                    .cloned()
                    .chain(shown.iter().map(|name| ::std::string::String::from(*name)))
                    .chain(
                        table
                            .iter_columns()
                            .filter_map(::halogen::table::Column::description)
                            .map(::std::string::String::from),
                    )
                    .collect();
            },
            index_row_of: quote!({
                let mut row = ::halogen::macro_support::project(record, #resource::INDEX_KEYS.iter().copied(), &names);
                row.extend(record_states(table, model, narrowing.lazy_states()));
                Value::Object(row)
            }),
            edit_record_of: quote!(Value::Object(::halogen::macro_support::project(
                record,
                #resource::EDIT_KEYS.iter().copied(),
                &resource.edit_attributes,
            ))),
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
