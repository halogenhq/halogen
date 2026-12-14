//! What a resource's pages receive of a record: the attributes that it declares, by key.

use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::ext::IdentExt;
use syn::{Ident, LitStr};

use crate::args::Args;
use crate::columns::RelationColumn;

/// What a resource's pages receive of a record, in the parts that the expansion places.
pub(super) struct Projection {
    /// The resource's `INDEX_KEYS` and `EDIT_KEYS`, the attributes that the list and edit pages may
    /// receive.
    pub(super) keys: TokenStream,
    /// The resource's fields of the attributes that the list and edit pages show.
    pub(super) attributes_fields: TokenStream,
    /// The end of `new`, which builds the resource from `form`, `table` and `labels`.
    pub(super) construct: TokenStream,
    /// The statement that names, as `names`, the attributes of the list rows that the user's table
    /// shows, in `paginate`.
    pub(super) index_names: TokenStream,
    /// The list row of `model`, given `record`, the record as its model serializes it with the
    /// values of its relation columns, in `paginate`.
    pub(super) index_row_of: TokenStream,
    /// The edit and View pages' record of `record`, as a `Value`, in `form_record`.
    pub(super) edit_record_of: TokenStream,
}

impl Projection {
    /// `without_projection`: the pages receive whole records, as the model serializes them. The
    /// resource is built from `form`, `table`, `labels` and `fields`, its action lists.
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

    /// D11: each page receives the attributes that the resource declares for it, by key, so that a
    /// column the resource doesn't declare can't reach it. The values are the record's as its model
    /// serializes it, so the model's `#[serde(skip)]` and custom serializers still keep secrets out.
    /// Each page also leaves out, at run time, the attributes that the built table or form shows no
    /// value of: a column that `table()` adds in a branch that didn't run, and passwords, whose
    /// inputs start blank. The list row also holds the values of the table's relation columns, and
    /// of its computed columns. The form's entries add their values to the edit page's record after
    /// it.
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

/// An attribute that a page may receive, by the ident of its column or relation, which keeps one
/// of each.
struct Key {
    ident: Ident,
    /// The attribute's name: a column's `Column::name`, or a string literal.
    name: TokenStream,
}

impl Key {
    /// Adds the attribute, unless the list has one of its ident already.
    fn push(keys: &mut Vec<Self>, ident: Ident, name: TokenStream) {
        if !keys.iter().any(|key| key.ident.unraw() == ident.unraw()) {
            keys.push(Self { ident, name });
        }
    }
}

pub(super) fn column_name(column: &Ident) -> TokenStream {
    quote_spanned!(column.span()=> ::laravel::model::Column::name(&ResourceModel::#column))
}
