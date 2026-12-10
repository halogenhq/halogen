use proc_macro2::TokenStream;
use quote::{ToTokens, quote};

/// The changes that a write event carries, with the values of secret columns masked.
pub(super) fn change_items(columns: &[impl ToTokens]) -> TokenStream {
    quote! {
        /// The record's key, as the write events carry it.
        fn key_value(record: &ResourceModel) -> ::laravel::Result<Value> {
            let key = <ResourceModel as ::laravel::model::Model>::META.key.name();
            ::core::result::Result::Ok(to_json(record)?[key].clone())
        }

        // D25: a write event masks the values of the columns whose type keeps them secret.
        struct Mask<T>(::laravel::model::Column<ResourceModel, T>);

        trait Secret {
            fn is_masked(&self) -> bool;
        }

        impl Secret for Mask<::laravel::hash::PasswordHash> {
            fn is_masked(&self) -> bool {
                true
            }
        }

        impl Secret for Mask<::core::option::Option<::laravel::hash::PasswordHash>> {
            fn is_masked(&self) -> bool {
                true
            }
        }

        impl<T> Secret for Mask<::laravel::crypt::Encrypted<T>> {
            fn is_masked(&self) -> bool {
                true
            }
        }

        impl<T> Secret for Mask<::core::option::Option<::laravel::crypt::Encrypted<T>>> {
            fn is_masked(&self) -> bool {
                true
            }
        }

        trait Plain {
            fn is_masked(&self) -> bool;
        }

        impl<T> Plain for &Mask<T> {
            fn is_masked(&self) -> bool {
                false
            }
        }

        /// What a write changed in the columns of the form's fields, from the record `before` to
        /// the record `after`: every column on a create or a delete, and those whose value
        /// changed on an update. A secret column's value is masked, as is the value of a column
        /// that the model doesn't serialize.
        fn changes(
            before: ::core::option::Option<&ResourceModel>,
            after: ::core::option::Option<&ResourceModel>,
        ) -> ::laravel::Result<::std::vec::Vec<::halogen::events::FieldChange>> {
            let fields: &[(&str, bool)] = &[
                #((::laravel::model::Column::name(&ResourceModel::#columns), (&Mask(ResourceModel::#columns)).is_masked()),)*
            ];
            let json = |record: ::core::option::Option<&ResourceModel>| match record {
                ::core::option::Option::Some(record) => to_json(record),
                ::core::option::Option::None => ::core::result::Result::Ok(Value::Null),
            };
            let (old, new) = (json(before)?, json(after)?);
            let mut changes = ::std::vec::Vec::new();
            for &(name, masked) in fields {
                let ::core::option::Option::Some(column) =
                    <ResourceModel as ::laravel::model::Model>::META.columns.iter().find(|column| column.name == name)
                else {
                    continue;
                };
                let (old_value, new_value) = (before.map(column.value), after.map(column.value));
                if before.is_some() && after.is_some() && old_value == new_value {
                    continue;
                }
                let shown = |json: &Value, value: ::core::option::Option<::laravel::db::Value<'_>>| match value {
                    ::core::option::Option::Some(value) if !is_null(&value) => match json.get(name) {
                        ::core::option::Option::Some(json) if !masked => json.clone(),
                        _ => Value::String(::halogen::events::MASKED.into()),
                    },
                    _ => Value::Null,
                };
                changes.push(::halogen::events::FieldChange {
                    field: name.into(),
                    old: shown(&old, old_value),
                    new: shown(&new, new_value),
                });
            }
            ::core::result::Result::Ok(changes)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_write_event_masks_each_form_column_by_its_type() {
        let code = change_items(&[quote!(title), quote!(password)]).to_string();
        assert!(code.contains("fn changes"), "{code}");
        assert!(code.contains("Mask (ResourceModel :: title)"), "{code}");
        assert!(code.contains("Mask (ResourceModel :: password)"), "{code}");
    }
}
