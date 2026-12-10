//! The `#[belongs_to_many]` fields of a form, which link records through the join table.

use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::{Ident, LitStr};

use crate::columns::ManyRelationship;

/// The code of the form's `#[belongs_to_many]` fields, which link records through their relation's
/// join table after the write, rather than writing a column.
pub(super) struct Links {
    /// The fields' names, which are the relations'.
    pub(super) names: Vec<LitStr>,
    /// `linked`, `take_links` and `sync_links`.
    pub(super) fns: TokenStream,
    /// The statement of `validate` that adds the keys that an edited record links to its JSON.
    pub(super) link_stored: TokenStream,
    /// The statements of `validate` that check that each key a field adds exists, when the panel has
    /// no resource of its related model, whose scope `check_relationships` checks.
    pub(super) check_exists: TokenStream,
    /// `relationships`' `(field, TypeId)` pairs.
    pub(super) types: Vec<TokenStream>,
    /// The statements of a save that take the fields' keys from the input, then sync them on a create
    /// or an update, and add what the sync changed to the event's `changes`.
    pub(super) take: TokenStream,
    pub(super) sync_create: TokenStream,
    pub(super) sync_update: TokenStream,
    pub(super) add_changes: TokenStream,
    /// The statements of `form_record` and of a conflict that add the keys that the record links to
    /// its JSON.
    pub(super) link_record: TokenStream,
    pub(super) link_theirs: TokenStream,
}

pub(super) fn links(resource: &Ident, many: &[ManyRelationship]) -> Links {
    let names: Vec<LitStr> = many
        .iter()
        .map(|many| LitStr::new(&many.relation.unraw().to_string(), many.relation.span()))
        .collect();
    let model_key = |related: &syn::Path| quote_spanned!(related.span()=> <#related as ::laravel::model::Model>::Key);
    let each = |body: &dyn Fn(&LitStr, &ManyRelationship) -> TokenStream| -> Vec<TokenStream> {
        names.iter().zip(many).map(|(name, many)| body(name, many)).collect()
    };
    if many.is_empty() {
        return Links {
            names,
            fns: TokenStream::new(),
            link_stored: TokenStream::new(),
            check_exists: TokenStream::new(),
            types: Vec::new(),
            take: TokenStream::new(),
            sync_create: TokenStream::new(),
            sync_update: TokenStream::new(),
            add_changes: TokenStream::new(),
            link_record: TokenStream::new(),
            link_theirs: TokenStream::new(),
        };
    }
    // The relation's method, as a function that returns a `ManyToMany`, which only a
    // `#[belongs_to_many]` relation's does: any other is one type error, at the relation.
    let many_to_many = |relation: &Ident, related: &syn::Path| {
        quote_spanned!(relation.span()=>
            let relation: fn(&ResourceModel) -> ::laravel::model::ManyToMany<ResourceModel, #related, _> =
                ResourceModel::#relation;
        )
    };
    let linked = each(&|name, ManyRelationship { relation, related, .. }| {
        let many_to_many = many_to_many(relation, related);
        quote_spanned!(related.span()=> {
            #many_to_many
            let key = <#related as ::laravel::model::Model>::META.key;
            let keys = relation(record).query().order_by(key).pluck(key).await?;
            linked.insert(
                ::std::string::String::from(#name),
                Value::Array(keys.iter().map(|key| Value::String(::std::string::ToString::to_string(key))).collect()),
            );
        })
    });
    let sync = each(&|name, ManyRelationship { relation, related, .. }| {
        let key = model_key(related);
        let many_to_many = many_to_many(relation, related);
        quote_spanned!(related.span()=>
            if let ::core::option::Option::Some(::core::option::Option::Some(keys)) = links.next() {
                #many_to_many
                let column = <#related as ::laravel::model::Model>::META.key;
                let current_keys = async || -> ::laravel::Result<Value> {
                    let keys = relation(record).query().order_by(column).pluck(column).await?;
                    ::core::result::Result::Ok(Value::Array(
                        keys.iter().map(|key| Value::String(::std::string::ToString::to_string(key))).collect(),
                    ))
                };
                let old = if created { Value::Null } else { current_keys().await? };
                let keys = keys
                    .iter()
                    .map(|key| ::halogen::macro_support::parse_key::<#key>(key))
                    .collect::<::laravel::Result<::std::vec::Vec<_>>>()?;
                relation(record).sync(keys).await?;
                let new = current_keys().await?;
                if old != new {
                    changes.push(::halogen::events::FieldChange {
                        field: ::std::string::String::from(#name),
                        old,
                        new,
                    });
                }
            }
        )
    });
    let fns = quote! {
        /// The keys of the records that each `#[belongs_to_many]` field's relation links to
        /// `record`, as text, by field.
        async fn linked(record: &ResourceModel) -> ::laravel::Result<Map<::std::string::String, Value>> {
            let mut linked = Map::new();
            #(#linked)*
            ::core::result::Result::Ok(linked)
        }

        /// Adds the keys that `model` links through each of the form's `#[belongs_to_many]` fields
        /// to `record`, its JSON.
        async fn add_links(resource: &#resource, model: &ResourceModel, record: &mut Value) -> ::laravel::Result<()> {
            if let Value::Object(record) = record {
                for (name, keys) in linked(model).await? {
                    if resource.form.fields().any(|field| field.name() == name) {
                        record.insert(name, keys);
                    }
                }
            }
            ::core::result::Result::Ok(())
        }

        /// The keys that the input links through each `#[belongs_to_many]` field, in `form()`'s
        /// order: `None` for a field that it doesn't write.
        fn take_links(
            form: &mut ::halogen::macro_support::FormInput,
        ) -> ::std::vec::Vec<::core::option::Option<::std::vec::Vec<::std::string::String>>> {
            ::std::vec![#(form.take::<::halogen::macro_support::RelatedKeys>(#names)),*]
        }

        /// Links `record`, which the save `created` or updated, to exactly the records of `links`,
        /// which `take_links` took, through each relation's `sync`, inside the save's transaction.
        /// Returns the changes of the fields whose keys changed, for the write's event: their keys
        /// before, `null` on a create, and after.
        async fn sync_links(
            record: &ResourceModel,
            links: ::std::vec::Vec<::core::option::Option<::std::vec::Vec<::std::string::String>>>,
            created: bool,
        ) -> ::laravel::Result<::std::vec::Vec<::halogen::events::FieldChange>> {
            let mut links = links.into_iter();
            let mut changes = ::std::vec::Vec::new();
            #(#sync)*
            ::core::result::Result::Ok(changes)
        }
    };
    let check_exists = each(&|name, ManyRelationship { related, .. }| {
        quote_spanned!(related.span()=>
            if !related.iter().any(|(field, _)| *field == #name) {
                let keys = input.attached(#name, stored.as_ref()).unwrap_or_default();
                if !finds_every_key(#related::query(), &keys).await? {
                    return ::core::result::Result::Err(::halogen::macro_support::invalid_choice(form, #name));
                }
            }
        )
    });
    let types = each(
        &|name, ManyRelationship { related, .. }| quote_spanned!(related.span()=> (#name, ::core::any::TypeId::of::<#related>())),
    );
    Links {
        fns,
        link_stored: quote! {
            if let (::core::option::Option::Some(record), ::core::option::Option::Some(stored)) = (record, stored.as_mut()) {
                stored.extend(linked(record).await?);
            }
        },
        check_exists: quote!(#(#check_exists)*),
        types,
        take: quote!(let links = take_links(&mut form);),
        sync_create: quote!(let link_changes = sync_links(&record, links, true).await?;),
        sync_update: quote!(let link_changes = sync_links(&record, links, false).await?;),
        add_changes: quote!(changes.extend(link_changes);),
        link_record: quote!(add_links(resource, model, &mut record).await?;),
        // A conflict's record holds the keys, so that merging it never sends back keys that another
        // save changed.
        link_theirs: quote!(add_links(self, &record, &mut theirs).await?;),
        names,
    }
}
