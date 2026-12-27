use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::Ident;

use crate::args::Args;

pub(super) struct TenancyCode {
    pub(super) items: TokenStream,
    pub(super) boot: TokenStream,
    /// Whether the resource's pages require a subscribed tenant, or `None` to follow the panel.
    pub(super) requires_subscription: TokenStream,
    pub(super) scoped_query: TokenStream,
}

pub(super) fn tenancy(args: &Args, resource: &Ident, user: &syn::Path, lists_itself: bool) -> TenancyCode {
    let model = &args.model;
    let requires_subscription = match args.tenancy.requires_tenant_subscription {
        Some(required) => quote!(::core::option::Option::Some(#required)),
        None => quote!(::core::option::Option::None),
    };
    let (Some(tenant), Some(path)) = (&args.tenancy.tenant, &args.tenancy.ownership) else {
        let ownership = if args.tenancy.without_tenant_scope {
            quote!(::halogen::tenancy::TenantOwnership::Shared)
        } else {
            quote!(::halogen::tenancy::TenantOwnership::Undeclared)
        };
        let scoped_query = lists_itself.then(|| {
            quote! {
                /// The records that `user` reaches through the resource, as its list starts from them:
                /// its `query`, outside the trash, for a navigation badge's count or a widget's query.
                pub fn scoped_query(user: &#user) -> ::laravel::Result<::laravel::db::Builder<#model>> {
                    ::core::result::Result::Ok(untrashed(narrow(ResourceModel::query(), ::core::option::Option::Some(user))))
                }
            }
        });
        let unique = if args.tenancy.without_tenant_scope {
            quote! {
                #[allow(dead_code)]
                fn tenant_unique(rule: ::laravel::validation::Unique) -> ::laravel::validation::Unique {
                    rule
                }
            }
        } else {
            quote! {
                /// A `unique` rule of a relation manager kept to the request's tenant's records, as the
                /// resource that owns the model keeps its own.
                #[allow(dead_code)]
                fn tenant_unique(rule: ::laravel::validation::Unique) -> ::laravel::validation::Unique {
                    let owner = ::halogen::macro_support::owner_of::<
                        ResourceModel,
                        ::laravel::db::Condition,
                        ::laravel::model::CreateBuilder<ResourceModel>,
                    >(::core::option::Option::None);
                    match owner.and_then(|owner| (owner.condition)()) {
                        ::core::option::Option::Some(condition) => rule.filter(condition),
                        ::core::option::Option::None => rule,
                    }
                }
            }
        };
        return TenancyCode {
            items: quote! {
                /// The records of every tenant: a resource that no tenant owns reaches what its `query` does.
                #[allow(dead_code)]
                fn tenant_scope(query: ::laravel::db::Builder<ResourceModel>) -> ::laravel::db::Builder<ResourceModel> {
                    query
                }

                /// A create as it is, unless a tenant-owned resource owns the model for the request's
                /// tenant, as a relation manager's or a shared resource's create of a tenant's record:
                /// the owner writes the tenant in.
                fn tenant_fill(
                    create: <ResourceModel as ::laravel::model::Model>::Create,
                ) -> ::laravel::Result<<ResourceModel as ::laravel::model::Model>::Create> {
                    match ::halogen::macro_support::owner_of::<
                        ResourceModel,
                        ::laravel::db::Condition,
                        ::laravel::model::CreateBuilder<ResourceModel>,
                    >(::core::option::Option::None)
                    {
                        ::core::option::Option::Some(owner) => ::core::result::Result::Ok(::core::convert::From::from(
                            (owner.fill)(::core::convert::Into::into(create))?,
                        )),
                        ::core::option::Option::None => ::core::result::Result::Ok(create),
                    }
                }

                #[allow(dead_code)]
                fn tenant_data(
                    data: ::halogen::form::FormData<ResourceModel>,
                ) -> ::laravel::Result<::halogen::form::FormData<ResourceModel>> {
                    ::core::result::Result::Ok(data)
                }

                /// Links a created record to the request's tenant when the model's owner holds its
                /// tenants in a join table. A `replaced` create may have linked it already.
                async fn tenant_created(record: &ResourceModel, replaced: bool) -> ::laravel::Result<()> {
                    if let ::core::option::Option::Some(owner) = ::halogen::macro_support::owner_of::<
                        ResourceModel,
                        ::laravel::db::Condition,
                        ::laravel::model::CreateBuilder<ResourceModel>,
                    >(::core::option::Option::None)
                    {
                        (owner.attach)(record, replaced).await?;
                    }
                    ::core::result::Result::Ok(())
                }

                async fn tenant_saved(record: &ResourceModel) -> ::laravel::Result<()> {
                    let _ = record;
                    ::core::result::Result::Ok(())
                }

                #unique

                #[allow(dead_code)]
                fn tenant_ownership() -> ::halogen::tenancy::TenantOwnership {
                    #ownership
                }

                fn tenant_reach() -> ::core::option::Option<fn() -> ::laravel::db::Condition> {
                    ::core::option::Option::None
                }
            },
            boot: TokenStream::new(),
            requires_subscription,
            scoped_query: scoped_query.unwrap_or_default(),
        };
    };
    let relation = path.to_string();
    let owner = quote_spanned!(path.span()=> ResourceModel::#path);
    // The trait picks the ownership by what the path is, as its marker type infers: a column of the
    // tenant's key, a relation to a parent, or a relation to the tenants through a join table.
    let owner_trait = quote_spanned!(path.span()=>
        #[diagnostic::on_unimplemented(
            message = "`{Self}` can't hold the tenant of a record",
            label = "expected a column of the tenant's key, a `#[belongs_to]` relation or a `#[belongs_to_many]` relation to the tenants",
            note = "a column holds a record's tenant when its type is the tenant's key, never an `Option`, so that every record has one",
            note = "a `#[belongs_to_many]` relation holds them when it relates the tenants' model, with a join table of no columns of its own"
        )]
        trait TenantOwner<Marker>: ::core::marker::Copy {
            fn owned_by(self, relation: &'static str) -> ::halogen::tenancy::Ownership;

            fn condition(self, key: TenantKey) -> ::core::option::Option<::laravel::db::Condition>;

            fn fill(
                self,
                create: ::laravel::model::CreateBuilder<ResourceModel>,
                key: TenantKey,
            ) -> ::laravel::model::CreateBuilder<ResourceModel>;

            fn fill_data(
                self,
                data: ::halogen::form::FormData<ResourceModel>,
                key: TenantKey,
            ) -> ::laravel::Result<::halogen::form::FormData<ResourceModel>>;

            fn attach<'a>(self, record: &'a ResourceModel, key: TenantKey, replaced: bool) -> ::halogen::macro_support::BoxFuture<'a, ()>;
        }
    );
    let items = quote! {
        type TenantModel = #tenant;
        type TenantKey = <TenantModel as ::halogen::macro_support::HasKey>::Key;

        #owner_trait

        struct ByColumn;
        struct ByParent<R>(::core::marker::PhantomData<fn() -> R>);
        struct ByPivot;

        impl TenantOwner<ByColumn> for ::laravel::model::Column<ResourceModel, TenantKey> {
            fn owned_by(self, relation: &'static str) -> ::halogen::tenancy::Ownership {
                let _ = relation;
                ::halogen::tenancy::Ownership::Column(::laravel::model::Column::name(&self))
            }

            fn condition(self, key: TenantKey) -> ::core::option::Option<::laravel::db::Condition> {
                ::core::option::Option::Some(self.eq(key))
            }

            fn fill(
                self,
                create: ::laravel::model::CreateBuilder<ResourceModel>,
                key: TenantKey,
            ) -> ::laravel::model::CreateBuilder<ResourceModel> {
                create.set(self, key)
            }

            fn fill_data(
                self,
                data: ::halogen::form::FormData<ResourceModel>,
                key: TenantKey,
            ) -> ::laravel::Result<::halogen::form::FormData<ResourceModel>> {
                let mut values = ::halogen::macro_support::form_values(data);
                values.insert(
                    ::std::string::String::from(::laravel::model::Column::name(&self)),
                    ::halogen::json::to_value(key)?,
                );
                ::core::result::Result::Ok(::halogen::macro_support::form_data(values))
            }

            fn attach<'a>(self, record: &'a ResourceModel, key: TenantKey, replaced: bool) -> ::halogen::macro_support::BoxFuture<'a, ()> {
                let _ = (record, key, replaced);
                ::std::boxed::Box::pin(async { ::core::result::Result::Ok(()) })
            }
        }

        impl<F, R> TenantOwner<ByParent<R>> for F
        where
            F: Fn(&ResourceModel) -> ::laravel::db::Builder<R> + ::core::marker::Copy + Send + Sync + 'static,
            R: ::laravel::model::Model + 'static,
        {
            fn owned_by(self, relation: &'static str) -> ::halogen::tenancy::Ownership {
                ::halogen::tenancy::Ownership::Parent {
                    relation,
                    model: ::core::any::TypeId::of::<R>(),
                    model_name: <R as ::laravel::model::Model>::META.name,
                }
            }

            /// The parent's own condition, which its tenant-owned resource registered.
            fn condition(self, key: TenantKey) -> ::core::option::Option<::laravel::db::Condition> {
                let _ = key;
                let parent = ::halogen::macro_support::owner_of::<
                    R,
                    ::laravel::db::Condition,
                    ::laravel::model::CreateBuilder<R>,
                >(::core::option::Option::Some(::core::any::type_name::<TenantModel>()))?;
                (parent.condition)().map(|condition| ::laravel::model::Relation::exists_where(self, condition))
            }

            fn fill(
                self,
                create: ::laravel::model::CreateBuilder<ResourceModel>,
                key: TenantKey,
            ) -> ::laravel::model::CreateBuilder<ResourceModel> {
                let _ = key;
                create
            }

            fn fill_data(
                self,
                data: ::halogen::form::FormData<ResourceModel>,
                key: TenantKey,
            ) -> ::laravel::Result<::halogen::form::FormData<ResourceModel>> {
                let _ = key;
                ::core::result::Result::Ok(data)
            }

            fn attach<'a>(self, record: &'a ResourceModel, key: TenantKey, replaced: bool) -> ::halogen::macro_support::BoxFuture<'a, ()> {
                let _ = (record, key, replaced);
                ::std::boxed::Box::pin(async { ::core::result::Result::Ok(()) })
            }
        }

        impl<F> TenantOwner<ByPivot> for F
        where
            F: Fn(&ResourceModel) -> ::laravel::model::ManyToMany<ResourceModel, TenantModel>
                + ::core::marker::Copy
                + Send
                + Sync
                + 'static,
        {
            fn owned_by(self, relation: &'static str) -> ::halogen::tenancy::Ownership {
                ::halogen::tenancy::Ownership::Pivot(relation)
            }

            fn condition(self, key: TenantKey) -> ::core::option::Option<::laravel::db::Condition> {
                ::core::option::Option::Some(::laravel::model::Relation::exists_where(
                    self,
                    <TenantModel as ::laravel::model::Model>::META.key.eq(key),
                ))
            }

            fn fill(
                self,
                create: ::laravel::model::CreateBuilder<ResourceModel>,
                key: TenantKey,
            ) -> ::laravel::model::CreateBuilder<ResourceModel> {
                let _ = key;
                create
            }

            fn fill_data(
                self,
                data: ::halogen::form::FormData<ResourceModel>,
                key: TenantKey,
            ) -> ::laravel::Result<::halogen::form::FormData<ResourceModel>> {
                let _ = key;
                ::core::result::Result::Ok(data)
            }

            fn attach<'a>(self, record: &'a ResourceModel, key: TenantKey, replaced: bool) -> ::halogen::macro_support::BoxFuture<'a, ()> {
                ::std::boxed::Box::pin(async move {
                    if replaced {
                        self(record).attach_missing(::std::vec![key]).await?;
                        return ::core::result::Result::Ok(());
                    }
                    self(record).attach(::std::vec![key]).await
                })
            }
        }

        fn tenant_owned_by() -> ::halogen::tenancy::Ownership {
            TenantOwner::owned_by(#owner, #relation)
        }

        fn tenant_ownership() -> ::halogen::tenancy::TenantOwnership {
            ::halogen::tenancy::TenantOwnership::Owned {
                tenant: ::halogen::macro_support::TenantType::of::<TenantModel>(),
                by: tenant_owned_by(),
            }
        }

        /// The condition of the request's tenant's records, or none when no tenant was identified.
        fn tenant_condition() -> ::core::option::Option<::laravel::db::Condition> {
            let key = ::halogen::tenancy::key::<TenantModel>().ok()?;
            TenantOwner::condition(#owner, key)
        }

        /// The condition of the records that a list of the tenants' shared records counts: the request's tenant's, and
        /// none when no tenant was identified.
        fn tenant_reach() -> ::core::option::Option<fn() -> ::laravel::db::Condition> {
            ::core::option::Option::Some(|| {
                tenant_condition().unwrap_or_else(::halogen::macro_support::no_record::<ResourceModel>)
            })
        }

        /// `query`, kept to the request's tenant's records, before the resource's `query` hook. It
        /// reaches nothing when no tenant was identified.
        fn tenant_scope(query: ::laravel::db::Builder<ResourceModel>) -> ::laravel::db::Builder<ResourceModel> {
            match tenant_condition() {
                ::core::option::Option::Some(condition) => query.filter(condition),
                ::core::option::Option::None => ::halogen::reaches_nothing(query),
            }
        }

        fn tenant_fill_builder(
            create: ::laravel::model::CreateBuilder<ResourceModel>,
        ) -> ::laravel::Result<::laravel::model::CreateBuilder<ResourceModel>> {
            let key = ::halogen::tenancy::key::<TenantModel>()?;
            ::core::result::Result::Ok(TenantOwner::fill(#owner, create, key))
        }

        /// A create with the request's tenant written in, whatever the input says.
        fn tenant_fill(
            create: <ResourceModel as ::laravel::model::Model>::Create,
        ) -> ::laravel::Result<<ResourceModel as ::laravel::model::Model>::Create> {
            ::core::result::Result::Ok(::core::convert::From::from(tenant_fill_builder(
                ::core::convert::Into::into(create),
            )?))
        }

        /// The data of a replaced create with the request's tenant in its ownership column.
        #[allow(dead_code)]
        fn tenant_data(
            data: ::halogen::form::FormData<ResourceModel>,
        ) -> ::laravel::Result<::halogen::form::FormData<ResourceModel>> {
            let key = ::halogen::tenancy::key::<TenantModel>()?;
            TenantOwner::fill_data(#owner, data, key)
        }

        fn tenant_attach(record: &ResourceModel, replaced: bool) -> ::halogen::macro_support::BoxFuture<'_, ()> {
            ::std::boxed::Box::pin(async move {
                let key = ::halogen::tenancy::key::<TenantModel>()?;
                TenantOwner::attach(#owner, record, key, replaced).await
            })
        }

        /// Links a created record to the request's tenant through a join table, unless a `replaced`
        /// create did, then checks that the tenant owns it.
        async fn tenant_created(record: &ResourceModel, replaced: bool) -> ::laravel::Result<()> {
            tenant_attach(record, replaced).await?;
            tenant_saved(record).await
        }

        /// Checks that the request's tenant owns the saved record, as a parent that another tenant
        /// owns, or a replaced write that left the tenant out, would not: the save fails, and its
        /// transaction rolls it back.
        async fn tenant_saved(record: &ResourceModel) -> ::laravel::Result<()> {
            let condition = tenant_condition().ok_or_else(|| ::laravel::abort(404))?;
            let owned = ResourceModel::query()
                .filter(condition)
                .filter(model_facts().key_column().eq(key_of(record)))
                .exists()
                .await?;
            if owned {
                ::core::result::Result::Ok(())
            } else {
                ::core::result::Result::Err(::laravel::abort(403))
            }
        }

        /// A `unique` rule kept to the request's tenant's records, so that two tenants may each have
        /// the value and one tenant never learns what another stores.
        #[allow(dead_code)]
        fn tenant_unique(rule: ::laravel::validation::Unique) -> ::laravel::validation::Unique {
            match tenant_condition() {
                ::core::option::Option::Some(condition) => rule.filter(condition),
                ::core::option::Option::None => rule,
            }
        }
    };
    let boot = quote! {
        if let ::core::option::Option::Some(problem) = ::halogen::macro_support::register_owner::<
            ResourceModel,
            TenantModel,
            ::laravel::db::Condition,
            ::laravel::model::CreateBuilder<ResourceModel>,
        >(
            ::core::stringify!(#resource),
            tenant_owned_by(),
            ::halogen::macro_support::ModelOwner {
                condition: tenant_condition,
                fill: tenant_fill_builder,
                attach: tenant_attach,
            },
        ) {
            problems.push(problem);
        }
        // What holds the tenant, which no field, column or filter may write or filter: the column
        // and the relations whose key it is, or the join table's relation; for a parent, its foreign
        // key, which the form may write.
        let owning: ::std::vec::Vec<&str> = match tenant_owned_by() {
            ::halogen::tenancy::Ownership::Column(column) => ::core::iter::once(column)
                .chain(
                    <ResourceModel as ::laravel::model::Model>::META
                        .columns
                        .iter()
                        .filter(|field| field.name == column)
                        .flat_map(|field| field.relations.iter().copied()),
                )
                .collect(),
            ::halogen::tenancy::Ownership::Parent { relation, .. } => <ResourceModel as ::laravel::model::Model>::META
                .columns
                .iter()
                .filter(|field| field.relations.contains(&relation))
                .map(|field| field.name)
                .collect(),
            ::halogen::tenancy::Ownership::Pivot(relation) => ::std::vec![relation],
        };
        problems.extend(::halogen::macro_support::tenant_problems(
            ::core::stringify!(#resource),
            tenant_ownership(),
            &owning,
            &form,
            &table,
            &lenses,
        ));
    };
    let scoped_query = lists_itself.then(|| {
        quote! {
            /// The records that `user` reaches through the resource, as its list starts from them: the
            /// request's tenant's, of its `query`, outside the trash, for a navigation badge's count or
            /// a widget's query.
            ///
            /// # Errors
            ///
            /// Fails when no tenant was identified, outside a request of the panel's tenant or a job
            /// that it dispatched.
            pub fn scoped_query(user: &#user) -> ::laravel::Result<::laravel::db::Builder<#model>> {
                ::halogen::tenancy::key::<TenantModel>()?;
                ::core::result::Result::Ok(untrashed(narrow(ResourceModel::query(), ::core::option::Option::Some(user))))
            }
        }
    });
    TenancyCode {
        items,
        boot,
        requires_subscription,
        scoped_query: scoped_query.unwrap_or_default(),
    }
}
