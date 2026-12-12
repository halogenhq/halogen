//! The records that the edit and View pages and a guest's form read: projected, with the record's
//! version, its related records, its lock and its page's header actions.

use proc_macro2::TokenStream;
use quote::quote;
use syn::Ident;

use super::has_many::HasManyCode;
use super::lifecycle::Lifecycle;
use super::links::Links;
use super::version::Version;

/// What the readers of a form's record read: the hooks and the projections of the record.
pub(super) struct FormRecords<'a> {
    pub(super) resource: &'a Ident,
    pub(super) user: &'a syn::Path,
    pub(super) lifecycle: &'a Lifecycle,
    pub(super) version: &'a Version,
    pub(super) links: &'a Links,
    pub(super) children: &'a HasManyCode,
    /// The end of `form_record`, which returns the record with its page's header actions.
    pub(super) form_record_actions: &'a TokenStream,
    pub(super) record_title_attribute: &'a TokenStream,
}

/// The records that the edit and View pages and a guest's form read.
pub(super) fn form_records(parts: FormRecords) -> TokenStream {
    let FormRecords {
        resource,
        user,
        lifecycle,
        version,
        links,
        children,
        form_record_actions,
        record_title_attribute,
    } = parts;
    let Lifecycle {
        form_locked,
        mutate_before_fill,
        ..
    } = lifecycle;
    let add_version = &version.add;
    let link_record = &links.link_record;
    let child_record = &children.record;
    quote! {
        /// The record of the edit or View page, and the page's header actions with what each
        /// is on the record for `user`. The record is projected, with its version and the
        /// states of the form's entries that `operation`'s page shows, or on the View page of a
        /// resource with an infolist, only its route key, its title and the states of the
        /// infolist's entries outside lazy sections, with the infolist as the user may see it on
        /// the record, and the title that the resource's `record_title` gives it. The user may
        /// `view` the record when `can_view`.
        async fn form_record(
            resource: &#resource,
            user: &#user,
            model: &ResourceModel,
            operation: ::halogen::form::Operation,
            can_view: bool,
        ) -> ::laravel::Result<::halogen::macro_support::FormRecord> {
            let attributes = match to_json(model)? {
                Value::Object(attributes) => attributes,
                _ => Map::new(),
            };
            let (mut record, entries, infolist) = match (operation, &resource.infolist) {
                (::halogen::form::Operation::View, ::core::option::Option::Some(infolist)) => {
                    let access = infolist_access(resource, user, model, infolist).await?;
                    let title: ::core::option::Option<::std::string::String> = #record_title_attribute;
                    let keys = ::core::iter::once(<ResourceModel as ::laravel::model::Model>::META.route_key)
                        .chain(title.as_deref());
                    let record: Map<::std::string::String, Value> = keys
                        .filter_map(|key| ::core::option::Option::Some((key.into(), attributes.get(key)?.clone())))
                        .collect();
                    let entries = infolist.entry_states(model, &attributes, &access).await?;
                    (Value::Object(record), entries, ::core::option::Option::Some(infolist.to_schema_for(&access)))
                }
                _ => {
                    let entries = resource.form.entry_states(operation, model, &attributes)?;
                    let mut record = edit_record(resource, model)?;
                    #child_record
                    #add_version
                    #link_record
                    #mutate_before_fill
                    (record, entries, ::core::option::Option::None)
                }
            };
            if let Value::Object(record) = &mut record {
                record.extend(entries.values);
                if let ::core::option::Option::Some(title) = own_title(model) {
                    record.insert(::halogen::schema::RECORD_TITLE.into(), Value::String(title));
                }
            }
            let entry_urls = entries.urls;
            let locked_form = match operation {
                ::halogen::form::Operation::Edit => {
                    let reason = form_locked(model, user).await;
                    ::halogen::macro_support::locked_form(&resource.form, user, &attributes, reason).await?
                }
                _ => ::core::option::Option::None,
            };
            let key = attributes
                .get(<ResourceModel as ::laravel::model::Model>::META.key.name())
                .cloned()
                .unwrap_or_default();
            #form_record_actions
        }

        /// The record of a guest's View page: its route key, its title and the states of the
        /// infolist's entries outside lazy sections, with the infolist as a guest may see it on
        /// the record, and no action, since a guest runs none.
        async fn guest_record(
            resource: &#resource,
            model: &ResourceModel,
        ) -> ::laravel::Result<::halogen::macro_support::FormRecord> {
            let infolist = resource.infolist.as_ref().ok_or_else(|| ::laravel::abort(403))?;
            let attributes = match to_json(model)? {
                Value::Object(attributes) => attributes,
                _ => Map::new(),
            };
            let access = infolist.access_to(::core::option::Option::None::<&#user>, model).await?;
            let title: ::core::option::Option<::std::string::String> = #record_title_attribute;
            let keys = ::core::iter::once(<ResourceModel as ::laravel::model::Model>::META.route_key)
                .chain(title.as_deref());
            let mut record: Map<::std::string::String, Value> = keys
                .filter_map(|key| ::core::option::Option::Some((key.into(), attributes.get(key)?.clone())))
                .collect();
            let entries = infolist.entry_states(model, &attributes, &access).await?;
            record.extend(entries.values);
            if let ::core::option::Option::Some(title) = own_title(model) {
                record.insert(::halogen::schema::RECORD_TITLE.into(), Value::String(title));
            }
            ::core::result::Result::Ok(::halogen::macro_support::FormRecord {
                key: attributes
                    .get(<ResourceModel as ::laravel::model::Model>::META.key.name())
                    .cloned()
                    .unwrap_or_default(),
                record: Value::Object(record),
                entry_urls: entries.urls,
                header_actions: ::std::vec::Vec::new(),
                action_states: ::std::collections::BTreeMap::new(),
                can_view: true,
                locked_form: ::core::option::Option::None,
                infolist: ::core::option::Option::Some(infolist.to_schema_for(&access)),
            })
        }

        /// Why the record's form is locked, which the resource's `form_locked` says, if it is.
        async fn form_locked(
            record: &ResourceModel,
            user: &#user,
        ) -> ::core::option::Option<::std::string::String> {
            #form_locked
        }
    }
}

/// `edit_record`, the record projected to the attributes that the edit and View pages show, by
/// `edit_record_of`.
pub(super) fn edit_record(resource: &Ident, edit_record_of: &TokenStream) -> TokenStream {
    quote! {
        /// The record, projected to the attributes that the edit and View pages show.
        fn edit_record(resource: &#resource, model: &ResourceModel) -> ::laravel::Result<Value> {
            let record = to_json(model)?;
            resource.form.format_states(#edit_record_of)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resource::declared;
    use crate::resource::has_many::has_many_code;
    use crate::resource::links::links;

    #[test]
    fn the_form_record_is_projected_for_the_user() {
        let hooks = quote!(
            impl PostResource {
                fn mutate_before_fill(data: &mut FormData<Post>, post: &Post, user: &User) -> laravel::Result<()> {
                    Ok(())
                }
            }
        );
        declared(quote!(model = Post, policy = PostPolicy), hooks, |declaration| {
            let none = quote!();
            let code = form_records(FormRecords {
                resource: declaration.resource,
                user: declaration.user,
                lifecycle: &Lifecycle::of(declaration),
                version: &Version::of(declaration, false),
                links: &links(declaration.resource, &[]),
                children: &has_many_code(declaration.resource, declaration.user, &[]),
                form_record_actions: &none,
                record_title_attribute: &none,
            })
            .to_string();
            assert!(
                code.contains("async fn form_record (resource : & PostResource"),
                "{code}"
            );
            assert!(
                code.contains("PostResource :: mutate_before_fill (& mut data , model , user) ?"),
                "{code}"
            );
        });
    }

    #[test]
    fn the_edit_record_is_the_projected_record_formatted_by_the_form() {
        let code = edit_record(&quote::format_ident!("PostResource"), &quote!(projected(record))).to_string();
        assert!(
            code.contains("resource . form . format_states (projected (record))"),
            "{code}"
        );
    }
}
