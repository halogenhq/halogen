use proc_macro2::TokenStream;
use quote::{format_ident, quote, quote_spanned};
use syn::spanned::Spanned;
use syn::{ImplItem, ItemImpl, LitStr, Type};

use crate::args::Args;
use crate::columns::form_columns;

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
        model, policy, user, ..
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
    required("table", "Table")?;
    let rules = function("rules").map(|rules| {
        let name = &rules.sig.ident;
        quote!(#resource::#name(record))
    });

    let columns = form_columns(model, form);
    let create = write("create", quote!(ResourceModel::create()), &columns);
    let update = write("update", quote!(record.update()), &columns);
    let rules = rules.unwrap_or_else(|| {
        quote!({
            let _ = record;
            ::laravel::validation::Rules::new()
        })
    });

    let labels = labels(&args, &model_name.to_string());
    let navigation_icon = option(&args.navigation_icon);
    let record_title_attribute = option(&args.record_title_attribute);

    // Spanned at the arguments, so that an error points at the model or policy the user wrote.
    // The model is named `ResourceModel` below, through the type its create returns. `Model` has no
    // blanket impl, so for a struct that isn't a `#[model]` the alias stays unknown, rather than
    // becoming a type whose every use is another error.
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
        }

        impl #resource {
            /// Builds the form and table. Panics when a form field's column isn't written as
            /// `Model::field`, because the resource couldn't save it, and when a create could leave
            /// a column without a value (see `Form::check`).
            pub fn new() -> Self {
                let form = Self::form(::halogen::form::Form::new());
                let columns: &[&str] = &[#(::laravel::model::Column::name(&#model::#columns)),*];
                for field in form.fields() {
                    ::core::assert!(
                        columns.contains(&field.name()),
                        "{} can't save the form field `{}`: write its column as `{}::{}` in `form()`",
                        ::core::stringify!(#resource),
                        field.name(),
                        ::core::stringify!(#model_name),
                        field.name(),
                    );
                }
                if let ::core::result::Result::Err(error) = form.check() {
                    ::core::panic!("{}: {error}", ::core::stringify!(#resource));
                }
                Self {
                    form,
                    table: Self::table(::halogen::table::Table::new()),
                    labels: #labels,
                }
            }
        }

        impl ::core::default::Default for #resource {
            fn default() -> Self {
                Self::new()
            }
        }

        const _: () = {
            use ::halogen::json::{Map, Value};

            trait CreateOutput {
                type Model;
            }

            impl<T> CreateOutput for ::laravel::Result<T> {
                type Model = T;
            }

            #record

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

            async fn find(key: &str) -> ::laravel::Result<ResourceModel> {
                ResourceModel::find_or_fail(::halogen::parse_key::<<ResourceModel as ::laravel::model::Model>::Key>(key)?).await
            }

            async fn validate(
                form: &::halogen::form::Form<ResourceModel>,
                operation: ::halogen::form::Operation,
                record: ::core::option::Option<&ResourceModel>,
                input: Map<String, Value>,
            ) -> ::laravel::Result<::halogen::form::FormInput> {
                let required: ::std::vec::Vec<&str> = <ResourceModel as ::laravel::model::Model>::META
                    .columns
                    .iter()
                    .filter(|column| column.required)
                    .map(|column| column.name)
                    .collect();
                let meta = <ResourceModel as ::laravel::model::Model>::META;
                let ignore = record.map(|record| meta.key.get(record).clone());
                let unique = |column: &'static str| {
                    <::laravel::validation::Rule as ::laravel::validation::DatabaseRules>::unique_in::<String>(
                        meta.table,
                        column,
                    )
                    .ignore(ignore.clone())
                    .ignore_column(meta.key.name())
                };
                ::halogen::form::FormInput::validate(form, operation, input, #rules, &required, unique).await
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
                ) -> ::halogen::BoxFuture<'a, Value> {
                    ::std::boxed::Box::pin(async move {
                        check(#view_any, user).await?.authorize()?;
                        let mut builder = ResourceModel::query();
                        let searchable = self.table.searchable_columns();
                        if let (::core::option::Option::Some(term), false) = (&query.search, searchable.is_empty()) {
                            builder = builder.filter(::laravel::db::any(
                                searchable.into_iter().map(|name| column(name).contains(term)),
                            ));
                        }
                        for condition in self.table.constraints(&query.filters).into_iter().filter_map(condition) {
                            builder = builder.filter(condition);
                        }
                        let sortable = self.table.sortable_columns();
                        let sort = query
                            .sort
                            .as_deref()
                            .filter(|sort| sortable.contains(sort))
                            .unwrap_or(<ResourceModel as ::laravel::model::Model>::META.key.name());
                        let direction = if query.descending {
                            ::laravel::db::Direction::Desc
                        } else {
                            ::laravel::db::Direction::Asc
                        };
                        let page = builder
                            .order_by(column(sort).order(direction))
                            .paginate(query.per_page.unwrap_or(15).clamp(1, 100))
                            .page(query.page)
                            .await?;
                        ::core::result::Result::Ok(::halogen::json::to_value(page)?)
                    })
                }

                fn show<'a>(&'a self, user: &'a #user, key: &'a str) -> ::halogen::BoxFuture<'a, Value> {
                    ::std::boxed::Box::pin(async move {
                        let record = find(key).await?;
                        check_record(#update_ability, user, &record).await?.authorize()?;
                        ::core::result::Result::Ok(::halogen::json::to_value(record)?)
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
                            ::core::option::Option::None,
                            input,
                        )
                        .await?;
                        #create
                        ::core::result::Result::Ok(::halogen::json::to_value(record)?)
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
                            ::core::option::Option::Some(&record),
                            input,
                        )
                        .await?;
                        #update
                        ::core::result::Result::Ok(::halogen::json::to_value(&record)?)
                    })
                }

                fn destroy<'a>(&'a self, user: &'a #user, key: &'a str) -> ::halogen::BoxFuture<'a, ()> {
                    ::std::boxed::Box::pin(async move {
                        let record = find(key).await?;
                        check_record(#delete_ability, user, &record).await?.authorize()?;
                        record.delete().await
                    })
                }

                fn destroy_many<'a>(
                    &'a self,
                    user: &'a #user,
                    keys: &'a [String],
                ) -> ::halogen::BoxFuture<'a, u64> {
                    ::std::boxed::Box::pin(async move {
                        let keys: ::std::vec::Vec<<ResourceModel as ::laravel::model::Model>::Key> =
                            keys.iter().filter_map(|key| ::halogen::parse_key(key).ok()).collect();
                        let mut deleted = 0;
                        if keys.is_empty() {
                            return ::core::result::Result::Ok(deleted);
                        }
                        for record in ResourceModel::find_many(keys).await? {
                            if check_record(#delete_ability, user, &record).await?.allowed() {
                                record.delete().await?;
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

/// The typed write of `store` or `update`: one setter call per form column, after which `record`
/// holds the written model. The setters run the model's hooks and dispatch its events.
fn write(kind: &str, builder: TokenStream, columns: &[syn::Ident]) -> TokenStream {
    let writer = format_ident!("{kind}");
    let mutable = (!columns.is_empty()).then(|| quote!(mut));
    let finish = match kind {
        "create" => quote!(let record = #writer.await?;),
        _ => quote!(#writer.await?;),
    };
    quote! {
        let #mutable form = form;
        let #mutable #writer = #builder;
        #(
            if let ::core::option::Option::Some(value) = take(&mut form, ResourceModel::#columns) {
                #writer = #writer.#columns(value);
            }
        )*
        form.finish()?;
        #finish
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
