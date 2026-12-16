use proc_macro2::TokenStream;
use quote::quote;

use crate::args::Args;

// Each ability with the policy method that decides it, `update` for a policy without a `view`.
pub(super) fn policy_methods(policy: &syn::Path, user: &syn::Path) -> [TokenStream; 5] {
    let policy_name = quote!(#policy).to_string().replace(' ', "");
    let method = |method: &str| format!("{policy_name}::{method}");
    let (view, update) = (method("view"), method("update"));
    let view = quote!(("view", ::std::string::String::from(if declares_view(::core::marker::PhantomData::<#user>) { #view } else { #update })));
    let abilities = [
        ("view_any", "view_any"),
        ("create", "create"),
        ("update", "update"),
        ("delete", "delete"),
    ]
    .map(|(ability, name)| {
        let name = method(name);
        quote!((#ability, ::std::string::String::from(#name)))
    });
    let [view_any, create, update, delete] = abilities;
    [view_any, view, create, update, delete]
}

pub(super) fn doctor(args: &Args, user: &syn::Path) -> TokenStream {
    let policy = args
        .policy
        .as_ref()
        .expect("`Args::parse` requires a resource's policy");
    let abilities = policy_methods(policy, user);
    let is_projected = !args.without_projection;
    let parent_key = match &args.parent_relationship {
        Some(relation) => {
            let relation = relation.to_string();
            quote! {
                meta.columns
                    .iter()
                    .find(|column| column.relations.contains(&#relation))
                    .map(|column| column.name)
            }
        }
        None => quote!(::core::option::Option::None),
    };
    quote! {
        ::core::option::Option::Some(::std::boxed::Box::pin(async move {
            let meta = <ResourceModel as ::laravel::model::Model>::META;
            let connection = ::halogen::macro_support::connection::<ResourceModel>()?;
            let columns = connection.schema().columns(meta.table).await?;
            let rows = if columns.is_empty() {
                0
            } else {
                ResourceModel::query().count().await?
            };
            ::core::result::Result::Ok(::halogen::macro_support::Inspection {
                table: meta.table,
                model_columns: meta.columns.iter().map(|column| column.name).collect(),
                relation_keys: meta
                    .columns
                    .iter()
                    .filter(|column| !column.relations.is_empty())
                    .map(|column| column.name)
                    .collect(),
                parent_key: #parent_key,
                tenant_key: match tenant_ownership() {
                    ::halogen::tenancy::TenantOwnership::Owned {
                        by: ::halogen::tenancy::Ownership::Column(column),
                        ..
                    } => ::core::option::Option::Some(column),
                    _ => ::core::option::Option::None,
                },
                columns: columns
                    .into_iter()
                    .map(|column| ::halogen::macro_support::DatabaseColumn {
                        name: column.name,
                        nullable: column.nullable,
                    })
                    .collect(),
                indexes: connection
                    .schema()
                    .indexes(meta.table)
                    .await?
                    .into_iter()
                    .map(|index| ::halogen::macro_support::DatabaseIndex {
                        columns: index.columns,
                        unique: index.unique || index.primary,
                    })
                    .collect(),
                default_order: ::halogen::macro_support::default_order::<ResourceModel>(
                    &connection,
                    &self.table,
                    DELETED_AT.map(|column| column.name()),
                    is_nullable,
                    is_text,
                )
                .await?,
                foreign_keys: connection
                    .schema()
                    .foreign_keys(meta.table)
                    .await?
                    .into_iter()
                    .map(|key| key.columns)
                    .collect(),
                rows,
                pagination: self.table.pagination_mode(),
                is_projected: #is_projected,
                policy: ::std::vec![#(#abilities),*],
            })
        }))
    }
}
