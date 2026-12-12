//! What a resource's pages receive of a record, and the row structs that carry it.

use proc_macro2::TokenStream;
use quote::{format_ident, quote, quote_spanned};
use syn::ext::IdentExt;
use syn::{Ident, LitStr};

use crate::args::Args;
use crate::columns::RelationColumn;

/// What a resource's pages receive of a record, in the parts that the expansion places.
pub(super) struct Projection {
    /// The row structs, beside the resource.
    pub(super) rows: TokenStream,
    /// Their constructors and `Serialize` impls, which name the model as `ResourceModel`.
    pub(super) row_impls: TokenStream,
    /// The resource's fields of the attributes that the list and edit pages show.
    pub(super) attributes_fields: TokenStream,
    /// The end of `new`, which builds the resource from `form`, `table` and `labels`.
    pub(super) construct: TokenStream,
    /// The type of a list row.
    pub(super) index_row: TokenStream,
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
            rows: TokenStream::new(),
            row_impls: TokenStream::new(),
            attributes_fields: TokenStream::new(),
            construct: quote!(Self {
                form,
                table,
                labels,
                #fields
            }),
            index_row: quote!(Value),
            index_names: TokenStream::new(),
            index_row_of: quote!({
                let mut record = record;
                if let Value::Object(attributes) = &mut record {
                    attributes.extend(table.computed_states(model, narrowing.lazy_states()));
                }
                record
            }),
            edit_record_of: quote!(record),
        }
    }

    /// D11: each page receives a struct of the attributes it shows, so that a column the resource
    /// doesn't declare can't reach it, because the struct has no field for it. The values are the
    /// record's as its model serializes it, so the model's `#[serde(skip)]` and custom serializers
    /// still keep secrets out. Each struct also leaves out, at run time, the fields that the built
    /// table or form shows no value of: a column that `table()` adds in a branch that didn't run, and
    /// passwords, whose inputs start blank. The list row also holds the values of the table's
    /// relation columns, and of its computed columns. The form's entries add their values to the
    /// edit page's record after it.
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
            RowField::push(&mut index, title.clone(), column_name(title));
            RowField::push(&mut edit, title.clone(), column_name(title));
        }
        for column in shown_columns {
            RowField::push(&mut index, column.clone(), column_name(column));
        }
        for column in relation_columns {
            let key = LitStr::new(&column.key(), column.span());
            RowField::push(&mut index, column.ident(), quote!(#key));
        }
        for column in form_columns {
            RowField::push(&mut edit, column.clone(), column_name(column));
        }
        // `form_record` adds the keys that a `#[belongs_to_many]` field's relation links, and a
        // has-many repeater's related records.
        for &relation in edit_relations {
            let name = LitStr::new(&relation.unraw().to_string(), relation.span());
            RowField::push(&mut edit, relation.clone(), quote!(#name));
        }

        let base = resource.to_string();
        let base = ["RelationManager", "Resource"]
            .into_iter()
            .find_map(|suffix| base.strip_suffix(suffix).filter(|base| !base.is_empty()))
            .unwrap_or(&base);
        let index_row = format_ident!("{base}IndexRow", span = resource.span());
        let edit_record = format_ident!("{base}EditRecord", span = resource.span());
        let (index_struct, index_impl, states) = row(
            &index_row,
            &format!("A row of `{resource}`'s list page: the record's route key, its title and the table's columns."),
            &index,
            true,
        );
        let states = states.expect("a list row holds its computed columns' values");
        let (edit_struct, edit_impl, _) = row(
            &edit_record,
            &format!(
                "The record of `{resource}`'s edit page: its route key, its title, and its attributes that the form's \
                 fields show."
            ),
            &edit,
            false,
        );
        let index_keys = index.iter().map(|field| &field.key);
        let edit_keys = edit.iter().map(|field| &field.key);
        Ok(Self {
            rows: quote!(#index_struct #edit_struct),
            row_impls: quote!(#index_impl #edit_impl),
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
                let route_key = <ResourceModel as ::laravel::model::Model>::META.route_key;
                resource.index_attributes = ::halogen::macro_support::index_attributes(&schema);
                let index_keys: &[&str] = &[#(#index_keys),*];
                for name in &resource.index_attributes {
                    // A computed column's value, and a relation manager's join row's, isn't an attribute.
                    let is_attribute = !resource
                        .table
                        .iter_columns()
                        .any(|column| (column.is_computed() || column.join_row_type().is_some()) && column.name() == name);
                    if name != route_key && !index_keys.contains(&name.as_str()) && is_attribute {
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
                let edit_keys: &[&str] = &[#(#edit_keys),*];
                for name in &resource.edit_attributes {
                    if name != route_key && !edit_keys.contains(&name.as_str()) {
                        resource.problems.push(::std::format!(
                            "{} can't show `{name}` on the edit page: write its column as `{}::{name}` in `form()`",
                            ::core::stringify!(#resource),
                            ::core::stringify!(#model),
                        ));
                    }
                }
                resource
            },
            index_row: quote!(#index_row),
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
                let mut row = #index_row::new(record, &names);
                row.#states = table.computed_states(model, narrowing.lazy_states());
                row
            }),
            edit_record_of: quote!(::halogen::json::to_value(#edit_record::new(record, &resource.edit_attributes))?),
        })
    }
}

/// A field of a row struct, and the attribute of the record that it holds.
pub(super) struct RowField {
    pub(super) ident: Ident,
    /// The attribute's name: a column's `Column::name`, or a string literal.
    pub(super) key: TokenStream,
}

impl RowField {
    /// Adds the field, unless the struct has one of its name already.
    fn push(fields: &mut Vec<Self>, ident: Ident, key: TokenStream) {
        if !fields.iter().any(|field| field.ident.unraw() == ident.unraw()) {
            fields.push(Self { ident, key });
        }
    }
}

/// A row struct, and its constructor and `Serialize` impl, which name the model as `ResourceModel`.
/// The row keeps only the attributes that `names` names. With `states`, it also holds the values of
/// the table's computed columns, in the field that the third item names, which its constructor
/// leaves empty.
///
/// The impl is written out rather than derived: its keys are the record's, a column's
/// `Column::name` and the model's route key name, which only the compiled model knows. A derive
/// would also need Halogen to re-export all of `serde`, and compiler errors in the host would then
/// spell `Option` as `std::option::Option`.
pub(super) fn row(
    name: &Ident,
    doc: &str,
    fields: &[RowField],
    states: bool,
) -> (TokenStream, TokenStream, Option<Ident>) {
    let unused = |base: &str| {
        let mut ident = format_ident!("{base}");
        while fields.iter().any(|field| field.ident.unraw() == ident) {
            ident = format_ident!("{ident}_");
        }
        ident
    };
    let route_key = unused("route_key");
    let states = states.then(|| unused("states"));
    let idents: Vec<&Ident> = fields.iter().map(|field| &field.ident).collect();
    let keys: Vec<&TokenStream> = fields.iter().map(|field| &field.key).collect();
    let states_field = states
        .as_ref()
        .map(|states| quote!(#states: ::halogen::json::Map<::std::string::String, ::halogen::json::Value>,));
    let states_value = states.as_ref().map(|states| quote!(#states: Map::new(),));
    let serialized_states = match &states {
        Some(states) => quote!(.chain(self.#states.iter().map(|(key, value)| (key.as_str(), value)))),
        None => TokenStream::new(),
    };
    // A relation column's field is named as laravel-rust names its key, such as `user__name`.
    let declaration = quote! {
        #[doc = #doc]
        #[allow(non_snake_case)]
        struct #name {
            #route_key: ::core::option::Option<::halogen::json::Value>,
            #(#idents: ::core::option::Option<::halogen::json::Value>,)*
            #states_field
        }
    };
    let implementation = quote! {
        impl #name {
            /// The row of `record`, the record as its model serializes it, with the attributes
            /// of the row's fields that `names` names.
            fn new(record: Value, names: &[::std::string::String]) -> Self {
                let mut record = match record {
                    Value::Object(record) => record,
                    _ => Map::new(),
                };
                let mut take = |key: &str| names.iter().any(|name| name == key).then(|| record.remove(key)).flatten();
                Self {
                    #route_key: take(<ResourceModel as ::laravel::model::Model>::META.route_key),
                    #(#idents: take(#keys),)*
                    #states_value
                }
            }
        }

        impl ::halogen::json::Serialize for #name {
            fn serialize<S: ::halogen::json::Serializer>(
                &self,
                serializer: S,
            ) -> ::core::result::Result<S::Ok, S::Error> {
                let attributes: &[(&str, &::core::option::Option<Value>)] = &[
                    (<ResourceModel as ::laravel::model::Model>::META.route_key, &self.#route_key),
                    #((#keys, &self.#idents),)*
                ];
                serializer.collect_map(
                    attributes
                        .iter()
                        .filter_map(|(key, value)| ::core::option::Option::Some((*key, value.as_ref()?)))
                        #serialized_states,
                )
            }
        }
    };
    (declaration, implementation, states)
}

pub(super) fn column_name(column: &Ident) -> TokenStream {
    quote_spanned!(column.span()=> ::laravel::model::Column::name(&ResourceModel::#column))
}
