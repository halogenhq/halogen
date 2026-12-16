use proc_macro2::TokenStream;
use quote::quote;

use super::Declaration;
use super::navigation::{autosave, max_content_width};

pub(super) fn resource_schema(
    declaration: &Declaration,
    record_title_attribute: &TokenStream,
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
                form: resource.form.to_schema(),
                infolist: resource.infolist.as_ref().map(::halogen::macro_support::InfolistSpec::to_schema),
                table: ::halogen::schema::Table {
                    record_actions: resource.record_actions.to_schema(),
                    toolbar_actions: resource.toolbar_actions.to_schema(),
                    ..resource_table(resource, &resource.table)
                },
                ..resource_settings(resource)
            }
        }

        /// The schema of the resource's table as `table` is, with its import and export, and no action.
        fn resource_table(
            resource: &#resource,
            table: &::halogen::table::Table<ResourceModel>,
        ) -> ::halogen::schema::Table {
            ::halogen::schema::Table {
                importer: resource.import.as_ref().map(|import| import.importer().to_schema(&resource.form)),
                exporter: resource.export.as_ref().map(|export| export.to_schema(table)),
                ..::halogen::macro_support::resource_table(table, #title_column)
            }
        }

        /// What the schema says of the resource itself: its names and what its pages do.
        fn resource_settings(resource: &#resource) -> ::halogen::schema::Resource {
            ::halogen::schema::Resource {
                v: ::halogen::schema::Version,
                slug: resource.labels.slug.clone(),
                model_label: resource.labels.model_label.text(),
                plural_model_label: resource.labels.plural_model_label.text(),
                navigation_label: resource.labels.navigation_label.text(),
                record_route_key_name: <ResourceModel as ::laravel::model::Model>::META.route_key.into(),
                record_title_attribute: #record_title_attribute,
                max_content_width: #max_content_width,
                form_actions_are_sticky: #form_actions_are_sticky,
                autosave: #autosave,
                ..::halogen::schema::Resource::default()
            }
        }
    }
}
