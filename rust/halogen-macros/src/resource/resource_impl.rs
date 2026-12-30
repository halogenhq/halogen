use proc_macro2::TokenStream;
use quote::quote;

/// The typed resource's type, and what it answers apart for a resource and a relation manager.
pub(crate) struct TypedCode {
    /// The type, as its impl of `TypedResource` names it.
    pub name: TokenStream,
    /// The methods of `TypedResource` that it implements beside the shared ones.
    pub methods: TokenStream,
    pub scope: TokenStream,
    pub doctor: TokenStream,
}

pub(super) struct ResourceImpl<'a> {
    pub(super) user: &'a syn::Path,
    /// The value of the engine's field that holds a model that is one of the host's parameters.
    pub(super) model_marker: &'a Option<TokenStream>,
    pub(super) typed: &'a TypedCode,
    pub(super) navigation_badge: &'a TokenStream,
    pub(super) page_heading: &'a TokenStream,
    pub(super) capabilities: &'a TokenStream,
}

/// The `Resource` impl of `target`, which the declared resource that `declared` reaches answers. A resource that nests
/// and takes a plugin's additions gives the marker that its value holds after the declared resource.
pub(crate) fn delegated(
    target: &TokenStream,
    user: &syn::Path,
    declared: &TokenStream,
    nests: Option<&TokenStream>,
) -> TokenStream {
    let development = cfg!(feature = "dev-mcp").then(|| {
        quote! {
            fn development(&self) -> ::core::option::Option<&dyn ::halogen::macro_support::ResourceDevelopment<#user>> {
                ::halogen::macro_support::ResourceCapabilities::<#user>::development(#declared)
            }
        }
    });
    let moved = nests.map(|marker| {
        quote! {
            fn lens(
                &self,
                name: &str,
            ) -> ::core::option::Option<::std::sync::Arc<dyn ::halogen::Resource<#user>>> {
                self.0.lens(name)
            }

            fn nest(
                &self,
                parent: ::halogen::macro_support::ParentRecord,
            ) -> ::laravel::Result<::std::sync::Arc<dyn ::halogen::Resource<#user>>> {
                self.0.nested(parent)
            }

            fn add(
                &self,
                additions: ::halogen::ResourceAdditions<#user>,
            ) -> ::core::option::Option<::std::sync::Arc<dyn ::halogen::Resource<#user>>> {
                ::core::option::Option::Some(::std::sync::Arc::new(Self(self.0.add(additions)? #marker)))
            }
        }
    });
    quote! {
        impl ::halogen::Resource<#user> for #target {
            fn identity(&self) -> &dyn ::halogen::ResourceIdentity<#user> {
                ::halogen::Resource::<#user>::identity(#declared)
            }
        }

        impl ::halogen::macro_support::ResourceCapabilities<#user> for #target {
            fn navigation(&self) -> &dyn ::halogen::macro_support::ResourceNavigation<#user> {
                ::halogen::macro_support::ResourceCapabilities::<#user>::navigation(#declared)
            }

            fn schema(&self) -> &dyn ::halogen::macro_support::ResourceSchema<#user> {
                ::halogen::macro_support::ResourceCapabilities::<#user>::schema(#declared)
            }

            fn reads(&self) -> &dyn ::halogen::macro_support::ResourceReads<#user> {
                ::halogen::macro_support::ResourceCapabilities::<#user>::reads(#declared)
            }

            fn authorization(&self) -> &dyn ::halogen::macro_support::ResourceAuthorization<#user> {
                ::halogen::macro_support::ResourceCapabilities::<#user>::authorization(#declared)
            }

            fn actions(&self) -> &dyn ::halogen::macro_support::ResourceActions<#user> {
                ::halogen::macro_support::ResourceCapabilities::<#user>::actions(#declared)
            }

            fn writes(&self) -> ::core::option::Option<&dyn ::halogen::macro_support::ResourceWrites<#user>> {
                ::halogen::macro_support::ResourceCapabilities::<#user>::writes(#declared)
            }

            fn exports(&self) -> ::core::option::Option<&dyn ::halogen::macro_support::ResourceExports<#user>> {
                ::halogen::macro_support::ResourceCapabilities::<#user>::exports(#declared)
            }

            fn imports(&self) -> ::core::option::Option<&dyn ::halogen::macro_support::ResourceImports<#user>> {
                ::halogen::macro_support::ResourceCapabilities::<#user>::imports(#declared)
            }

            fn global_search(&self) -> ::core::option::Option<&dyn ::halogen::macro_support::ResourceGlobalSearch<#user>> {
                ::halogen::macro_support::ResourceCapabilities::<#user>::global_search(#declared)
            }

            fn tenancy(&self) -> ::core::option::Option<&dyn ::halogen::macro_support::ResourceTenancy> {
                ::halogen::macro_support::ResourceCapabilities::<#user>::tenancy(#declared)
            }

            fn activity_log(&self) -> ::core::option::Option<&dyn ::halogen::macro_support::ResourceActivityLog<#user>> {
                ::halogen::macro_support::ResourceCapabilities::<#user>::activity_log(#declared)
            }

            fn discussions(&self) -> ::core::option::Option<&dyn ::halogen::macro_support::ResourceDiscussions<#user>> {
                ::halogen::macro_support::ResourceCapabilities::<#user>::discussions(#declared)
            }

            #development
            #moved
        }
    }
}

/// The typed code that the declared resource reaches through `TypedResource`: the engine, the reads that
/// downcast a record, and the capabilities' typed methods.
pub(super) fn typed_impl(parts: &ResourceImpl) -> TokenStream {
    let ResourceImpl {
        user,
        model_marker,
        typed,
        navigation_badge,
        page_heading,
        capabilities,
    } = parts;
    let TypedCode {
        name: typed,
        methods: typed_methods,
        scope,
        doctor,
    } = typed;
    quote! {
        impl ::halogen::macro_support::TypedResource<#user> for #typed {
            fn engine<'a>(
                &'a self,
                resource: ::halogen::macro_support::Declared<'a, #user>,
                user: ::core::option::Option<&'a #user>,
            ) -> Box<dyn ::halogen::macro_support::ResourceEngine + 'a> {
                let (slug, scope) = (resource.slug(), self.current_scope());
                let reached = move || ::halogen::ModelQuery::new(scoped(user, scope));
                ::std::boxed::Box::new(Engine {
                    resource,
                    slug,
                    user,
                    scope,
                    source: ::halogen::macro_support::ModelSource::new(model_facts(), slug, reached),
                    #model_marker
                })
            }

            fn scope(&self, user: ::core::option::Option<&#user>, query: ::halogen::ModelQuery) -> ::halogen::ModelQuery {
                let scope = self.current_scope();
                #scope
            }

            fn own_title(&self, record: &::halogen::ErasedRecord<'_>) -> ::laravel::Result<::core::option::Option<::std::string::String>> {
                ::core::result::Result::Ok(own_title(record.downcast_ref()?))
            }

            fn reported_title(&self, record: &::halogen::ErasedRecord<'_>) -> ::laravel::Result<::core::option::Option<::std::string::String>> {
                reported_title(record)
            }

            fn reported_column(&self) -> ::core::option::Option<&'static str> {
                reported_column()
            }

            fn has_own_title(&self) -> bool {
                HAS_OWN_TITLE
            }

            fn narrows_query(&self) -> bool {
                NARROWS_QUERY
            }

            fn view_record<'a>(
                &'a self,
                resource: ::halogen::macro_support::Declared<'a, #user>,
                user: ::core::option::Option<&'a #user>,
                key: &'a str,
                related: ::halogen::macro_support::Related<'a, #user>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::macro_support::FormRecord> {
                ::std::boxed::Box::pin(async move {
                    let scope = self.current_scope();
                    let trace = ::halogen::macro_support::Trace::new(resource.slug(), "view");
                    let infolist = resource.infolist.as_ref();
                    let mut model = trace.query(find_viewed(user, key, scope, infolist, ::core::option::Option::None, related)).await?;
                    let mut decisions = ::halogen::macro_support::Decisions::default();
                    let view = allows(scope, user, &model, ::halogen::RecordAbility::View);
                    trace.authorize(decisions.reading(user, &model, view)).await?.authorize()?;
                    if let ::core::option::Option::Some(infolist) = infolist {
                        load_entry_relations(::core::slice::from_mut(&mut model), infolist, ::core::option::Option::None, user, related).await?;
                    }
                    let mut record = ::halogen::ErasedRecord::owned(resource.slug(), model);
                    if let ::core::option::Option::Some(infolist) = infolist {
                        record = infolist.with_related_states(record, ::core::option::Option::None, user, related).await?;
                    }
                    let read = ::halogen::macro_support::ReadRecord::with_decisions(record, decisions);
                    match user {
                        ::core::option::Option::Some(user) => {
                            let record = form_record(resource, user, &read, ::halogen::form::Operation::View, true);
                            read.reading(::core::option::Option::Some(user), record).await
                        }
                        ::core::option::Option::None => guest_record(resource, &read).await,
                    }
                })
            }

            fn viewed_records<'a>(
                &'a self,
                resource: ::halogen::macro_support::Declared<'a, #user>,
                user: &'a #user,
                keys: &'a [::std::string::String],
                related: ::halogen::macro_support::Related<'a, #user>,
            ) -> ::halogen::macro_support::BoxFuture<'a, (::std::vec::Vec<::halogen::ErasedRecord<'static>>, bool)> {
                ::std::boxed::Box::pin(async move {
                    let (infolist, user) = (resource.infolist.as_ref(), ::core::option::Option::Some(user));
                    let query = scoped(user, self.current_scope())
                        .filter(model_facts().route_key_column().is_in(model_facts().route_keys(keys)));
                    let (query, mut is_complete) =
                        with_entry_aggregates(query, infolist, ::core::option::Option::None, user, related).await?;
                    let mut models: ::std::vec::Vec<ResourceModel> = query.get().await?;
                    if let ::core::option::Option::Some(infolist) = infolist {
                        is_complete &=
                            load_entry_relations(&mut models, infolist, ::core::option::Option::None, user, related).await?;
                    }
                    let records = models.into_iter().map(|model| ::halogen::ErasedRecord::owned(resource.slug(), model));
                    let mut records: ::std::vec::Vec<_> = records.collect();
                    if let ::core::option::Option::Some(infolist) = infolist {
                        let (trended, is_loaded) =
                            infolist.with_trends(records, ::core::option::Option::None, user, related).await?;
                        records = trended;
                        is_complete &= is_loaded;
                    }
                    ::core::result::Result::Ok((records, is_complete))
                })
            }

            fn edit_record<'a>(
                &'a self,
                resource: ::halogen::macro_support::Declared<'a, #user>,
                user: &'a #user,
                key: &'a str,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::macro_support::FormRecord> {
                ::std::boxed::Box::pin(async move {
                    let scope = self.current_scope();
                    let trace = ::halogen::macro_support::Trace::new(resource.slug(), "edit");
                    let model = trace.query(find(::core::option::Option::Some(user), key, scope)).await?;
                    let read = ::halogen::macro_support::ReadRecord::new(::halogen::ErasedRecord::owned(resource.slug(), model));
                    let model = read.record().downcast_ref::<ResourceModel>()?;
                    read.reading(::core::option::Option::Some(user), async {
                        trace.authorize(allows(scope, user, model, ::halogen::RecordAbility::Update)).await?.authorize()?;
                        let can_view = trace.authorize(allows(scope, user, model, ::halogen::RecordAbility::View)).await?.allowed();
                        form_record(resource, user, &read, ::halogen::form::Operation::Edit, can_view).await
                    })
                    .await
                })
            }

            fn lazy_entries<'a>(
                &'a self,
                resource: ::halogen::macro_support::Declared<'a, #user>,
                user: ::core::option::Option<&'a #user>,
                key: &'a str,
                section: &'a str,
                related: ::halogen::macro_support::Related<'a, #user>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::schema::EntryStates> {
                ::std::boxed::Box::pin(async move {
                    let scope = self.current_scope();
                    let trace = ::halogen::macro_support::Trace::new(resource.slug(), "view");
                    let section_key = ::core::option::Option::Some(section);
                    let mut model = trace
                        .query(find_viewed(user, key, scope, resource.infolist.as_ref(), section_key, related))
                        .await?;
                    trace.authorize(allows(scope, user, &model, ::halogen::RecordAbility::View)).await?.authorize()?;
                    let ::core::option::Option::Some(infolist) = &resource.infolist else {
                        return ::core::result::Result::Ok(::halogen::schema::EntryStates::default());
                    };
                    load_entry_relations(::core::slice::from_mut(&mut model), infolist, ::core::option::Option::Some(section), user, related).await?;
                    let Value::Object(attributes) = to_json(&model)? else {
                        return ::core::result::Result::Ok(::halogen::schema::EntryStates::default());
                    };
                    let record = ::halogen::ErasedRecord::new(resource.slug(), &model);
                    let record = infolist.with_related_states(record, ::core::option::Option::Some(section), user, related).await?;
                    let access = infolist.access_to(user, &record).await?;
                    infolist.lazy_entry_states(section, &record, &attributes, &access).await
                })
            }

            fn navigation_badge<'a>(&'a self, user: &'a #user) -> ::core::option::Option<::halogen::macro_support::BoxFuture<'a, ::core::option::Option<::halogen::Badge>>> {
                #navigation_badge
            }

            fn doctor<'a>(
                &'a self,
                resource: ::halogen::macro_support::Declared<'a, #user>,
            ) -> ::core::option::Option<::halogen::macro_support::BoxFuture<'a, ::halogen::macro_support::Inspection>> {
                #doctor
            }

            #page_heading
            #typed_methods
            #capabilities
        }
    }
}
