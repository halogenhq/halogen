use proc_macro2::TokenStream;
use quote::{format_ident, quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{ImplItem, ItemImpl, LitStr, Type};

use crate::args::Args;
use crate::columns::{BoundColumns, Relationship, bound_columns};

pub fn expand(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let args = Args::parse(args)?;
    let block: ItemImpl = syn::parse2(item)?;
    if let Some((_, trait_, _)) = &block.trait_ {
        return Err(syn::Error::new_spanned(
            trait_,
            "`#[halogen::resource]` goes on an inherent `impl`, such as `impl PostResource { .. }`",
        ));
    }
    if !block.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(
            &block.generics,
            "a resource can't have generic parameters",
        ));
    }
    let Type::Path(self_ty) = &*block.self_ty else {
        return Err(syn::Error::new_spanned(
            &block.self_ty,
            "expected a type name, such as `PostResource`",
        ));
    };
    let Some(resource) = self_ty.path.get_ident() else {
        return Err(syn::Error::new_spanned(
            self_ty,
            "expected a type name, such as `PostResource`",
        ));
    };

    let Args {
        model,
        policy,
        user,
        without_projection,
        ..
    } = &args;
    let model_name = &model.segments.last().expect("a path has a segment").ident;
    let function = |name: &str| {
        block.items.iter().find_map(|item| match item {
            ImplItem::Fn(function) if function.sig.ident == name => Some(function),
            _ => None,
        })
    };
    let required = |name: &str, kind: &str| {
        function(name).ok_or_else(|| {
            syn::Error::new_spanned(
                resource,
                format!(
                    "`#[halogen::resource]` needs `fn {name}({name}: {kind}<{model_name}>) -> {kind}<{model_name}>` \
                     in this `impl`"
                ),
            )
        })
    };
    let form = required("form", "Form")?;
    let table = required("table", "Table")?;
    let rules = match function("rules") {
        Some(rules) => {
            let name = &rules.sig.ident;
            quote!(#resource::#name(user, record))
        }
        None => quote!({
            let _ = (user, record);
            ::laravel::validation::Rules::new()
        }),
    };

    let BoundColumns { columns, relationships } = bound_columns(model, form);
    let BoundColumns {
        columns: table_columns,
        relationships: table_relationships,
    } = bound_columns(model, table);
    let create = write(
        quote!(create),
        quote!({
            let create: <ResourceModel as ::laravel::model::Model>::Create =
                ::core::convert::From::from(::laravel::model::CreateBuilder::new());
            create
        }),
        &columns,
    );
    let update = write(quote!(update), quote!(record.update()), &columns);
    // The record a relationship chooses must exist, so that a bad key is a field error rather than
    // a foreign key violation or an orphan row.
    let exists = relationships.iter().map(|Relationship { key, related, .. }| {
        quote_spanned!(related.span()=>
            .field(
                ::laravel::model::Column::name(&ResourceModel::#key),
                [<::laravel::validation::Rule as ::laravel::validation::DatabaseRules>::exists(
                    <#related as ::laravel::model::Model>::META.key,
                )],
            )
        )
    });

    // Each relationship filter offers the related model's records, labelled by its title column, to
    // the users who may see them, and no options to the others.
    let filter_relationship_options = table_relationships.iter().map(|Relationship { key, related, title }| {
        quote_spanned!(related.span()=>
            {
                let key = ::laravel::model::Column::name(&ResourceModel::#key);
                let mut options = Map::new();
                if related.contains(&key) {
                    let title = ::laravel::model::Column::name(&#related::#title);
                    let meta = <#related as ::laravel::model::Model>::META;
                    let records = #related::query()
                        .order_by(::laravel::db::col(::std::format!("{}.{title}", meta.table)).order(::laravel::db::Direction::Asc))
                        .limit(::halogen::table::MAX_RELATIONSHIP_OPTIONS)
                        .get()
                        .await?;
                    for record in &records {
                        let record = ::halogen::json::to_value(record)?;
                        if let ::core::option::Option::Some(value) = ::halogen::table::option_text(&record[meta.key.name()]) {
                            let label = ::halogen::table::option_text(&record[title]).unwrap_or_default();
                            options.insert(value, Value::String(label));
                        }
                    }
                }
                self.table.fill_relationship_options(&mut schema.table, key, options);
            }
        )
    });

    // A select and a filter on one column share its relationship, which the panel authorizes once.
    let mut all_relationships: Vec<&Relationship> = relationships.iter().collect();
    for relationship in &table_relationships {
        if !all_relationships.iter().any(|known| known.key == relationship.key) {
            all_relationships.push(relationship);
        }
    }
    let relationship_types = all_relationships.iter().map(|Relationship { key, related, .. }| {
        quote_spanned!(related.span()=>
            (::laravel::model::Column::name(&ResourceModel::#key), ::core::any::TypeId::of::<#related>())
        )
    });
    // Each relationship's options come from its related model's own query, which only the macro can
    // name. The titles are text columns, which `Select::relationship` checks.
    let field_relationship_options = relationships.iter().map(|Relationship { key, related, title }| {
        quote_spanned!(related.span()=>
            if field == ::laravel::model::Column::name(&ResourceModel::#key) {
                let title = #related::#title;
                let records = #related::query()
                    .when_some(search, |query, term| query.filter(title.contains(term)))
                    .order_by(title.asc())
                    .limit(::halogen::form::fields::relation::OPTIONS_LIMIT)
                    .get()
                    .await?;
                let key = <#related as ::laravel::model::Model>::META.key.name();
                return records
                    .iter()
                    .map(|record| {
                        let record = ::halogen::json::to_value(record)?;
                        ::core::result::Result::Ok(::halogen::form::fields::relation::option_of(
                            &record,
                            key,
                            ::laravel::model::Column::name(&title),
                        ))
                    })
                    .collect();
            }
        )
    });
    let relationship_option = relationships.iter().map(|Relationship { key, related, title }| {
        quote_spanned!(related.span()=>
            if field == ::laravel::model::Column::name(&ResourceModel::#key) {
                let ::core::option::Option::Some(value) =
                    ::halogen::decode_key::<<#related as ::laravel::model::Model>::Key>(value)
                else {
                    return ::core::result::Result::Ok(::core::option::Option::None);
                };
                let ::core::option::Option::Some(record) = #related::query().find(value).await? else {
                    return ::core::result::Result::Ok(::core::option::Option::None);
                };
                let key = <#related as ::laravel::model::Model>::META.key.name();
                return ::core::result::Result::Ok(::core::option::Option::Some(
                    ::halogen::form::fields::relation::option_of(
                        &::halogen::json::to_value(&record)?,
                        key,
                        ::laravel::model::Column::name(&#related::#title),
                    ),
                ));
            }
        )
    });

    // The pages receive the columns that the form and the table bind through the model's typed
    // fields. `without_projection` sends whole records, and reads no field, so it also suits a
    // model whose fields the resource can't see.
    let mut bound: Vec<&syn::Ident> = Vec::new();
    for column in columns.iter().chain(&table_columns) {
        if !bound.contains(&column) {
            bound.push(column);
        }
    }
    let (attribute, projected) = if *without_projection {
        (
            quote!({
                let _ = (record, name);
                ::core::option::Option::None
            }),
            quote!({
                let _ = names;
                to_json(record)
            }),
        )
    } else {
        (
            quote!({
                // A column whose type doesn't serialize, such as a password hash, gives `None`.
                struct Field<'a, T>(&'a T);

                trait Serialized {
                    fn json(&self) -> ::core::option::Option<Value>;
                }

                impl<T: ::halogen::json::Attribute> Serialized for Field<'_, T> {
                    fn json(&self) -> ::core::option::Option<Value> {
                        ::halogen::json::Attribute::to_attribute(self.0)
                    }
                }

                trait Unserialized {
                    fn json(&self) -> ::core::option::Option<Value>;
                }

                impl<T> Unserialized for &Field<'_, T> {
                    fn json(&self) -> ::core::option::Option<Value> {
                        ::core::option::Option::None
                    }
                }

                #(
                    if name == ::laravel::model::Column::name(&ResourceModel::#bound) {
                        return (&Field(&record.#bound)).json();
                    }
                )*
                let _ = (record, name);
                ::core::option::Option::None
            }),
            quote!({
                ::core::result::Result::Ok(Value::Object(::halogen::project(
                    names,
                    |name| attribute(record, name),
                    || to_json(record),
                )?))
            }),
        )
    };

    let labels = labels(&args, &model_name.to_string());
    let navigation_icon = option(&args.navigation_icon);
    let record_title_attribute = option(&args.record_title_attribute);

    // Spanned at the arguments, so that an error points at the model or policy the user wrote. A
    // struct that isn't a `#[model]` fails the first check. The model is then named `ResourceModel`
    // through the type its create returns, which stays unknown for such a struct rather than
    // becoming a type whose every use is another error. Records only pass through functions whose
    // signatures name `ResourceModel`, which keeps them unknown too.
    let is_model = quote_spanned!(model.span()=>
        const _: fn() = || {
            fn is_model<T: ::laravel::model::Model>() {}
            is_model::<#model>();
        };
    );
    let record = quote_spanned!(model.span()=>
        type ResourceModel = <
            <<#model as ::laravel::model::Model>::Create as ::core::future::IntoFuture>::Output as CreateOutput
        >::Model;
    );
    let [view_any, create_ability, update_ability, delete_ability] =
        ["view_any", "create", "update", "delete"].map(|method| {
            let method = format_ident!("{method}", span = policy.span());
            quote_spanned!(policy.span()=> #policy::#method)
        });

    Ok(quote! {
        #block

        pub struct #resource {
            form: ::halogen::form::Form<#model>,
            table: ::halogen::table::Table<#model>,
            labels: ::halogen::Labels,
            index_attributes: ::std::vec::Vec<::std::string::String>,
            edit_attributes: ::std::vec::Vec<::std::string::String>,
        }

        impl ::core::default::Default for #resource {
            fn default() -> Self {
                Self::new()
            }
        }

        #is_model

        const _: () = {
            use ::halogen::json::{Map, Value};

            trait CreateOutput {
                type Model;
            }

            impl<T> CreateOutput for ::laravel::Result<T> {
                type Model = T;
            }

            #record

            type RouteKey = <ResourceModel as ::laravel::routing::RouteModel>::Key;

            impl #resource {
                /// Builds the form and table. Panics when a form field's column isn't written as
                /// `Model::field`, because the resource couldn't save it, when a unique field's
                /// column can't be looked up, when a create could leave a required column
                /// without a value (see `Form::check`), and when a cursor-paginated table can be
                /// sorted by a nullable column, which a cursor can't hold.
                pub fn new() -> Self {
                    let form = Self::form(::halogen::form::Form::new());
                    let columns: &[&str] = &[#(::laravel::model::Column::name(&ResourceModel::#columns)),*];
                    for field in form.fields() {
                        ::core::assert!(
                            columns.contains(&field.name()),
                            "{} can't save the form field `{}`: write its column as `{}::{}` in `form()`",
                            ::core::stringify!(#resource),
                            field.name(),
                            ::core::stringify!(#model_name),
                            field.name(),
                        );
                        ::core::assert!(
                            !field.is_unique() || unique_rule(field.name()).is_some(),
                            "{} can't check that `{}` is unique: `Rule::unique` can't look up its column's type",
                            ::core::stringify!(#resource),
                            field.name(),
                        );
                    }
                    if let ::core::result::Result::Err(error) = form.check(&required()) {
                        ::core::panic!("{}: {error}", ::core::stringify!(#resource));
                    }
                    let table = Self::table(::halogen::table::Table::new());
                    if table.pagination_mode() == ::halogen::table::PaginationMode::Cursor {
                        for column in table.sortable_columns() {
                            ::core::assert!(
                                !is_nullable(column),
                                "{} can't sort by `{column}`: a cursor-paginated table can't sort by a column that \
                                 holds NULL. Remove `sortable()` or `cursor_paginate()`",
                                ::core::stringify!(#resource),
                            );
                        }
                    }
                    let mut resource = Self {
                        form,
                        table,
                        labels: #labels,
                        index_attributes: ::std::vec::Vec::new(),
                        edit_attributes: ::std::vec::Vec::new(),
                    };
                    let schema = ::halogen::Resource::<#user>::schema(&resource);
                    resource.index_attributes = ::halogen::index_attributes(&schema);
                    resource.edit_attributes = ::halogen::edit_attributes(&schema);
                    resource
                }
            }

            // The policy checks return a named type, so that a missing policy method is one error
            // rather than one more for each use of its result.

            /// Runs a policy method that takes no record, such as `create`.
            fn check<'a, A: ::laravel::auth::Ability<#user, (), M> + 'a, M: 'a>(
                ability: A,
                user: &'a #user,
            ) -> ::halogen::BoxFuture<'a, ::laravel::auth::Access> {
                ::std::boxed::Box::pin(ability.check(::core::option::Option::Some(user), ()))
            }

            /// Runs a policy method that takes the record, such as `update`.
            fn check_record<'a, A: ::laravel::auth::Ability<#user, &'a ResourceModel, M> + 'a, M: 'a>(
                ability: A,
                user: &'a #user,
                record: &'a ResourceModel,
            ) -> ::halogen::BoxFuture<'a, ::laravel::auth::Access> {
                ::std::boxed::Box::pin(ability.check(::core::option::Option::Some(user), record))
            }

            /// Decodes a field's input into the column's type, which the column tells, so that the
            /// macro never writes a type.
            fn take<T: ::halogen::form::FormValue>(
                form: &mut ::halogen::form::FormInput,
                column: ::laravel::model::Column<ResourceModel, T>,
            ) -> ::core::option::Option<T::Input> {
                form.take::<T>(column.name())
            }

            /// The records that a table's search and filters match.
            fn filtered(
                table: &::halogen::table::Table<ResourceModel>,
                query: &::halogen::TableQuery,
            ) -> ::laravel::db::Builder<ResourceModel> {
                let mut builder = ResourceModel::query();
                let searchable = table.searchable_columns();
                if let (::core::option::Option::Some(term), false) = (&query.search, searchable.is_empty()) {
                    builder = builder.filter(::laravel::db::any(
                        searchable.into_iter().map(|name| column(name).contains(term)),
                    ));
                }
                for condition in table.constraints(&query.filters).into_iter().filter_map(condition) {
                    builder = builder.filter(condition);
                }
                builder
            }

            /// The page of records that a table's search, filters, sort and page select. A page
            /// past the last one, which a bulk delete can leave behind, shows the last page.
            async fn paginate(
                table: &::halogen::table::Table<ResourceModel>,
                query: ::halogen::TableQuery,
                user: &#user,
                attributes: &[::std::string::String],
            ) -> ::laravel::Result<::halogen::IndexRecords> {
                let mut builder = filtered(table, &query);
                let sortable = table.sortable_columns();
                let key = <ResourceModel as ::laravel::model::Model>::META.key.name();
                let sort = query
                    .sort
                    .as_deref()
                    .filter(|sort| sortable.contains(sort))
                    .unwrap_or(key);
                let direction = if query.descending {
                    ::laravel::db::Direction::Desc
                } else {
                    ::laravel::db::Direction::Asc
                };
                // The key breaks ties, so that every record has one place in the order and pages
                // neither repeat nor skip records that sort alike.
                builder = builder.order_by(column(sort).order(direction));
                if sort != key {
                    builder = builder.order_by(column(key).order(direction));
                }
                let per_page = table.per_page(query.per_page);
                // The framework serializes the paginator, around the projected records.
                match table.pagination_mode() {
                    ::halogen::table::PaginationMode::Default => {
                        let mut page = numbered_page(&builder, per_page, query.page).await?;
                        if page.current_page() > page.last_page() {
                            page = numbered_page(&builder, per_page, ::core::option::Option::Some(page.last_page())).await?;
                        }
                        let (rows, can) = rows(user, page.items(), attributes).await?;
                        let mut rows = rows.into_iter();
                        ::core::result::Result::Ok(::halogen::IndexRecords {
                            records: ::halogen::json::to_value(page.map(|_| rows.next()))?,
                            can,
                        })
                    }
                    ::halogen::table::PaginationMode::Cursor => {
                        let page = cursor_page(builder, per_page).await?;
                        let (rows, can) = rows(user, page.items(), attributes).await?;
                        let mut rows = rows.into_iter();
                        ::core::result::Result::Ok(::halogen::IndexRecords {
                            records: ::halogen::json::to_value(page.map(|_| rows.next()))?,
                            can,
                        })
                    }
                }
            }

            async fn numbered_page(
                builder: &::laravel::db::Builder<ResourceModel>,
                per_page: u64,
                page: ::core::option::Option<u64>,
            ) -> ::laravel::Result<::laravel::pagination::Paginator<ResourceModel>> {
                builder.paginate(per_page).page(page).await
            }

            async fn cursor_page(
                builder: ::laravel::db::Builder<ResourceModel>,
                per_page: u64,
            ) -> ::laravel::Result<::laravel::pagination::CursorPaginator<ResourceModel>> {
                builder.cursor_paginate(per_page).await
            }

            /// The records of a page, projected to `attributes`, and what the user may do to each,
            /// by route key.
            async fn rows(
                user: &#user,
                records: &[ResourceModel],
                attributes: &[::std::string::String],
            ) -> ::laravel::Result<(
                ::std::vec::Vec<Value>,
                ::std::collections::BTreeMap<::std::string::String, ::halogen::Abilities>,
            )> {
                let route_key = <ResourceModel as ::laravel::model::Model>::META.route_key;
                let mut rows = ::std::vec::Vec::with_capacity(records.len());
                let mut can = ::std::collections::BTreeMap::new();
                for record in records {
                    let row = projected(record, attributes)?;
                    let key = ::halogen::table::option_text(&row[route_key]).ok_or_else(|| ::laravel::abort(500))?;
                    can.insert(key, abilities(user, record).await?);
                    rows.push(row);
                }
                ::core::result::Result::Ok((rows, can))
            }

            /// What the user may do to the record: `update` and `delete`, as the policy allows.
            async fn abilities(user: &#user, record: &ResourceModel) -> ::laravel::Result<::halogen::Abilities> {
                let mut can = ::std::vec::Vec::new();
                if check_record(#update_ability, user, record).await?.allowed() {
                    can.push("update");
                }
                if check_record(#delete_ability, user, record).await?.allowed() {
                    can.push("delete");
                }
                ::core::result::Result::Ok(can)
            }

            /// Inserts the record that a create's input describes, through the model's setters,
            /// which run its hooks and dispatch its events.
            async fn create_record(form: ::halogen::form::FormInput) -> ::laravel::Result<ResourceModel> {
                #create
                create.await
            }

            /// Writes an update's input to `record`, as `create_record` does.
            async fn update_record(
                record: &mut ResourceModel,
                form: ::halogen::form::FormInput,
            ) -> ::laravel::Result<()> {
                #update
                update.await?;
                ::core::result::Result::Ok(())
            }

            async fn delete_record(record: ResourceModel) -> ::laravel::Result<()> {
                record.delete().await
            }

            fn to_json(record: &ResourceModel) -> ::laravel::Result<Value> {
                ::core::result::Result::Ok(::halogen::json::to_value(record)?)
            }

            /// A column that the form or the table binds, read from the model's typed field. `None`
            /// for any other name.
            fn attribute(record: &ResourceModel, name: &str) -> ::core::option::Option<Value> #attribute

            /// The record as a page receives it: its attributes named `names`.
            fn projected(record: &ResourceModel, names: &[::std::string::String]) -> ::laravel::Result<Value> #projected

            /// The records' route keys, as URLs and the bulk delete name them.
            fn route_keys(
                records: ::std::vec::Vec<ResourceModel>,
            ) -> ::laravel::Result<::std::vec::Vec<::std::string::String>> {
                let route_key = <ResourceModel as ::laravel::model::Model>::META.route_key;
                let names = [::std::string::String::from(route_key)];
                records
                    .iter()
                    .map(|record| {
                        ::halogen::table::option_text(&projected(record, &names)?[route_key])
                            .ok_or_else(|| ::laravel::abort(500))
                    })
                    .collect()
            }

            /// The record that a URL names by its route key, which the schema advertises as
            /// `recordRouteKeyName`. A key that doesn't parse, or that no record has, is a `404`.
            async fn find(key: &str) -> ::laravel::Result<ResourceModel> {
                let key = ::halogen::parse_key::<RouteKey>(key)?;
                find_by_route_key(key).await?.ok_or_else(|| ::laravel::abort(404))
            }

            async fn find_by_route_key(key: RouteKey) -> ::laravel::Result<::core::option::Option<ResourceModel>> {
                <ResourceModel as ::laravel::routing::RouteModel>::find(key).await
            }

            /// The columns that a create must set.
            fn required() -> ::std::vec::Vec<&'static str> {
                <ResourceModel as ::laravel::model::Model>::META
                    .columns
                    .iter()
                    .filter(|column| column.required)
                    .map(|column| column.name)
                    .collect()
            }

            /// The record's key, which a `unique` rule ignores on edit.
            fn key_of(record: &ResourceModel) -> ::laravel::db::Value<'_> {
                let meta = <ResourceModel as ::laravel::model::Model>::META;
                let key = meta.key.name();
                let column = meta
                    .columns
                    .iter()
                    .find(|column| column.name == key)
                    .expect("a model's columns include its key");
                (column.value)(record)
            }

            // `Rule::unique` decodes the input as the column's type, which only some types allow.
            // A column of any other type gets no rule, and `new` rejects a unique field on it.
            struct Lookup<T>(::laravel::model::Column<ResourceModel, T>);

            trait Typed {
                fn rule(&self) -> ::core::option::Option<::laravel::validation::Unique>;
            }

            impl<T: ::halogen::json::DeserializeOwned + ::core::convert::Into<::laravel::db::Value<'static>>> Typed
                for Lookup<T>
            {
                fn rule(&self) -> ::core::option::Option<::laravel::validation::Unique> {
                    ::core::option::Option::Some(
                        <::laravel::validation::Rule as ::laravel::validation::DatabaseRules>::unique(self.0),
                    )
                }
            }

            trait Untyped {
                fn rule(&self) -> ::core::option::Option<::laravel::validation::Unique>;
            }

            impl<T> Untyped for &Lookup<T> {
                fn rule(&self) -> ::core::option::Option<::laravel::validation::Unique> {
                    ::core::option::Option::None
                }
            }

            // Whether a column's type is an `Option`, told apart the same way.
            struct Nullable<T>(::laravel::model::Column<ResourceModel, T>);

            trait IsOption {
                fn is_nullable(&self) -> bool;
            }

            impl<T> IsOption for Nullable<::core::option::Option<T>> {
                fn is_nullable(&self) -> bool {
                    true
                }
            }

            trait NotOption {
                fn is_nullable(&self) -> bool;
            }

            impl<T> NotOption for &Nullable<T> {
                fn is_nullable(&self) -> bool {
                    false
                }
            }

            /// Whether a table column can hold NULL.
            fn is_nullable(column: &str) -> bool {
                let _ = column;
                #(
                    if column == ::laravel::model::Column::name(&ResourceModel::#table_columns) {
                        return (&Nullable(ResourceModel::#table_columns)).is_nullable();
                    }
                )*
                false
            }

            /// The `unique` rule of a form column, on the model's table and connection.
            fn unique_rule(column: &str) -> ::core::option::Option<::laravel::validation::Unique> {
                let _ = column;
                #(
                    if column == ::laravel::model::Column::name(&ResourceModel::#columns) {
                        return (&Lookup(ResourceModel::#columns)).rule();
                    }
                )*
                ::core::option::Option::None
            }

            async fn validate(
                form: &::halogen::form::Form<ResourceModel>,
                operation: ::halogen::form::Operation,
                user: &#user,
                record: ::core::option::Option<&ResourceModel>,
                input: Map<String, Value>,
            ) -> ::laravel::Result<::halogen::form::FormInput> {
                let rules = #rules #(#exists)*;
                let unique = |column: &'static str| -> ::laravel::validation::Rule {
                    let rule = unique_rule(column).expect("`new` checks that every unique field has a rule");
                    match record {
                        ::core::option::Option::Some(record) => rule
                            .ignore(key_of(record))
                            .ignore_column(<ResourceModel as ::laravel::model::Model>::META.key.name())
                            .into(),
                        ::core::option::Option::None => rule.into(),
                    }
                };
                // An edit's conditions read the record's values for the fields its input leaves out.
                let stored = match record {
                    ::core::option::Option::Some(record) => match to_json(record)? {
                        Value::Object(stored) => ::core::option::Option::Some(stored),
                        _ => return ::core::result::Result::Err(::laravel::abort(500)),
                    },
                    ::core::option::Option::None => ::core::option::Option::None,
                };
                ::halogen::form::FormInput::validate(form, operation, input, stored.as_ref(), rules, &required(), unique)
                    .await
            }

            fn column(name: &str) -> ::laravel::db::Expr {
                ::laravel::db::col(::std::format!("{}.{name}", <ResourceModel as ::laravel::model::Model>::META.table))
            }

            fn condition(constraint: ::halogen::table::Constraint) -> ::core::option::Option<::laravel::db::Condition> {
                use ::halogen::table::Constraint;
                ::core::option::Option::Some(match constraint {
                    Constraint::IsNull(name) => column(name).is_null(),
                    Constraint::IsNotNull(name) => column(name).is_not_null(),
                    Constraint::Equals(name, Value::Bool(value)) => column(name).eq(value),
                    Constraint::Equals(name, Value::String(value)) => column(name).eq(value),
                    Constraint::Equals(name, Value::Number(value)) => column(name).eq(value.as_i64()?),
                    Constraint::Equals(..) => return ::core::option::Option::None,
                })
            }

            impl ::halogen::Resource<#user> for #resource {
                fn slug(&self) -> &str {
                    &self.labels.slug
                }

                fn schema(&self) -> ::halogen::schema::Resource {
                    ::halogen::schema::Resource {
                        v: ::halogen::schema::Version,
                        slug: self.labels.slug.clone(),
                        model_label: self.labels.model_label.clone(),
                        plural_model_label: self.labels.plural_model_label.clone(),
                        navigation_label: self.labels.navigation_label.clone(),
                        navigation_icon: #navigation_icon,
                        record_route_key_name: <ResourceModel as ::laravel::model::Model>::META.route_key.into(),
                        record_title_attribute: #record_title_attribute,
                        form: self.form.to_schema(),
                        table: self.table.to_schema(),
                    }
                }

                fn model(&self) -> ::core::any::TypeId {
                    ::core::any::TypeId::of::<ResourceModel>()
                }

                fn relationships(&self) -> ::std::vec::Vec<(&'static str, ::core::any::TypeId)> {
                    ::std::vec![#(#relationship_types),*]
                }

                fn relationship_options<'a>(
                    &'a self,
                    field: &'a str,
                    search: ::core::option::Option<&'a str>,
                ) -> ::halogen::BoxFuture<'a, ::std::vec::Vec<::halogen::schema::SelectOption>> {
                    ::std::boxed::Box::pin(async move {
                        let _ = (field, search);
                        #(#field_relationship_options)*
                        ::core::result::Result::Ok(::std::vec::Vec::new())
                    })
                }

                fn relationship_option<'a>(
                    &'a self,
                    field: &'a str,
                    value: &'a Value,
                ) -> ::halogen::BoxFuture<'a, ::core::option::Option<::halogen::schema::SelectOption>> {
                    ::std::boxed::Box::pin(async move {
                        let _ = (field, value);
                        #(#relationship_option)*
                        ::core::result::Result::Ok(::core::option::Option::None)
                    })
                }

                fn can_view_any<'a>(&'a self, user: &'a #user) -> ::halogen::BoxFuture<'a, bool> {
                    ::std::boxed::Box::pin(async move {
                        ::core::result::Result::Ok(check(#view_any, user).await?.allowed())
                    })
                }

                fn can_create<'a>(&'a self, user: &'a #user) -> ::halogen::BoxFuture<'a, bool> {
                    ::std::boxed::Box::pin(async move {
                        ::core::result::Result::Ok(
                            check(#create_ability, user).await?.allowed(),
                        )
                    })
                }

                fn index<'a>(
                    &'a self,
                    user: &'a #user,
                    query: ::halogen::TableQuery,
                ) -> ::halogen::BoxFuture<'a, ::halogen::IndexRecords> {
                    ::std::boxed::Box::pin(async move {
                        check(#view_any, user).await?.authorize()?;
                        paginate(&self.table, query, user, &self.index_attributes).await
                    })
                }

                fn index_schema<'a>(
                    &'a self,
                    related: &'a [&'a str],
                ) -> ::halogen::BoxFuture<'a, ::halogen::schema::Resource> {
                    ::std::boxed::Box::pin(async move {
                        let _ = related;
                        #[allow(unused_mut)]
                        let mut schema = ::halogen::Resource::<#user>::schema(self);
                        #(#filter_relationship_options)*
                        ::core::result::Result::Ok(schema)
                    })
                }

                fn matching_keys<'a>(
                    &'a self,
                    user: &'a #user,
                    query: ::halogen::TableQuery,
                    limit: u64,
                ) -> ::halogen::BoxFuture<'a, ::std::vec::Vec<::std::string::String>> {
                    ::std::boxed::Box::pin(async move {
                        check(#view_any, user).await?.authorize()?;
                        let meta = <ResourceModel as ::laravel::model::Model>::META;
                        let records = filtered(&self.table, &query)
                            .order_by(column(meta.key.name()).order(::laravel::db::Direction::Asc))
                            .limit(limit)
                            .get()
                            .await?;
                        route_keys(records)
                    })
                }

                fn show<'a>(&'a self, user: &'a #user, key: &'a str) -> ::halogen::BoxFuture<'a, ::halogen::EditRecord> {
                    ::std::boxed::Box::pin(async move {
                        let record = find(key).await?;
                        check_record(#update_ability, user, &record).await?.authorize()?;
                        ::core::result::Result::Ok(::halogen::EditRecord {
                            record: projected(&record, &self.edit_attributes)?,
                            can: abilities(user, &record).await?,
                        })
                    })
                }

                fn store<'a>(
                    &'a self,
                    user: &'a #user,
                    input: Map<String, Value>,
                ) -> ::halogen::BoxFuture<'a, Value> {
                    ::std::boxed::Box::pin(async move {
                        check(#create_ability, user).await?.authorize()?;
                        let form = validate(
                            &self.form,
                            ::halogen::form::Operation::Create,
                            user,
                            ::core::option::Option::None,
                            input,
                        )
                        .await?;
                        to_json(&create_record(form).await?)
                    })
                }

                fn update<'a>(
                    &'a self,
                    user: &'a #user,
                    key: &'a str,
                    input: Map<String, Value>,
                ) -> ::halogen::BoxFuture<'a, Value> {
                    ::std::boxed::Box::pin(async move {
                        let mut record = find(key).await?;
                        check_record(#update_ability, user, &record).await?.authorize()?;
                        let form = validate(
                            &self.form,
                            ::halogen::form::Operation::Edit,
                            user,
                            ::core::option::Option::Some(&record),
                            input,
                        )
                        .await?;
                        update_record(&mut record, form).await?;
                        to_json(&record)
                    })
                }

                fn destroy<'a>(&'a self, user: &'a #user, key: &'a str) -> ::halogen::BoxFuture<'a, ()> {
                    ::std::boxed::Box::pin(async move {
                        let record = find(key).await?;
                        check_record(#delete_ability, user, &record).await?.authorize()?;
                        delete_record(record).await
                    })
                }

                fn destroy_many<'a>(
                    &'a self,
                    user: &'a #user,
                    keys: &'a [String],
                ) -> ::halogen::BoxFuture<'a, u64> {
                    ::std::boxed::Box::pin(async move {
                        let mut deleted = 0;
                        for key in keys {
                            let ::core::result::Result::Ok(key) = ::halogen::parse_key::<RouteKey>(key) else {
                                continue;
                            };
                            let ::core::option::Option::Some(record) = find_by_route_key(key).await? else {
                                continue;
                            };
                            // A delete that fails, such as on a foreign key that restricts it, skips
                            // the record, so that the summary still tells what the others did.
                            if check_record(#delete_ability, user, &record).await?.allowed()
                                && delete_record(record).await.is_ok()
                            {
                                deleted += 1;
                            }
                        }
                        ::core::result::Result::Ok(deleted)
                    })
                }
            }
        };
    })
}

/// The typed write of a create or an update: one setter call per form column on the builder,
/// which is then named `kind`.
fn write(kind: TokenStream, builder: TokenStream, columns: &[syn::Ident]) -> TokenStream {
    let mutable = (!columns.is_empty()).then(|| quote!(mut));
    quote! {
        let #mutable form = form;
        let #mutable #kind = #builder;
        #(
            if let ::core::option::Option::Some(value) = take(&mut form, ResourceModel::#columns) {
                #kind = #kind.#columns(value);
            }
        )*
        form.finish()?;
    }
}

fn labels(args: &Args, model: &str) -> TokenStream {
    let overrides = [
        ("model_label", &args.model_label),
        ("plural_model_label", &args.plural_model_label),
        ("navigation_label", &args.navigation_label),
        ("slug", &args.slug),
    ]
    .into_iter()
    .filter_map(|(method, value)| {
        let method = format_ident!("{method}");
        value.as_ref().map(|value| quote!(.#method(#value)))
    });
    quote!(::halogen::Labels::new(#model) #(#overrides)*)
}

fn option(value: &Option<LitStr>) -> TokenStream {
    match value {
        Some(value) => quote!(::core::option::Option::Some(::std::string::String::from(#value))),
        None => quote!(::core::option::Option::None),
    }
}
