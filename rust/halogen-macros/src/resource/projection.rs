use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::ext::IdentExt;
use syn::{Ident, LitStr};

use crate::args::Args;
use crate::columns::RelationColumn;

pub(super) struct Projection {
    pub(super) keys: TokenStream,
    pub(super) construct: TokenStream,
    /// The attributes that a row of the list may carry, or `None` for all of them.
    pub(super) index_attributes: TokenStream,
}

impl Projection {
    /// `fields` are the parts' fields beside the form, the table, the lenses, the labels and the edit attributes, and `finish`
    /// what the constructor gives from its `parts`.
    pub(super) fn whole(fields: &TokenStream, finish: &TokenStream) -> Self {
        Self {
            keys: TokenStream::new(),
            construct: quote! {
                let parts = ::halogen::macro_support::ResourceParts {
                    form,
                    table,
                    lenses,
                    labels,
                    #fields
                    edit_attributes: ::core::option::Option::None,
                };
                #finish
            },
            index_attributes: quote!(::core::option::Option::None),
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
        (fields, finish): (&TokenStream, &TokenStream),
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
        let index_keys = index.iter().map(|key| &key.name);
        let edit_keys = edit.iter().map(|key| &key.name);
        Ok(Self {
            keys: quote! {
                impl #resource {
                    /// The attributes that the list page may receive of a record: its route key, its
                    /// title and the columns of its tables.
                    const INDEX_KEYS: &'static [&'static str] =
                        &[<ResourceModel as ::laravel::model::Model>::META.route_key, #(#index_keys),*];

                    /// The attributes that the edit and View pages may receive of a record: its route
                    /// key, its title, and the form's fields.
                    const EDIT_KEYS: &'static [&'static str] =
                        &[<ResourceModel as ::laravel::model::Model>::META.route_key, #(#edit_keys),*];
                }
            },
            construct: quote! {
                let mut parts = ::halogen::macro_support::ResourceParts {
                    form,
                    table,
                    lenses,
                    labels,
                    #fields
                    edit_attributes: ::core::option::Option::None,
                };
                let unread =
                    parts.unread_columns(::core::stringify!(#resource), ::core::stringify!(#model), Self::INDEX_KEYS);
                parts.problems.extend(unread);
                let mut edit_attributes = ::halogen::macro_support::edit_attributes(&parts.declared_schema());
                // No column holds an extra input, a manager's join row or a related value, which the edit page loads
                // on its own, so the record has none of them to show.
                let form = &parts.form;
                edit_attributes.retain(|name| {
                    !form.fields().any(|field| {
                        field.name() == name
                            && (field.is_extra_input()
                                || field.is_join_row()
                                || ::halogen::macro_support::keeps_related_value(field))
                    })
                });
                for name in &edit_attributes {
                    if !Self::EDIT_KEYS.contains(&name.as_str()) {
                        parts.problems.push(::std::format!(
                            "{} can't show `{name}` on the edit page: write its column as `{}::{name}` in `form()`",
                            ::core::stringify!(#resource),
                            ::core::stringify!(#model),
                        ));
                    }
                }
                parts.edit_attributes = ::core::option::Option::Some(
                    Self::EDIT_KEYS
                        .iter()
                        .copied()
                        .filter(|key| edit_attributes.iter().any(|name| name == key))
                        .collect(),
                );
                #finish
            },
            index_attributes: quote!(::core::option::Option::Some(#resource::INDEX_KEYS)),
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
