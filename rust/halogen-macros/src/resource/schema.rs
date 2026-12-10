//! The schema of the resource's pages, which the panel sends to the renderer.

use proc_macro2::TokenStream;
use quote::quote;

use super::Declaration;
use super::navigation::{autosave, max_content_width};

/// The schema of the resource's pages, with every field, column and action: `table_actions_schema`
/// holds the fields of the table's actions, and `title_column` names the column of the records'
/// titles, which `record_title_attribute` gives as an attribute.
pub(super) fn resource_schema(
    declaration: &Declaration,
    record_title_attribute: &TokenStream,
    table_actions_schema: &TokenStream,
    title_column: &TokenStream,
) -> TokenStream {
    let Declaration { args, resource, .. } = *declaration;
    let max_content_width = max_content_width(args.max_content_width.as_ref());
    let form_actions_are_sticky = !args.without_sticky_form_actions;
    let autosave = autosave(args.autosave.as_ref());
    quote! {
        /// The schema of the resource's pages, with every field, column and action.
        fn resource_schema(resource: &#resource) -> ::halogen::schema::Resource {
            ::halogen::schema::Resource {
                v: ::halogen::schema::Version,
                slug: resource.labels.slug.clone(),
                model_label: resource.labels.model_label.clone(),
                plural_model_label: resource.labels.plural_model_label.clone(),
                navigation_label: resource.labels.navigation_label.clone(),
                record_route_key_name: <ResourceModel as ::laravel::model::Model>::META.route_key.into(),
                record_title_attribute: #record_title_attribute,
                form: resource.form.to_schema(),
                infolist: resource.infolist.as_ref().map(::halogen::entries::Infolist::to_schema),
                table: ::halogen::schema::Table {
                    #table_actions_schema
                    importer: resource.import.as_ref().map(|import| import.to_schema(&resource.form)),
                    exporter: resource.export.as_ref().map(|export| export.to_schema(&resource.table)),
                    ..::halogen::macro_support::resource_table(&resource.table, #title_column)
                },
                max_content_width: #max_content_width,
                form_actions_are_sticky: #form_actions_are_sticky,
                autosave: #autosave,
                breadcrumbs: ::std::vec::Vec::new(),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::resource::declared;

    #[test]
    fn the_schema_reads_the_resource() {
        let args = quote!(model = Post, policy = PostPolicy, without_sticky_form_actions);
        declared(args, quote!(impl PostResource {}), |declaration| {
            let none = quote!(::core::option::Option::None);
            let code = resource_schema(declaration, &none, &quote!(), &none).to_string();
            assert!(
                code.contains("fn resource_schema (resource : & PostResource)"),
                "{code}"
            );
            assert!(code.contains("form_actions_are_sticky : false"), "{code}");
        });
    }
}
