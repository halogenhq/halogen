use proc_macro2::TokenStream;
use quote::quote;
use syn::Ident;

use super::lifecycle::Lifecycle;

pub(super) struct FormRecords<'a> {
    pub(super) user: &'a syn::Path,
    pub(super) lifecycle: &'a Lifecycle,
    pub(super) record_title_attribute: &'a TokenStream,
}

pub(super) fn form_records(parts: FormRecords) -> TokenStream {
    let FormRecords {
        user,
        lifecycle,
        record_title_attribute,
    } = parts;
    let Lifecycle {
        form_locked,
        mutate_before_fill,
        ..
    } = lifecycle;
    quote! {
        /// The record of the edit or View page, and the page's header actions with what each
        /// is on the record for `user`. The record is projected, with its version and the
        /// states of the form's entries that `operation`'s page shows, or on the View page of a
        /// resource with an infolist, only its route key, its title and the states of the
        /// infolist's entries outside lazy sections, with the infolist as the user may see it on
        /// the record, and the title that the resource's `record_title` gives it. The user may
        /// `view` the record when `can_view`.
        async fn form_record(
            resource: &::halogen::macro_support::DeclaredResource<'_, #user>,
            user: &#user,
            read: &::halogen::macro_support::ReadRecord,
            operation: ::halogen::form::Operation,
            can_view: bool,
        ) -> ::laravel::Result<::halogen::macro_support::FormRecord> {
            let model = read.record().downcast_ref::<ResourceModel>()?;
            let mut attributes = match to_json(model)? {
                Value::Object(attributes) => attributes,
                _ => Map::new(),
            };
            let (mut record, entries, infolist, lazy_sections) = match (operation, &resource.infolist) {
                (::halogen::form::Operation::View, ::core::option::Option::Some(infolist)) => {
                    let fields = ::halogen::macro_support::field_access(resource, &resource.form, user).await?;
                    let hidden = move |name: &str| fields.is_hidden(name);
                    attributes.extend(resource.edit_form().plugin_values(read.record(), &hidden).await?);
                    let access = infolist_access(resource, user, read.record(), infolist).await?;
                    let title: ::core::option::Option<::std::string::String> = #record_title_attribute;
                    let keys = ::core::iter::once(<ResourceModel as ::laravel::model::Model>::META.route_key)
                        .chain(title.as_deref());
                    let record: Map<::std::string::String, Value> = keys
                        .filter_map(|key| ::core::option::Option::Some((key.into(), attributes.get(key)?.clone())))
                        .collect();
                    let entries = infolist.entry_states(read.record(), &attributes, &access).await?;
                    let lazy_sections = infolist.lazy_sections(&access);
                    (Value::Object(record), entries, ::core::option::Option::Some(access), lazy_sections)
                }
                _ => {
                    let access = ::halogen::macro_support::field_access(resource, &resource.form, user).await?;
                    let entries = resource.form.entry_states(operation, read.record(), &attributes, &access)?;
                    let mut record = resource.edit_form().page_record(read.record()).await?;
                    if let Value::Object(values) = &mut record {
                        fill_form(values, model, user).await?;
                    }
                    (record, entries, ::core::option::Option::None, ::std::vec::Vec::new())
                }
            };
            if let Value::Object(record) = &mut record {
                record.extend(entries.values);
                if let ::core::option::Option::Some(title) = own_title(model) {
                    record.insert(::halogen::schema::RECORD_TITLE.into(), Value::String(title));
                }
            }
            let entry_urls = entries.urls;
            let reason = match operation {
                ::halogen::form::Operation::Edit => form_locked(model, user).await,
                _ => ::core::option::Option::None,
            };
            let locked_form = ::halogen::macro_support::record_form(
                resource,
                &resource.edit_form(),
                user,
                operation,
                read.record(),
                &attributes,
                reason,
            )
            .await?;
            let key = attributes
                .get(<ResourceModel as ::laravel::model::Model>::META.key.name())
                .cloned()
                .unwrap_or_default();
            let mut page = ::halogen::macro_support::FormRecord {
                model: ::core::clone::Clone::clone(read),
                key,
                record,
                entry_urls,
                header_actions: ::std::vec::Vec::new(),
                action_states: ::std::collections::BTreeMap::new(),
                action_badges: ::core::default::Default::default(),
                can_view,
                locked_form,
                infolist,
                lazy_sections,
            };
            resource.add_page_actions(user, operation, &mut page).await?;
            ::core::result::Result::Ok(page)
        }

        /// The record of a guest's View page: its route key, its title and the states of the
        /// infolist's entries outside lazy sections, with the infolist as a guest may see it on
        /// the record, or without an infolist the form's record, which the page shows read-only
        /// without the fields that a guest may not see, and no action, since a guest runs none.
        async fn guest_record(
            resource: &::halogen::macro_support::DeclaredResource<'_, #user>,
            read: &::halogen::macro_support::ReadRecord,
        ) -> ::laravel::Result<::halogen::macro_support::FormRecord> {
            let model = read.record().downcast_ref::<ResourceModel>()?;
            let attributes = match to_json(model)? {
                Value::Object(attributes) => attributes,
                _ => Map::new(),
            };
            let key = attributes
                .get(<ResourceModel as ::laravel::model::Model>::META.key.name())
                .cloned()
                .unwrap_or_default();
            let ::core::option::Option::Some(infolist) = resource.infolist.as_ref() else {
                let access = resource.form.guest_access().await?;
                let entries = resource.form.entry_states(
                    ::halogen::form::Operation::View,
                    read.record(),
                    &attributes,
                    &access,
                )?;
                let mut record = resource.edit_form().page_record(read.record()).await?;
                if let Value::Object(record) = &mut record {
                    record.extend(entries.values);
                    if let ::core::option::Option::Some(title) = own_title(model) {
                        record.insert(::halogen::schema::RECORD_TITLE.into(), Value::String(title));
                    }
                }
                return ::core::result::Result::Ok(::halogen::macro_support::FormRecord {
                    model: ::core::clone::Clone::clone(read),
                    key,
                    record,
                    entry_urls: entries.urls,
                    header_actions: ::std::vec::Vec::new(),
                    action_states: ::std::collections::BTreeMap::new(),
                    action_badges: ::core::default::Default::default(),
                    can_view: true,
                    locked_form: ::core::option::Option::None,
                    lazy_sections: ::std::vec::Vec::new(),
                    infolist: ::core::option::Option::None,
                });
            };
            let access = infolist.access_to(::core::option::Option::None::<&#user>, read.record()).await?;
            let title: ::core::option::Option<::std::string::String> = #record_title_attribute;
            let keys = ::core::iter::once(<ResourceModel as ::laravel::model::Model>::META.route_key)
                .chain(title.as_deref());
            let mut record: Map<::std::string::String, Value> = keys
                .filter_map(|key| ::core::option::Option::Some((key.into(), attributes.get(key)?.clone())))
                .collect();
            let entries = infolist.entry_states(read.record(), &attributes, &access).await?;
            record.extend(entries.values);
            if let ::core::option::Option::Some(title) = own_title(model) {
                record.insert(::halogen::schema::RECORD_TITLE.into(), Value::String(title));
            }
            ::core::result::Result::Ok(::halogen::macro_support::FormRecord {
                model: ::core::clone::Clone::clone(read),
                key,
                record: Value::Object(record),
                entry_urls: entries.urls,
                header_actions: ::std::vec::Vec::new(),
                action_states: ::std::collections::BTreeMap::new(),
                action_badges: ::core::default::Default::default(),
                can_view: true,
                locked_form: ::core::option::Option::None,
                lazy_sections: infolist.lazy_sections(&access),
                infolist: ::core::option::Option::Some(access),
            })
        }

        /// Changes `values`, the form's values of the record, as the resource's `mutate_before_fill` does.
        async fn fill_form(
            values: &mut Map<::std::string::String, Value>,
            record: &ResourceModel,
            user: &#user,
        ) -> ::laravel::Result<()> {
            #mutate_before_fill
            ::core::result::Result::Ok(())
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

pub(super) fn current_version(resource: &Ident, user: &syn::Path) -> TokenStream {
    quote! {
        /// The record's version token (D24), which an action that requires one compares.
        async fn current_version(
            resource: &::halogen::macro_support::DeclaredResource<'_, #user>,
            model: &ResourceModel,
        ) -> ::laravel::Result<::core::option::Option<Value>> {
            resource
                .edit_form()
                .current_version(&::halogen::ErasedRecord::new(::core::stringify!(#resource), model))
                .await
        }
    }
}
