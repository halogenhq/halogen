use darling::FromMeta;
use darling::util::{Flag, PreservedStrExpr};
use halogen_schema::names;
use proc_macro2::{Span, TokenStream};
use quote::{format_ident, quote, quote_spanned};
use syn::ext::IdentExt;
use syn::visit::{self, Visit};
use syn::{GenericArgument, Ident, ImplItem, ItemImpl, LitStr, Path, PathArguments, Type};

use crate::args::Args;
use crate::resource::construct::Construction;
use crate::resource::kind::Kind;
use crate::resource::resource_impl::TypedCode;
use crate::resource::{self, Context};

pub(crate) struct Manager {
    pub owner: Path,
    pub relation: Ident,
    pub link: Option<Link>,
    pub uses: Uses,
    pub badge: Option<Ident>,
    pub is_visible: Option<Ident>,
    pub join_row: Option<JoinRowForm>,
}

/// What relates a record to the owner, which an associate writes and a dissociate clears.
pub(crate) enum Link {
    /// The related model's column that holds the owner's key, which `foreign_key` names.
    ForeignKey(Ident),
    /// The related model's `#[morph_to]` relation, which `morph_to` names, whose type and key columns
    /// point at the owner.
    MorphTo(Ident),
}

pub(crate) struct JoinRowForm {
    pub row: Type,
    pub name: Ident,
    pub columns: Vec<Ident>,
}

#[derive(Default)]
pub(crate) struct Uses {
    pub attach: Option<Span>,
    pub detach: Option<Span>,
    pub associate: Option<Span>,
    pub dissociate: Option<Span>,
}

pub(crate) fn expand(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let block: ItemImpl = syn::parse2(item)?;
    let (manager, _) = resource::generic_self_type(
        &block,
        "#[halogen::relation_manager]",
        "RelationManagerHooks",
        "PostsRelationManager",
        false,
    )?;
    let model = table_model(&block, manager)?;
    let (args, manager) = parse(args, model, &block)?;
    resource::generate(args, block, Some(manager))
}

fn table_model(block: &ItemImpl, manager: &Ident) -> syn::Result<Path> {
    let table = block.items.iter().find_map(|item| match item {
        ImplItem::Fn(function) if function.sig.ident == "table" => Some(function),
        _ => None,
    });
    let missing = || {
        syn::Error::new_spanned(
            manager,
            "`#[halogen::relation_manager]` needs `fn table(table: Table<Post>) -> Table<Post>` in this `impl`, typed by \
             the related model",
        )
    };
    let table = table.ok_or_else(missing)?;
    let Some(syn::FnArg::Typed(input)) = table.sig.inputs.first() else {
        return Err(missing());
    };
    let Type::Path(path) = &*input.ty else {
        return Err(missing());
    };
    let last = path.path.segments.last().ok_or_else(missing)?;
    let PathArguments::AngleBracketed(arguments) = &last.arguments else {
        return Err(missing());
    };
    match arguments.args.first() {
        Some(GenericArgument::Type(Type::Path(model))) if last.ident == "Table" => Ok(model.path.clone()),
        _ => Err(missing()),
    }
}

#[derive(FromMeta)]
struct ManagerArgs {
    relationship: Path,
    user: Option<Path>,
    title: Option<PreservedStrExpr>,
    icon: Option<PreservedStrExpr>,
    record_title_attribute: Option<PreservedStrExpr>,
    foreign_key: Option<Path>,
    morph_to: Option<Path>,
    version: Option<Path>,
    input: Option<Path>,
    database_transactions: Option<bool>,
    without_projection: Flag,
    without_version_check: Flag,
}

fn parse(tokens: TokenStream, model: Path, block: &ItemImpl) -> syn::Result<(Args, Manager)> {
    let ManagerArgs {
        relationship,
        user,
        title,
        icon,
        record_title_attribute,
        foreign_key,
        morph_to,
        version,
        input,
        database_transactions,
        without_projection,
        without_version_check,
    } = crate::args::parse(tokens)?;
    let icon = icon.map(|icon| crate::args::icon("icon", icon.0)).transpose()?;
    let title = crate::args::expr(title);
    let record_title_attribute = crate::args::expr(record_title_attribute);
    let (without_projection, without_version_check) =
        (without_projection.is_present(), without_version_check.is_present());

    let mut owner = relationship.clone();
    let relation = match owner.segments.pop() {
        Some(segment) if !owner.segments.is_empty() => segment.ident,
        _ => {
            return Err(syn::Error::new_spanned(
                &relationship,
                "`relationship` is the owner model's relation method, such as `relationship = User::posts`",
            ));
        }
    };
    owner.segments.pop_punct();
    let model_ident = &model.segments.last().expect("a path has a segment").ident;
    // `Post::user_id` names `user_id` of the related model `Post`.
    let member = |path: &Path, message: String| match &path.segments.iter().collect::<Vec<_>>()[..] {
        [.., model, member] if model.ident == *model_ident => Ok(member.ident.clone()),
        _ => Err(syn::Error::new_spanned(path, message)),
    };
    let link = match (foreign_key, morph_to) {
        (Some(_), Some(morph_to)) => {
            return Err(syn::Error::new_spanned(
                morph_to,
                "`foreign_key` and `morph_to` both name what relates a record to the owner: name `foreign_key` for a \
                 `#[has_many]` or `#[has_one]` relation, or `morph_to` for a `#[morph_many]` one",
            ));
        }
        (Some(column), None) => Some(Link::ForeignKey(member(
            &column,
            format!(
                "`foreign_key` is the column of `{model_ident}` that holds the owner's key, such as `{model_ident}::user_id`"
            ),
        )?)),
        (None, Some(relation)) => Some(Link::MorphTo(member(
            &relation,
            format!(
                "`morph_to` is the `#[morph_to]` relation of `{model_ident}` that points at the owner, such as \
                 `{model_ident}::commentable`"
            ),
        )?)),
        (None, None) => None,
    };
    if let (Some(version), true) = (&version, without_version_check) {
        return Err(syn::Error::new_spanned(
            version,
            "`version` names the column that versions the records, which `without_version_check` doesn't check: \
             remove one of them",
        ));
    }

    let uses = uses(block);
    let function = |name: &str| {
        block.items.iter().find_map(|item| match item {
            syn::ImplItem::Fn(function) if function.sig.ident == name => Some(function),
            _ => None,
        })
    };
    let badge = function("badge").map(|badge| badge.sig.ident.clone());
    let is_visible = function("is_visible").map(|visible| visible.sig.ident.clone());
    let join_row = function("join_row_form").map(join_row_form).transpose()?;
    if let (Some(join_row), None) = (&join_row, uses.attach) {
        return Err(syn::Error::new_spanned(
            &join_row.row,
            "`join_row_form` fills the join rows that `AttachAction` writes: add it to `header_actions`",
        ));
    }
    let record_title_attribute = record_title_attribute
        .map(|column| crate::args::title_column(column, &model))
        .transpose()?;
    for (span, name) in [
        (uses.associate, "AssociateAction"),
        (uses.dissociate, "DissociateAction"),
    ] {
        if let (Some(span), None) = (span, &link) {
            return Err(syn::Error::new(
                span,
                format!(
                    "`{name}` writes what relates a record to the owner: name the related records' foreign key, as in \
                     `#[halogen::relation_manager(relationship = .., foreign_key = {model_ident}::user_id)]`, or the \
                     `#[morph_to]` relation of a `#[morph_many]` relation's records, as in `morph_to = \
                     {model_ident}::commentable`"
                ),
            ));
        }
    }
    for (span, name) in [(uses.attach, "AttachAction"), (uses.associate, "AssociateAction")] {
        if let (Some(span), None) = (span, &record_title_attribute) {
            return Err(syn::Error::new(
                span,
                format!(
                    "`{name}` searches the records to link by their title: add `record_title_attribute = {model_ident}::title`"
                ),
            ));
        }
    }
    let args = Args {
        model,
        policy: None,
        user,
        slug: None,
        model_label: None,
        plural_model_label: None,
        navigation_label: Some(title.unwrap_or_else(|| {
            let headline = LitStr::new(&names::headline(&relation.unraw().to_string()), relation.span());
            syn::parse_quote!(#headline)
        })),
        navigation_icon: icon,
        navigation_group: None,
        navigation_sort: None,
        navigation_parent_item: None,
        navigation_active_icon: None,
        navigation: false,
        record_title_attribute,
        without_projection,
        database_transactions,
        version,
        without_version_check,
        without_activity_log: false,
        restorable: false,
        discussions: false,
        max_content_width: None,
        without_sticky_form_actions: false,
        without_record_navigation: false,
        autosave: None,
        input,
        representation: None,
        parent: None,
        parent_relationship: None,
        soft_deletes: None,
        simple: false,
        without_create_page: false,
        without_edit_page: false,
        without_view_page: false,
        cluster: None,
        configuration: None,
        global_search: None,
        tenancy: Default::default(),
    };
    Ok((
        args,
        Manager {
            owner,
            relation,
            link,
            uses,
            badge,
            is_visible,
            join_row,
        },
    ))
}

fn join_row_form(function: &syn::ImplItemFn) -> syn::Result<JoinRowForm> {
    struct Columns<'a>(&'a Ident, Vec<Ident>);

    impl<'ast> Visit<'ast> for Columns<'_> {
        fn visit_path(&mut self, path: &'ast Path) {
            if let [.., row, column] = &path.segments.iter().collect::<Vec<_>>()[..]
                && row.ident == *self.0
                && !self.1.contains(&column.ident)
            {
                self.1.push(column.ident.clone());
            }
            visit::visit_path(self, path);
        }
    }

    let usage = "`join_row_form` takes and returns the join row's form: \
                 `fn join_row_form(form: Form<Beat>) -> Form<Beat>`";
    if let Some(asyncness) = function.sig.asyncness {
        return Err(syn::Error::new_spanned(asyncness, usage));
    }
    let row = match function.sig.inputs.first() {
        Some(syn::FnArg::Typed(input)) => match &*input.ty {
            Type::Path(form) => match &form.path.segments.last().map(|segment| &segment.arguments) {
                Some(PathArguments::AngleBracketed(arguments)) => match arguments.args.first() {
                    Some(GenericArgument::Type(row)) => Some(row.clone()),
                    _ => None,
                },
                _ => None,
            },
            _ => None,
        },
        _ => None,
    };
    let row = row.ok_or_else(|| syn::Error::new_spanned(&function.sig, usage))?;
    let Type::Path(path) = &row else {
        return Err(syn::Error::new_spanned(&row, usage));
    };
    let name = path.path.segments.last().expect("a path has a segment").ident.clone();
    let mut finder = Columns(&name, Vec::new());
    finder.visit_block(&function.block);
    let columns = finder.1;
    Ok(JoinRowForm { row, name, columns })
}

fn uses(block: &ItemImpl) -> Uses {
    struct Finder(Uses);

    impl<'ast> Visit<'ast> for Finder {
        fn visit_path(&mut self, path: &'ast Path) {
            if let Some(last) = path.segments.last() {
                let span = Some(last.ident.span());
                match last.ident.to_string().as_str() {
                    "AttachAction" => self.0.attach = self.0.attach.or(span),
                    "DetachAction" | "DetachBulkAction" => self.0.detach = self.0.detach.or(span),
                    "AssociateAction" => self.0.associate = self.0.associate.or(span),
                    "DissociateAction" | "DissociateBulkAction" => self.0.dissociate = self.0.dissociate.or(span),
                    _ => {}
                }
            }
            visit::visit_path(self, path);
        }
    }

    let mut finder = Finder(Uses::default());
    for item in &block.items {
        if let ImplItem::Fn(function) = item
            && ["header_actions", "record_actions", "toolbar_actions"]
                .contains(&function.sig.ident.to_string().as_str())
        {
            finder.visit_block(&function.block);
        }
    }
    finder.0
}

/// The manager's struct: its parts, which each binding to an owner record shares, and its header actions.
pub(crate) fn declared(resource: &Ident, user: &Path, manager: &Manager) -> TokenStream {
    let join_row_form = manager.join_row.as_ref().map(|_| {
        quote! {
            /// The form of the join row that an attach writes.
            join_row_form: ::halogen::macro_support::FormSpec,
        }
    });
    quote! {
        pub struct #resource {
            parts: ::std::sync::Arc<::halogen::macro_support::ResourceParts<#user>>,
            header_actions: ::halogen::relation_manager::HeaderActions<#resource>,
            #join_row_form
        }

        impl ::core::default::Default for #resource {
            fn default() -> Self {
                Self::new()
            }
        }
    }
}

pub(crate) fn kind(args: &Args, context: &Context, manager: &Manager) -> syn::Result<Kind> {
    let Context {
        resource,
        model,
        user,
        database_transactions,
        navigation_icon,
        ..
    } = *context;
    let Manager {
        owner,
        relation,
        link,
        uses,
        join_row,
        ..
    } = manager;
    let relation_name = LitStr::new(&relation.unraw().to_string(), relation.span());

    // Only a `#[belongs_to_many]` relation compiles the code of attaching and detaching, which names
    // the relation as one: any other is one type error, at the action.
    let many_to_many = |span: Span| {
        quote_spanned!(span=>
            let relation: fn(&OwnerModel) -> ::laravel::model::ManyToMany<OwnerModel, ResourceModel, _> =
                OwnerModel::#relation;
        )
    };
    let attach_fn = uses.attach.map(|span| {
        let relation = many_to_many(span);
        match join_row {
            None => quote! {
                /// Attaches `record` to `owner`, through the relation's join table.
                async fn attach(owner: &OwnerModel, record: &ResourceModel) -> ::laravel::Result<()> {
                    #relation
                    relation(owner).attach(record).await
                }
            },
            Some(JoinRowForm { row, columns, .. }) => {
                let mutable = (!columns.is_empty()).then(|| quote!(mut));
                quote! {
                    /// Attaches `record` to `owner`, through the relation's join table, with the join row's
                    /// defaults.
                    async fn attach(owner: &OwnerModel, record: &ResourceModel) -> ::laravel::Result<()> {
                        attach_joined(owner, record, ::core::convert::From::from(<#row>::values())).await
                    }

                    /// Attaches `record` to `owner`, through the relation's join table, with `values` in
                    /// its join row.
                    async fn attach_joined(
                        owner: &OwnerModel,
                        record: &ResourceModel,
                        values: ::laravel::model::JoinValues<#row>,
                    ) -> ::laravel::Result<()> {
                        #relation
                        relation(owner).attach((record, values)).await
                    }

                    /// The join row's values that the fields of `form`, the manager's `join_row_form`,
                    /// take from `input`, the attach modal's, once they pass the fields' rules. A value
                    /// that doesn't decode into its column's type is its field's error.
                    async fn join_values(
                        form: &::halogen::macro_support::FormSpec,
                        user: &#user,
                        input: &::halogen::macro_support::RunInput,
                    ) -> ::laravel::Result<::laravel::model::JoinValues<#row>> {
                        fn take<T: ::halogen::form::FormValue>(
                            values: &mut ::halogen::macro_support::FormInput,
                            column: ::laravel::model::Column<#row, T>,
                        ) -> ::core::option::Option<T::Input> {
                            values.take::<T>(column.name())
                        }
                        let #mutable values = ::halogen::macro_support::validate_join_row(form, user, input).await?;
                        let #mutable row = <#row>::values();
                        #(
                            if let ::core::option::Option::Some(value) = take(&mut values, <#row>::#columns) {
                                row = row.#columns(value);
                            }
                        )*
                        values.finish()?;
                        ::core::result::Result::Ok(::core::convert::From::from(row))
                    }
                }
            }
        }
    });
    let detach_fn = uses.detach.map(|span| {
        let relation = many_to_many(span);
        quote! {
            /// Detaches `record` from `owner`, deleting its row of the relation's join table.
            async fn detach(owner: &OwnerModel, record: &ResourceModel) -> ::laravel::Result<()> {
                #relation
                relation(owner).detach(record).await?;
                ::core::result::Result::Ok(())
            }
        }
    });
    // The relation a link names, checked by its field's type: a foreign key relates the records of a
    // `#[has_many]` or `#[has_one]` relation, and a `#[morph_to]` relation those of a `#[morph_many]` one.
    let link_check = |span: Span, kinds: TokenStream, message: &str, note: &str| {
        quote_spanned!(span=>
            const _: fn() = || {
                #[diagnostic::on_unimplemented(message = #message, label = "the owner's relation", note = #note)]
                trait Linked {}
                #kinds
                fn linked<T: Linked>(_: for<'a> fn(&'a OwnerModel) -> &'a T) {}
                linked(|owner| &owner.#relation);
            };
        )
    };
    // Only the actions that link and the default writes call these, and `create_with` leaves them out.
    let link_fns = link.as_ref().map(|link| match link {
        Link::ForeignKey(column) => {
            let check = link_check(
                column.span(),
                quote! {
                    impl<N> Linked for ::laravel::model::HasMany<N> {}
                    impl<N> Linked for ::laravel::model::HasOne<N> {}
                },
                "`foreign_key` names the column of a `#[has_many]` or `#[has_one]` relation's records, and the owner's relation is a `{Self}`",
                "name a `#[morph_many]` relation's `morph_to`, and a `#[has_many_through]` relation nothing, since it only reads",
            );
            quote_spanned!(column.span()=>
                #check

                /// Sets `record`'s foreign key to `value`, the owner's key, or `null`, as the column's type
                /// decodes it.
                async fn set_foreign_key(record: &mut ResourceModel, value: Value) -> ::laravel::Result<()> {
                    fn decode<T: ::halogen::form::FormValue>(
                        _: ::laravel::model::Column<ResourceModel, T>,
                        value: Value,
                    ) -> ::core::option::Option<T::Input> {
                        T::decode(value)
                    }
                    let value = decode(ResourceModel::#column, value).ok_or_else(|| {
                        ::laravel::Error::msg(::std::format!(
                            "{}'s foreign key `{}::{}` doesn't hold the key of `{}`",
                            ::core::stringify!(#resource),
                            ::core::any::type_name::<ResourceModel>(),
                            ::core::stringify!(#column),
                            ::core::any::type_name::<OwnerModel>(),
                        ))
                    })?;
                    through(&ResourceModel::#column, record.update()).#column(value).await?;
                    ::core::result::Result::Ok(())
                }

                /// Relates `record` to `owner` through its foreign key.
                #[allow(dead_code)]
                async fn associate(owner: &OwnerModel, record: &mut ResourceModel) -> ::laravel::Result<()> {
                    let key = ::halogen::json::to_value(owner)?[<OwnerModel as ::laravel::model::Model>::META.key.name()].clone();
                    set_foreign_key(record, key).await
                }

                /// Clears `record`'s foreign key.
                #[allow(dead_code)]
                async fn dissociate(record: &mut ResourceModel) -> ::laravel::Result<()> {
                    set_foreign_key(record, Value::Null).await
                }

                /// The columns that relate a record to the owner.
                #[allow(dead_code)]
                fn link_columns() -> ::std::vec::Vec<&'static str> {
                    ::std::vec![::laravel::model::Column::name(&ResourceModel::#column)]
                }

                /// Whether the foreign key's column holds `null`, which dissociating writes.
                #[allow(dead_code)]
                fn is_nullable_link() -> bool {
                    fn nullable<T: ::halogen::form::FormValue>(_: ::laravel::model::Column<ResourceModel, T>) -> bool {
                        T::NULLABLE
                    }
                    nullable(ResourceModel::#column)
                }
            )
        }
        Link::MorphTo(morph) => {
            let check = link_check(
                morph.span(),
                quote!(impl<N> Linked for ::laravel::model::MorphMany<N> {}),
                "`morph_to` names the `#[morph_to]` relation of a `#[morph_many]` relation's records, and the owner's relation is a `{Self}`",
                "name a `#[has_many]` or `#[has_one]` relation's `foreign_key`, and a `#[has_many_through]` relation nothing, since it only reads",
            );
            let (morph_type, morph_id) = (format_ident!("{morph}_type"), format_ident!("{morph}_id"));
            quote_spanned!(morph.span()=>
                #check

                /// Points `record`'s `#[morph_to]` relation at `owner`, writing its type and key columns.
                #[allow(dead_code)]
                async fn associate(owner: &OwnerModel, record: &mut ResourceModel) -> ::laravel::Result<()> {
                    record.update().#morph(owner).await?;
                    ::core::result::Result::Ok(())
                }

                /// Clears `record`'s `#[morph_to]` relation: its type and key columns hold `null`.
                #[allow(dead_code)]
                async fn dissociate(record: &mut ResourceModel) -> ::laravel::Result<()> {
                    fn cleared<T: ::halogen::form::FormValue>(
                        column: ::laravel::model::Column<ResourceModel, T>,
                    ) -> ::laravel::Result<T::Input> {
                        T::decode(Value::Null).ok_or_else(|| {
                            ::laravel::Error::msg(::std::format!(
                                "{}'s `{}` holds no NULL, which dissociating writes",
                                ::core::stringify!(#resource),
                                ::laravel::model::Column::name(&column),
                            ))
                        })
                    }
                    through(&ResourceModel::#morph_type, record.update())
                        .#morph_type(cleared(ResourceModel::#morph_type)?)
                        .#morph_id(cleared(ResourceModel::#morph_id)?)
                        .await?;
                    ::core::result::Result::Ok(())
                }

                /// The columns that relate a record to the owner: the type and the key of its `#[morph_to]`
                /// relation.
                #[allow(dead_code)]
                fn link_columns() -> ::std::vec::Vec<&'static str> {
                    ::std::vec![
                        ::laravel::model::Column::name(&ResourceModel::#morph_type),
                        ::laravel::model::Column::name(&ResourceModel::#morph_id),
                    ]
                }

                /// Whether the `#[morph_to]` relation's columns hold `null`, which dissociating writes.
                #[allow(dead_code)]
                fn is_nullable_link() -> bool {
                    fn nullable<T: ::halogen::form::FormValue>(_: ::laravel::model::Column<ResourceModel, T>) -> bool {
                        T::NULLABLE
                    }
                    nullable(ResourceModel::#morph_type) && nullable(ResourceModel::#morph_id)
                }
            )
        }
    });
    let dissociate_check = uses.dissociate.map(|_| {
        let message = match link {
            Some(Link::MorphTo(morph)) => format!(
                "{{}} can't dissociate a record: the columns `{morph}_type` and `{morph}_id` of its `#[morph_to]` relation \
                 hold no NULL. Make both `Option`s, or remove `DissociateAction` and `DissociateBulkAction`"
            ),
            _ => String::from(
                "{} can't dissociate a record: its foreign key holds no NULL. Make the column an `Option`, or remove \
                 `DissociateAction` and `DissociateBulkAction`",
            ),
        };
        quote! {
            if !is_nullable_link() {
                problems.push(::std::format!(#message, ::core::stringify!(#resource)));
            }
        }
    });
    let has_links = uses.attach.is_some() || uses.associate.is_some();
    let linkable_fn = has_links.then(|| {
        quote! {
            impl Bound<'_> {
                /// The records of the related resource's scope for `user` that the header's
                /// `AttachAction` or `AssociateAction` may link: those that the owner isn't related to
                /// yet, as `options` narrows them.
                fn linkable_records(
                    &self,
                    user: &#user,
                    options: &::halogen::macro_support::RecordOptions,
                ) -> ::laravel::Result<::halogen::ModelQuery> {
                    let records = ::halogen::ModelQuery::new(ResourceModel::query());
                    let records = in_reach(user, self.typed.current_scope(), records);
                    let related = ::halogen::ModelQuery::new(related_query(&self.typed.owner));
                    let engine = self.resource.engine(::core::option::Option::Some(user));
                    ::halogen::macro_support::linkable(&*engine, records, related, options)
                }
            }
        }
    });
    let attach_call = match join_row {
        Some(_) => quote!(attach_joined),
        None => quote!(attach),
    };
    // The values of an attach's join rows, which `link` validates before it finds the records.
    let (join_values_let, join_values) = match join_row {
        Some(_) => (
            quote! {
                let join_values = match action {
                    ::halogen::relation_manager::ManagerAction::Attach => {
                        ::core::option::Option::Some(join_values(&self.typed.manager.join_row_form, user, input).await?)
                    }
                    _ => ::core::option::Option::None,
                };
            },
            quote!(, ::core::clone::Clone::clone(join_values.as_ref().ok_or_else(|| {
                ::laravel::Error::msg(::std::format!(
                    "{} attaches with the join row's values, which it reads only for `AttachAction`",
                    ::core::stringify!(#resource),
                ))
            })?)),
        ),
        None => (quote!(let _ = input;), TokenStream::new()),
    };
    // An attach's modal holds the join-row form's fields below its select.
    let join_row_schema = join_row.as_ref().map(|_| {
        quote! {
            if entry.action() == ::halogen::relation_manager::ManagerAction::Attach {
                let (form, _) = self.typed.manager.join_row_form.schema_for(user).await?;
                schema.schema.get_or_insert_with(::std::vec::Vec::new).extend(form.components);
            }
        }
    });
    let join_row_field = join_row.as_ref().map(|_| quote!(join_row_form,));
    // The join row that the manager's form edits beside each record, read and written over the owner record.
    let (join_row_value, join_row_fns) = match join_row {
        Some(JoinRowForm { row, columns, .. }) => {
            let value = quote!(::core::option::Option::Some(
                ::halogen::macro_support::JoinRowValue::new(
                    ::core::clone::Clone::clone(owner),
                    load_join_row,
                    save_join_row,
                )
            ));
            let fns = quote! {
                /// The join row of `record` under `owner`, as the values of the fields of `join_row_form`.
                fn load_join_row<'a>(
                    owner: &'a OwnerModel,
                    record: &'a ::halogen::ErasedRecord<'a>,
                ) -> ::halogen::macro_support::BoxFuture<'a, ::core::option::Option<Value>> {
                    ::std::boxed::Box::pin(async move {
                        let key = route_key_of(record.downcast_ref::<ResourceModel>()?)?;
                        let keys: ::std::vec::Vec<RouteKey> = ::std::vec![::halogen::macro_support::parse_key(&key)?];
                        let mut rows = (&Managed(OwnerModel::#relation(owner))).join_rows(keys).await?;
                        ::core::result::Result::Ok(rows.remove(&key).map(|row| {
                            let mut values = ::halogen::json::Map::new();
                            for column in [#(<#row>::#columns.name()),*] {
                                // One that the join row doesn't serialize stays out, as a record's does.
                                if let ::core::option::Option::Some(value) = row.get(column) {
                                    values.insert(::std::string::String::from(column), value.clone());
                                }
                            }
                            Value::Object(values)
                        }))
                    })
                }

                /// Writes `values`, which the fields of `join_row_form` validated, into the join row of `record`
                /// under `owner`.
                fn save_join_row<'a>(
                    owner: &'a OwnerModel,
                    record: &'a ::halogen::ErasedRecord<'a>,
                    mut values: ::halogen::json::Map<::std::string::String, Value>,
                ) -> ::halogen::macro_support::BoxFuture<'a, ()> {
                    fn decode<T: ::halogen::form::FormValue>(
                        column: ::laravel::model::Column<#row, T>,
                        value: Value,
                    ) -> ::laravel::Result<T::Input> {
                        T::decode(value).ok_or_else(|| {
                            ::laravel::Error::msg(::std::format!("the join row's `{}` doesn't take its value", column.name()))
                        })
                    }
                    ::std::boxed::Box::pin(async move {
                        let mut row = <#row>::values();
                        #(
                            if let ::core::option::Option::Some(value) = values.remove(<#row>::#columns.name()) {
                                row = row.#columns(decode(<#row>::#columns, value)?);
                            }
                        )*
                        let relation: fn(&OwnerModel) -> ::laravel::model::ManyToMany<OwnerModel, ResourceModel, _> =
                            OwnerModel::#relation;
                        relation(owner).update_join_row(record.downcast_ref::<ResourceModel>()?, row).await?;
                        ::core::result::Result::Ok(())
                    })
                }
            };
            (value, fns)
        }
        None => (quote!(::core::option::Option::None), TokenStream::new()),
    };
    let join_row_construct = match join_row {
        Some(JoinRowForm { row, name, columns }) => quote! {
            let join_row_form = {
                let form = ::halogen::macro_support::FormSpec::from(
                    <Self as ::halogen::RelationManagerHooks>::join_row_form(::halogen::form::Form::new()),
                );
                problems.extend(::halogen::macro_support::join_row_problems(
                    ::core::stringify!(#resource),
                    ::core::stringify!(#name),
                    &form,
                    &[#(<#row>::#columns.name()),*],
                ));
                form
            };
            if form.fields().any(|field| field.name() == ::halogen::macro_support::JOIN_ROW) {
                problems.push(::std::format!(
                    "{}'s form has the field `{}`, under which it edits the join row: rename the field",
                    ::core::stringify!(#resource),
                    ::halogen::macro_support::JOIN_ROW,
                ));
            }
            // The edit and View modals hold the join row's fields beside the record's own.
            let form = {
                let mut form = form;
                form.add_join_row::<#row>(
                    ::halogen::macro_support::FormSpec::from(
                        <Self as ::halogen::RelationManagerHooks>::join_row_form(::halogen::form::Form::new()),
                    ),
                    ::std::string::String::from(::core::stringify!(#row)),
                );
                form
            };
        },
        None => TokenStream::new(),
    };
    let link_arms = {
        let attach = uses.attach.map(|_| {
            quote! {
                ::halogen::relation_manager::ManagerAction::Attach => {
                    allows(scope, user, &record, ::halogen::RecordAbility::Update).await?.authorize()?;
                    #attach_call(scope.owner, &record #join_values).await.map_err(|error| {
                        if ::halogen::macro_support::lost_race(&error) {
                            invalid()
                        } else {
                            error
                        }
                    })?;
                }
            }
        });
        let associate = uses.associate.map(|_| {
            quote! {
                ::halogen::relation_manager::ManagerAction::Associate => {
                    allows(scope, user, &record, ::halogen::RecordAbility::Update).await?.authorize()?;
                    refuse_locked(&record, user).await?;
                    associate(scope.owner, &mut record).await?;
                }
            }
        });
        quote!(#attach #associate)
    };
    let title = &args.record_title_attribute;
    let title = title
        .as_ref()
        .map(|title| quote_spanned!(title.span()=> ::laravel::model::Column::name(&ResourceModel::#title)));
    let title_option = match &title {
        Some(title) => quote!(::core::option::Option::Some(#title)),
        None => quote!(::core::option::Option::None),
    };
    // The header action named `action` that links records: Attach or Associate.
    let find_link = quote! {
        self.typed.manager.header_actions.iter().find(|candidate| {
            candidate.action().name() == action
                && ::core::matches!(
                    candidate.action(),
                    ::halogen::relation_manager::ManagerAction::Attach | ::halogen::relation_manager::ManagerAction::Associate
                )
        })
    };
    // A user to whom the related resource's form locks what relates a record to the owner links none.
    let check_link = link.as_ref().map(|_| {
        quote! {
            let access = scope.related.schema().field_access(user).await?;
            if link_columns().into_iter().any(|column| access.is_locked(column)) {
                return ::core::result::Result::Err(::laravel::abort(403));
            }
        }
    });
    let check_lock = uses.associate.map(|_| {
        quote! {
            if action == ::halogen::relation_manager::ManagerAction::Associate {
                refuse_locked(&record, user).await?;
            }
        }
    });
    let refuse_locked_fn = uses.associate.map(|_| {
        quote! {
            /// Fails with the reason that the manager's `form_locked` gives for `record`.
            async fn refuse_locked(record: &ResourceModel, user: &#user) -> ::laravel::Result<()> {
                match form_locked(record, user).await {
                    ::core::option::Option::Some(reason) => {
                        ::core::result::Result::Err(::laravel::abort_with(409, reason))
                    }
                    ::core::option::Option::None => ::core::result::Result::Ok(()),
                }
            }
        }
    });
    // The writes of the built-in actions that unlink a record from the owner, by the action's name.
    let detach = uses.detach.map(|_| {
        quote! {
            name if name == ::halogen::schema::BuiltinActionName::Detach.as_str() => {
                ::core::option::Option::Some(::std::boxed::Box::pin(async move {
                    detach(self.scope.owner, record.downcast_ref()?).await
                }))
            }
        }
    });
    let dissociate = uses.dissociate.map(|_| {
        quote! {
            name if name == ::halogen::schema::BuiltinActionName::Dissociate.as_str() => {
                ::core::option::Option::Some(::std::boxed::Box::pin(async move {
                    dissociate(record.downcast_mut()?).await
                }))
            }
        }
    });
    let authorize_unlink = uses.dissociate.map(|_| {
        quote! {
            fn authorize_unlink<'a>(&'a self, action: &'a str) -> ::halogen::macro_support::BoxFuture<'a, ()> {
                ::std::boxed::Box::pin(async move {
                    if action == ::halogen::schema::BuiltinActionName::Dissociate.as_str() {
                        let user = self.user.ok_or_else(|| ::laravel::abort(403))?;
                        let scope = self.scope;
                        #check_link
                    }
                    ::core::result::Result::Ok(())
                })
            }
        }
    });
    let unlink = (uses.detach.is_some() || uses.dissociate.is_some()).then(|| {
        quote! {
            fn unlink<'a>(
                &'a self,
                action: &str,
                record: &'a mut ::halogen::ErasedRecord<'static>,
            ) -> ::core::option::Option<::halogen::macro_support::BoxFuture<'a, ()>> {
                match action {
                    #detach
                    #dissociate
                    _ => ::core::option::Option::None,
                }
            }
        }
    });
    let tell_detached = uses.detach.map(|_| {
        quote! {
            fn tell_detached(&self, keys: ::std::vec::Vec<Value>) -> ::halogen::macro_support::BoxFuture<'_, ()> {
                ::std::boxed::Box::pin(async move {
                    let user = self.user.ok_or_else(|| ::laravel::abort(403))?;
                    let links = ::halogen::macro_support::Links {
                        detached: keys,
                        ..::core::default::Default::default()
                    };
                    self.scope.tell_links(user, links).await
                })
            }
        }
    });
    let tell_attached = uses.attach.map(|_| {
        quote! {
            if action == ::halogen::relation_manager::ManagerAction::Attach {
                let links = ::halogen::macro_support::Links {
                    attached: linked,
                    ..::core::default::Default::default()
                };
                scope.tell_links(user, links).await?;
            }
        }
    });
    let linked = uses
        .attach
        .map(|_| quote!(let mut linked = ::std::vec::Vec::with_capacity(keys.len());));
    let link_record = uses.attach.map(|_| quote!(linked.push(key_value(&record)?);));
    let tell_links = (uses.attach.is_some() || uses.detach.is_some()).then(|| {
        quote! {
            impl Scope<'_> {
                /// Tells the owner's timeline what the manager linked to it and unlinked.
                async fn tell_links(&self, user: &#user, links: ::halogen::macro_support::Links) -> ::laravel::Result<()> {
                    let owner = ::halogen::ErasedRecord::new(self.owner_path, self.owner);
                    let key = <OwnerModel as ::laravel::model::Model>::META.key.name();
                    let key = ::halogen::macro_support::attribute_of(self.owner, key)?;
                    let relation = ::halogen::macro_support::ManagesRelation::<#user>::relationship(self.manager);
                    ::halogen::macro_support::tell_links(user, (&owner, key), relation, self.related, links).await
                }
            }
        }
    });
    let engine_methods = quote! {
        fn run_ability(&self, action: &str) -> ::core::option::Option<::halogen::RecordAbility> {
            ::halogen::macro_support::needs_update(action).then_some(::halogen::RecordAbility::Update)
        }

        #authorize_unlink
        #unlink
        #tell_detached

        fn reported_version<'a>(
            &'a self,
            record: &'a ::halogen::ErasedRecord<'a>,
        ) -> ::halogen::macro_support::BoxFuture<'a, ::core::option::Option<Value>> {
            self.scope.related.reads().record_version(record)
        }

        fn reported_changes(
            &self,
            before: &::halogen::ErasedRecord<'_>,
            record: &::halogen::ErasedRecord<'_>,
        ) -> ::laravel::Result<::std::vec::Vec<::halogen::events::FieldChange>> {
            related_changes(self.scope, before, record)
        }
    };
    let link = if has_links {
        quote! {
            ::std::boxed::Box::pin(async move {
                let scope = self.typed.current_scope();
                let entry = #find_link.ok_or_else(|| ::laravel::abort(404))?;
                let action = entry.action();
                if !scope.related.authorization().can_view_any(::core::option::Option::Some(user)).await? {
                    return ::core::result::Result::Err(::laravel::abort(403));
                }
                let options = entry.record_options(#title, ::core::option::Option::None);
                type Key = <ResourceModel as ::laravel::model::Model>::Key;
                let linkable = |key: Key| -> ::laravel::Result<::laravel::db::Builder<ResourceModel>> {
                    let records = self.linkable_records(user, &options)?.downcast::<ResourceModel>();
                    ::core::result::Result::Ok(records.filter(model_facts().key_column().eq(key)))
                };
                let invalid_record = ::halogen::macro_support::invalid_record().await;
                let invalid = || -> ::laravel::Error {
                    ::laravel::validation::InvalidInput::new()
                        .with(::halogen::macro_support::LINKED, invalid_record.clone())
                        .into()
                };
                #join_values_let
                if action == ::halogen::relation_manager::ManagerAction::Associate {
                    #check_link
                }
                // A check is authorized as the run is, and stops before it links.
                if input.is_check() {
                    for key in keys {
                        let record = match ::halogen::macro_support::parse_key::<Key>(key) {
                            ::core::result::Result::Ok(key) => first(linkable(key)?).await?,
                            ::core::result::Result::Err(_) => ::core::option::Option::None,
                        };
                        let record = record.ok_or_else(invalid)?;
                        allows(scope, user, &record, ::halogen::RecordAbility::Update).await?.authorize()?;
                        #check_lock
                    }
                    input.stop_check()?;
                }
                transaction(#database_transactions, async || {
                    #linked
                    for key in keys {
                        let record = match ::halogen::macro_support::parse_key::<Key>(key) {
                            ::core::result::Result::Ok(key) => first(linkable(key)?.lock_for_update()).await?,
                            ::core::result::Result::Err(_) => ::core::option::Option::None,
                        };
                        let mut record = record.ok_or_else(invalid)?;
                        let before = ::core::clone::Clone::clone(&record);
                        match action {
                            #link_arms
                            _ => {
                                let _ = &mut record;
                            }
                        }
                        ran(scope, user, action.name(), &before, &record).await?;
                        #link_record
                    }
                    #tell_attached
                    ::core::result::Result::Ok(())
                })
                .await
            })
        }
    } else {
        quote! {
            let _ = (user, action, keys, input);
            ::std::boxed::Box::pin(async { ::core::result::Result::Err(::laravel::abort(404)) })
        }
    };
    let linkable = if has_links {
        quote! {
            ::std::boxed::Box::pin(async move {
                let scope = self.typed.current_scope();
                let entry = #find_link.ok_or_else(|| ::laravel::abort(404))?;
                if !scope.related.authorization().can_view_any(::core::option::Option::Some(user)).await? {
                    return ::core::result::Result::Err(::laravel::abort(403));
                }
                let options = entry.record_options(#title, search);
                let records = self.linkable_records(user, &options)?;
                ::halogen::macro_support::link_options(
                    self.resource.engine(::core::option::Option::Some(user)),
                    records,
                    &options,
                )
                .await
            })
        }
    } else {
        quote! {
            let _ = (user, action, search);
            ::std::boxed::Box::pin(async { ::core::result::Result::Err(::laravel::abort(404)) })
        }
    };
    let linkable_table = if has_links {
        quote! {
            ::std::boxed::Box::pin(async move {
                let scope = self.typed.current_scope();
                let entry = #find_link
                    .filter(|entry| entry.picks_from_table())
                    .ok_or_else(|| ::laravel::abort(404))?;
                if !scope.related.authorization().can_view_any(::core::option::Option::Some(user)).await? {
                    return ::core::result::Result::Err(::laravel::abort(403));
                }
                let options = entry.record_options(#title, ::core::option::Option::None);
                let records = self.linkable_records(user, &options)?;
                ::core::result::Result::Ok(::halogen::macro_support::Narrowing::of_linkable(options, records))
            })
        }
    } else {
        quote! {
            let _ = (user, action);
            ::std::boxed::Box::pin(async { ::core::result::Result::Err(::laravel::abort(404)) })
        }
    };

    let has_badge = manager.badge.is_some();
    let badge_call = match &manager.badge {
        Some(name) => {
            quote!(::std::boxed::Box::pin(<#resource as ::halogen::RelationManagerHooks>::#name(&self.typed.owner)))
        }
        None => quote!(::std::boxed::Box::pin(async {
            ::core::result::Result::Ok(::core::option::Option::None)
        })),
    };
    let has_visibility = manager.is_visible.is_some();
    let join_row_input = manager.join_row.as_ref().map(|_| {
        quote! {
            fn join_row_schema<'a>(
                &'a self,
                user: &'a #user,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::core::option::Option<::halogen::json::Value>> {
                ::std::boxed::Box::pin(async move {
                    let schema = ::halogen::macro_support::join_row_schema(&self.join_row_form, user).await?;
                    ::core::result::Result::Ok(::core::option::Option::Some(schema))
                })
            }
        }
    });
    let visible_call = match &manager.is_visible {
        Some(name) => quote!(<#resource as ::halogen::RelationManagerHooks>::#name(&self.typed.owner, user)),
        None => quote!({
            let _ = user;
            true
        }),
    };
    let owner_checks = quote_spanned!(relation.span()=>
        const _: () = {
            #[allow(dead_code)]
            trait Model: ::halogen::macro_support::IsModel {}
            impl Model for #owner {}
        };
        const _: fn() = || {
            fn related<M: ::laravel::model::Model, N, R: ::laravel::model::Relation<M, Related = N>>(_: R) {}
            related::<OwnerModel, ResourceModel, _>(OwnerModel::#relation);
        };
    );
    let ran_fn = has_links.then(|| {
        quote! {
            /// Dispatches `ActionRan` for the link that the action named `action` made of `record`, with what
            /// it changed since `before`, and keeps the version that it left `record` at, by the related
            /// resource's rule, inside its transaction, for an undoable run's undo.
            async fn ran(
                scope: Scope<'_>,
                user: &#user,
                action: &str,
                before: &ResourceModel,
                record: &ResourceModel,
            ) -> ::laravel::Result<()> {
                let slug = scope.related.identity().slug();
                let key = key_value(record)?;
                let before = ::halogen::ErasedRecord::new(slug, before);
                let record = ::halogen::ErasedRecord::new(slug, record);
                ::halogen::macro_support::keep_undo_version(slug, &key, || scope.related.reads().record_version(&record)).await?;
                ::halogen::macro_support::dispatch_write(::halogen::macro_support::action_ran(
                    ::halogen::macro_support::written_by(user)?,
                    slug,
                    key,
                    related_title(scope, &record)?,
                    action,
                    related_changes(scope, &before, &record)?,
                ))
                .await
            }
        }
    });
    // The panel's resource of the related model, typed by the user, which nothing else in its calls
    // would infer for a manager generic over the user.
    let related_resource = quote! {
        ::halogen::macro_support::related_resource::<#user>(::core::any::TypeId::of::<ResourceModel>()).await?
    };
    // A bound manager is the related resource's records under the owner record, which its declared resource answers.
    let bound_resource = resource::resource_impl::delegated(&quote!(Bound<'_>), user, &quote!(&self.resource), None);
    let items = quote! {
        type OwnerModel = #owner;

        /// What `user` may see of an infolist on `record`. A relation manager has none, since its
        /// modals show the related resource's.
        async fn infolist_access(
            _: &::halogen::macro_support::DeclaredResource<'_, #user>,
            user: &#user,
            record: &::halogen::ErasedRecord<'_>,
            infolist: &::halogen::macro_support::InfolistSpec,
        ) -> ::laravel::Result<::halogen::entries::InfolistAccess> {
            infolist.access_to(::core::option::Option::Some(user), record).await
        }

        #owner_checks

        impl ::halogen::relation_manager::OwnedBy<OwnerModel> for #resource {
            type Related = #model;
            const RELATIONSHIP: &'static str = #relation_name;
        }

        // The built-in actions of the rows and the toolbar check their records under the related
        // resource's policy, which the panel holds.
        impl ::halogen::ModelResource for #resource {
            type Model = #model;
            type User = #user;

            async fn check(
                user: &#user,
                record: &ResourceModel,
                ability: ::halogen::RecordAbility,
            ) -> ::laravel::Result<::laravel::auth::Access> {
                let related = #related_resource;
                let record = ::halogen::ErasedRecord::new(related.identity().slug(), record);
                related.authorization().access(user, &record, ability).await
            }

            async fn check_create(user: &#user) -> ::laravel::Result<::laravel::auth::Access> {
                ::core::result::Result::Ok(::laravel::auth::Access::from(#related_resource.authorization().can_create(user).await?))
            }

            /// A manager's records open in its modals rather than on pages of their own.
            fn page_url(_page: ::halogen::ResourcePage<'_, ResourceModel>) -> ::laravel::Result<::std::string::String> {
                ::core::result::Result::Err(::laravel::abort(404))
            }

            async fn delete(user: &#user, record: &ResourceModel) -> ::laravel::Result<()> {
                let related = #related_resource;
                delete_record(related.identity().slug(), user, ::core::clone::Clone::clone(record)).await
            }
        }

        impl ::halogen::macro_support::ManagesRelation<#user> for #resource {
            fn relationship(&self) -> &'static str {
                #relation_name
            }

            fn owner_model(&self) -> ::core::any::TypeId {
                ::core::any::TypeId::of::<OwnerModel>()
            }

            fn related_model(&self) -> ::halogen::macro_support::ModelType {
                ::halogen::macro_support::ModelType::of::<ResourceModel>()
            }

            fn problems(&self) -> &[::std::string::String] {
                &self.parts.problems
            }

            fn title(&self) -> ::std::string::String {
                self.parts.labels.navigation_label.text()
            }

            fn icon(&self) -> ::core::option::Option<::halogen::Icon> {
                #navigation_icon
            }

            fn has_badge(&self) -> bool {
                #has_badge
            }

            fn has_visibility(&self) -> bool {
                #has_visibility
            }

            fn declared_actions(&self) -> ::std::vec::Vec<::halogen::schema::Action> {
                ::halogen::macro_support::declared_actions(&[
                    self.parts.record_actions.to_schema(),
                    self.parts.toolbar_actions.to_schema(),
                ])
            }

            fn form(&self) -> ::core::option::Option<&::halogen::macro_support::FormSpec> {
                ::core::option::Option::Some(&self.parts.form)
            }

            fn modal_forms(&self) -> ::std::vec::Vec<(&str, &::halogen::macro_support::FormSpec)> {
                self.parts.modal_forms()
            }

            fn filter_forms(&self) -> ::std::vec::Vec<(&str, &::halogen::macro_support::FormSpec)> {
                self.parts.table.filter_forms()
            }

            fn owner_actions(&self) -> ::core::option::Option<&::halogen::macro_support::ActionsSpec<#user>> {
                ::core::option::Option::Some(self.header_actions.owner_actions())
            }

            fn header_order(&self) -> &[::std::string::String] {
                self.header_actions.order()
            }

            fn link_actions(&self) -> ::std::vec::Vec<&'static str> {
                ::halogen::macro_support::link_actions(
                    self.header_actions.contains(::halogen::relation_manager::ManagerAction::Attach),
                    self.header_actions.contains(::halogen::relation_manager::ManagerAction::Associate),
                    &[self.parts.record_actions.to_schema(), self.parts.toolbar_actions.to_schema()],
                )
            }

            #join_row_input

            fn list_abilities<'p>(&'p self, list: &mut ::halogen::macro_support::AbilityList<'p, #user>) {
                self.parts.list_abilities(list)
            }

            fn related_links(&self) -> ::std::vec::Vec<(&'static str, ::halogen::macro_support::ModelType)> {
                ::halogen::macro_support::related_links(&self.parts.table, model_facts())
            }

            fn peeks(&self) -> ::std::vec::Vec<::halogen::macro_support::RelatedPeek<'_>> {
                ::halogen::macro_support::related_peeks(&self.parts.table, model_facts())
            }

            fn importer(&self) -> ::core::option::Option<&::halogen::import::Importer> {
                self.parts.import.as_ref()
            }

            fn has_imported_rows_table(&self) -> ::halogen::macro_support::BoxFuture<'_, bool> {
                ::halogen::macro_support::has_imported_rows_table(model_facts())
            }

            fn imported_rows_connection(&self) -> ::core::option::Option<&'static str> {
                <ResourceModel as ::laravel::model::Model>::META.connection
            }

            fn prune_imported_rows<'a>(&'a self, imports: &'a [::std::string::String]) -> ::halogen::macro_support::BoxFuture<'a, ()> {
                ::halogen::macro_support::prune_imported_rows(model_facts(), imports)
            }

            fn has_export(&self) -> bool {
                self.parts.export.is_some()
            }

            fn export_file_disk(&self) -> ::core::option::Option<&str> {
                self.parts.export.as_ref().and_then(::halogen::macro_support::ExportSpec::file_disk_name)
            }

            fn has_queued_export(&self) -> bool {
                self.parts.export.as_ref().is_some_and(::halogen::macro_support::ExportSpec::can_queue)
            }

            fn bind<'a>(
                &'a self,
                owner: &::halogen::ErasedRecord<'_>,
                ::halogen::macro_support::RelatedResource { resource: related, parent }:
                    ::halogen::macro_support::RelatedResource<'a, #user>,
            ) -> ::laravel::Result<::std::boxed::Box<dyn ::halogen::macro_support::BoundRelation<#user> + 'a>> {
                let owner_path = ::std::string::String::from(owner.resource());
                let owner: &OwnerModel = owner.downcast_ref()?;
                let typed = ::std::sync::Arc::new(Typed {
                    manager: self,
                    owner: ::core::clone::Clone::clone(owner),
                    owner_path,
                    related,
                    parent,
                    join_row: #join_row_value,
                });
                ::core::result::Result::Ok(::std::boxed::Box::new(Bound {
                    typed: ::std::sync::Arc::clone(&typed),
                    resource: ::halogen::macro_support::DeclaredResource::related(&self.parts, typed, related),
                }))
            }
        }

        /// The manager bound to its owner record, a resource of the owner's related records.
        struct Bound<'a> {
            typed: ::std::sync::Arc<Typed<'a>>,
            resource: ::halogen::macro_support::DeclaredResource<'a, #user>,
        }

        #bound_resource

        /// The manager's typed code, over its owner record and the related model's resource.
        struct Typed<'a> {
            manager: &'a #resource,
            owner: OwnerModel,
            /// The path of the owner's resource under the panel.
            owner_path: ::std::string::String,
            related: &'a dyn ::halogen::Resource<#user>,
            /// The resource that the related one nests under.
            parent: ::core::option::Option<&'a dyn ::halogen::Resource<#user>>,
            /// The join row that the manager's form edits beside each record, for a relation that has one.
            join_row: ::core::option::Option<::halogen::macro_support::JoinRowValue>,
        }

        impl Typed<'_> {
            fn current_scope(&self) -> Scope<'_> {
                Scope {
                    manager: self.manager,
                    owner: &self.owner,
                    owner_path: &self.owner_path,
                    related: self.related,
                    parent: self.parent,
                }
            }
        }

        /// The manager, its owner record and the related model's resource, through which it reaches its
        /// records. It is `Copy` by hand rather than by derive, which would bound a manager's user
        /// parameter by `Copy` too.
        struct Scope<'a> {
            manager: &'a #resource,
            owner: &'a OwnerModel,
            owner_path: &'a str,
            related: &'a dyn ::halogen::Resource<#user>,
            parent: ::core::option::Option<&'a dyn ::halogen::Resource<#user>>,
        }

        impl ::core::clone::Clone for Scope<'_> {
            fn clone(&self) -> Self {
                *self
            }
        }

        impl ::core::marker::Copy for Scope<'_> {}

        #tell_links

        // The relation's query: a model query for a relation through a foreign key, and the query
        // that a `ManyToMany` derefs to for a `#[belongs_to_many]` relation, told apart by its type.
        struct Managed<Q>(Q);

        trait ThroughJoinTable {
            fn related_query(&self) -> ::laravel::db::Builder<ResourceModel>;
        }

        impl<J> ThroughJoinTable for Managed<::laravel::model::ManyToMany<OwnerModel, ResourceModel, J>> {
            fn related_query(&self) -> ::laravel::db::Builder<ResourceModel> {
                ::core::clone::Clone::clone(&*self.0)
            }
        }

        trait ThroughForeignKey {
            fn related_query(&self) -> ::laravel::db::Builder<ResourceModel>;
        }

        impl ThroughForeignKey for &Managed<::laravel::db::Builder<ResourceModel>> {
            fn related_query(&self) -> ::laravel::db::Builder<ResourceModel> {
                ::core::clone::Clone::clone(&self.0)
            }
        }

        /// The owner's related records.
        fn related_query(owner: &OwnerModel) -> ::laravel::db::Builder<ResourceModel> {
            (&Managed(OwnerModel::#relation(owner))).related_query()
        }

        // A `#[belongs_to_many]` relation's join row, which its manager's join-row columns show, told
        // apart from a relation without one as `Managed` tells the relation's query apart.
        trait HasJoinRow {
            fn join_row(&self) -> ::core::option::Option<::core::any::TypeId>;
        }

        impl<J: ::laravel::model::JoinRow> HasJoinRow
            for Managed<::core::marker::PhantomData<::laravel::model::ManyToMany<OwnerModel, ResourceModel, J>>>
        {
            fn join_row(&self) -> ::core::option::Option<::core::any::TypeId> {
                ::core::option::Option::Some(::core::any::TypeId::of::<J>())
            }
        }

        trait HasNoJoinRow {
            fn join_row(&self) -> ::core::option::Option<::core::any::TypeId> {
                ::core::option::Option::None
            }
        }

        impl<Q> HasNoJoinRow for &Managed<Q> {}

        /// The `TypeId` of the relation's join row, for a `#[belongs_to_many]` relation with one.
        fn join_row() -> ::core::option::Option<::core::any::TypeId> {
            fn managed<R>(_: fn(&OwnerModel) -> R) -> Managed<::core::marker::PhantomData<R>> {
                Managed(::core::marker::PhantomData)
            }
            (&managed(OwnerModel::#relation)).join_row()
        }

        // A `#[has_many_through]` relation, which reaches its records through another model and only
        // reads, told apart from the others by its field's type.
        struct Loaded<T>(::core::marker::PhantomData<T>);

        trait ReachesThrough {
            fn is_through(&self) -> bool {
                true
            }
        }

        impl<N> ReachesThrough for Loaded<::laravel::model::HasManyThrough<N>> {}

        trait ReachesDirectly {
            fn is_through(&self) -> bool {
                false
            }
        }

        impl<T> ReachesDirectly for &Loaded<T> {}

        /// Whether the relation is a `#[has_many_through]`, whose records the manager lists and creates,
        /// attaches or associates none of.
        fn is_through() -> bool {
            fn loaded<T>(_: for<'a> fn(&'a OwnerModel) -> &'a T) -> Loaded<T> {
                Loaded(::core::marker::PhantomData)
            }
            (&loaded(|owner| &owner.#relation)).is_through()
        }

        trait ReadsJoinRows {
            fn join_rows(
                &self,
                keys: ::std::vec::Vec<RouteKey>,
            ) -> ::halogen::macro_support::BoxFuture<'static, ::std::collections::BTreeMap<::std::string::String, Value>>;
        }

        impl<J: ::laravel::model::JoinRow + ::halogen::json::Serialize> ReadsJoinRows
            for Managed<::laravel::model::ManyToMany<OwnerModel, ResourceModel, J>>
        {
            fn join_rows(
                &self,
                keys: ::std::vec::Vec<RouteKey>,
            ) -> ::halogen::macro_support::BoxFuture<'static, ::std::collections::BTreeMap<::std::string::String, Value>> {
                let joined = ::core::clone::Clone::clone(&self.0).joined();
                ::std::boxed::Box::pin(async move {
                    let rows = joined.query(|query| query.filter(model_facts().route_key_column().is_in(keys))).get().await?;
                    let mut join_rows = ::std::collections::BTreeMap::new();
                    for row in &rows {
                        let join_row = ::halogen::macro_support::to_wire(::halogen::json::to_value(&row.join)?);
                        join_rows.insert(route_key_of(&row.model)?, join_row);
                    }
                    ::core::result::Result::Ok(join_rows)
                })
            }
        }

        trait ReadsNoJoinRows {
            fn join_rows(
                &self,
                keys: ::std::vec::Vec<RouteKey>,
            ) -> ::halogen::macro_support::BoxFuture<'static, ::std::collections::BTreeMap<::std::string::String, Value>> {
                let _ = keys;
                ::std::boxed::Box::pin(async { ::core::result::Result::Ok(::std::collections::BTreeMap::new()) })
            }
        }

        impl<Q> ReadsNoJoinRows for &Managed<Q> {}

        /// The owner's related records that the related resource gives the user.
        fn scoped<'u>(
            user: impl ::core::convert::Into<::core::option::Option<&'u #user>>,
            scope: Scope<'_>,
        ) -> ::laravel::db::Builder<ResourceModel> {
            in_reach(user, scope, ::halogen::ModelQuery::new(related_query(scope.owner))).downcast()
        }

        /// Those of `query` that the related resource gives the user, under the owner or another parent
        /// that they reach for a nested one.
        fn in_reach<'u>(
            user: impl ::core::convert::Into<::core::option::Option<&'u #user>>,
            scope: Scope<'_>,
            query: ::halogen::ModelQuery,
        ) -> ::halogen::ModelQuery {
            let related = scope.related.authorization();
            match scope.parent {
                ::core::option::Option::Some(parent) => {
                    let owner = ::halogen::ErasedRecord::new(parent.identity().slug(), scope.owner);
                    related.scope_under(user.into(), query, parent, &owner)
                }
                ::core::option::Option::None => related.scope(user.into(), query),
            }
        }

        /// What the related resource's policy says of `ability` on `record`. A relation manager
        /// serves no guest, whom it denies.
        async fn allows<'u>(
            scope: Scope<'_>,
            user: impl ::core::convert::Into<::core::option::Option<&'u #user>>,
            record: &ResourceModel,
            ability: ::halogen::RecordAbility,
        ) -> ::laravel::Result<::laravel::auth::Access> {
            match user.into() {
                ::core::option::Option::Some(user) => {
                    let record = ::halogen::ErasedRecord::new(scope.related.identity().slug(), record);
                    scope.related.authorization().access(user, &record, ability).await
                }
                ::core::option::Option::None => ::core::result::Result::Ok(::laravel::auth::Access::from(false)),
            }
        }

        #attach_fn
        #detach_fn
        #join_row_fns
        #link_fns
        #refuse_locked_fn
        #linkable_fn

        /// What a run changed in `record` since `before`, as the related resource's write events
        /// carry it (D25): the columns of its form, so that a run in the manager reports, and undoes,
        /// what the same run on the resource's own rows does.
        fn related_changes(
            scope: Scope<'_>,
            before: &::halogen::ErasedRecord<'_>,
            record: &::halogen::ErasedRecord<'_>,
        ) -> ::laravel::Result<::std::vec::Vec<::halogen::events::FieldChange>> {
            match scope.related.writes() {
                ::core::option::Option::Some(writes) => writes.changes(before, record),
                ::core::option::Option::None => ::halogen::macro_support::changes(
                    model_facts(),
                    write_facts(),
                    passwords(),
                    ::core::option::Option::Some(before),
                    ::core::option::Option::Some(record),
                ),
            }
        }

        fn related_title(
            scope: Scope<'_>,
            record: &::halogen::ErasedRecord<'_>,
        ) -> ::laravel::Result<::core::option::Option<::std::string::String>> {
            match scope.related.writes() {
                ::core::option::Option::Some(writes) => writes.title(record),
                ::core::option::Option::None => reported_title(record),
            }
        }

        #ran_fn

        impl ::halogen::macro_support::BoundRelation<#user> for Bound<'_> {
            fn badge(&self) -> ::halogen::macro_support::BoxFuture<'_, ::core::option::Option<::halogen::Badge>> {
                #badge_call
            }

            fn is_visible(&self, user: &#user) -> bool {
                #visible_call
            }

            fn header_actions_for<'a>(
                &'a self,
                user: &'a #user,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::std::vec::Vec<::halogen::schema::ActionItem>> {
                ::std::boxed::Box::pin(async move {
                    let mut items = ::std::vec::Vec::new();
                    let related = self.typed.related;
                    let authorization = ::halogen::macro_support::ResourceCapabilities::<#user>::authorization(&self.resource);
                    for entry in self.typed.manager.header_actions.iter() {
                        let allowed = match entry.action() {
                            ::halogen::relation_manager::ManagerAction::Create => related.authorization().can_create(user).await?,
                            ::halogen::relation_manager::ManagerAction::Export => {
                                authorization.can(user, ::halogen::ResourceAbility::Export).await?
                            }
                            ::halogen::relation_manager::ManagerAction::Import => {
                                authorization.can(user, ::halogen::ResourceAbility::Import).await?
                            }
                            _ => related.authorization().can_view_any(::core::option::Option::Some(user)).await?,
                        };
                        if allowed {
                            let mut schema = entry.to_schema(
                                &self.resource.labels.model_label.text(),
                                &self.resource.labels.plural_model_label.text(),
                                #title_option,
                            );
                            #join_row_schema
                            items.push(::halogen::schema::ActionItem::from(schema));
                        }
                    }
                    ::core::result::Result::Ok(items)
                })
            }

            fn link<'a>(
                &'a self,
                user: &'a #user,
                action: &'a str,
                keys: &'a [::std::string::String],
                input: &'a ::halogen::macro_support::RunInput,
            ) -> ::halogen::macro_support::BoxFuture<'a, ()> {
                #link
            }

            fn linkable<'a>(
                &'a self,
                user: &'a #user,
                action: &'a str,
                search: ::core::option::Option<&'a str>,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::std::vec::Vec<::halogen::schema::SelectOption>> {
                #linkable
            }

            fn linkable_table<'a>(
                &'a self,
                user: &'a #user,
                action: &'a str,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::macro_support::Narrowing> {
                #linkable_table
            }

            fn add_join_rows<'a>(
                &'a self,
                user: &'a #user,
                records: &'a mut Value,
            ) -> ::halogen::macro_support::BoxFuture<'a, ()> {
                ::std::boxed::Box::pin(async move {
                    // The table as the user sees it, which a join-row column's `visible_for` decides.
                    let table = ::halogen::macro_support::table_for(&self.resource.table, ::core::option::Option::Some(user)).await?;
                    if !table.iter_columns().any(|column| column.join_row_type().is_some()) {
                        return ::core::result::Result::Ok(());
                    }
                    let route_key_name = <ResourceModel as ::laravel::model::Model>::META.route_key;
                    let keys: ::std::vec::Vec<RouteKey> = ::halogen::macro_support::page_keys(records, route_key_name)
                        .iter()
                        .filter_map(|key| ::halogen::macro_support::parse_key(key).ok())
                        .collect();
                    let join_rows = (&Managed(OwnerModel::#relation(&self.typed.owner))).join_rows(keys).await?;
                    ::halogen::macro_support::add_join_rows(records, route_key_name, &table, &join_rows);
                    ::core::result::Result::Ok(())
                })
            }
        }
    };

    Ok(Kind {
        items,
        construction: Construction {
            items: TokenStream::new(),
            parts: quote! {
                record_actions,
                toolbar_actions,
                index_actions: ::core::default::Default::default(),
                create_actions: ::core::default::Default::default(),
                edit_actions: ::core::default::Default::default(),
                view_actions: ::core::default::Default::default(),
                hidden_actions: ::core::default::Default::default(),
                relation_managers: ::std::vec::Vec::new(),
                header_widgets: ::std::vec::Vec::new(),
                footer_widgets: ::std::vec::Vec::new(),
                sub_navigation: ::std::vec::Vec::new(),
                ai: ::core::default::Default::default(),
                api: ::core::default::Default::default(),
                program: ::halogen::macro_support::program_exposure(),
            },
            policy: quote!(::core::option::Option::None),
            construct: quote!(Self {
                parts: ::std::sync::Arc::new(parts.placed()),
                header_actions,
                #join_row_field
            }),
            boot_checks: quote! {
                #join_row_construct
                #dissociate_check
                let join_row = join_row();
                for column in table.iter_columns() {
                    let ::core::option::Option::Some(shown) = column.join_row_type() else {
                        continue;
                    };
                    if join_row != ::core::option::Option::Some(shown) {
                        problems.push(::std::format!(
                            "{} can't show `{}` of a join row: its relation `{}` has no join row of that type. Name \
                             the join row in the relation, as in `BelongsToMany<Category, Beat>`",
                            ::core::stringify!(#resource),
                            column.name(),
                            #relation_name,
                        ));
                    }
                    let shares_name = <ResourceModel as ::laravel::model::Model>::META
                        .columns
                        .iter()
                        .any(|field| field.name == column.name());
                    if shares_name {
                        problems.push(::std::format!(
                            "{} can't show `{}` of a join row: its related model has a column of that name, which the \
                             record already carries",
                            ::core::stringify!(#resource),
                            column.name(),
                        ));
                    }
                }
                problems.extend(::halogen::macro_support::form_actions_problem(
                    &form,
                    &::std::format!("{}'s form", ::core::stringify!(#resource)),
                ));
            },
        },
        typed: TypedCode {
            name: quote!(Typed<'_>),
            methods: quote! {
                fn join_row(&self) -> ::core::option::Option<&::halogen::macro_support::JoinRowValue> {
                    self.join_row.as_ref()
                }

                // A manager's records open in its modals, under the related resource's pages.
                fn find<'a>(
                    &'a self,
                    slug: &'a str,
                    user: &'a #user,
                    key: &'a str,
                    locked: bool,
                ) -> ::halogen::macro_support::BoxFuture<'a, ::halogen::ErasedRecord<'static>> {
                    let _ = (slug, user, key, locked);
                    ::std::boxed::Box::pin(async { ::core::result::Result::Err(::laravel::abort(404)) })
                }
            },
            scope: quote! {
                let key = model_facts().key_column();
                let reached = scoped(user, scope).select_column(::core::clone::Clone::clone(&key));
                ::halogen::ModelQuery::new(query.downcast::<ResourceModel>().filter(key.is_in(reached)))
            },
            doctor: quote!({
                let _ = resource;
                ::core::option::Option::None
            }),
        },
        related_methods: engine_methods,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_manager_lists_its_actions_and_leaves_their_jobs_to_the_notification_store() {
        let manager = quote!(
            impl halogen::RelationManagerHooks for PostsRelationManager {
                fn form(form: Form<Post>) -> Form<Post> {
                    form
                }

                fn table(table: Table<Post>) -> Table<Post> {
                    table
                }
            }
        );
        let expanded = expand(quote!(relationship = User::posts), manager).unwrap().to_string();
        assert!(!expanded.contains("QueuedRun"), "{expanded}");
        assert!(
            expanded.contains("fn declared_actions (& self)"),
            "the boot asks the manager for its actions: {expanded}"
        );
    }

    #[test]
    fn an_attach_writes_the_join_row_that_its_form_fills() {
        let manager = quote!(
            impl halogen::RelationManagerHooks for BeatsRelationManager {
                fn form(form: Form<Category>) -> Form<Category> {
                    form
                }

                fn table(table: Table<Category>) -> Table<Category> {
                    table
                }

                fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
                    actions.add::<AttachAction>()
                }

                fn join_row_form(form: Form<Beat>) -> Form<Beat> {
                    form.components((Toggle::new(Beat::lead_editor), DatePicker::new(Beat::since)))
                }
            }
        );
        let expanded = expand(
            quote!(relationship = User::categories, record_title_attribute = Category::name),
            manager,
        )
        .unwrap()
        .to_string();
        assert!(
            expanded.contains("relation (owner) . attach ((record , values))"),
            "{expanded}"
        );
        assert!(
            expanded.contains("take (& mut values , < Beat > :: lead_editor)"),
            "{expanded}"
        );
        assert!(expanded.contains("row = row . since (value)"), "{expanded}");
        assert!(
            expanded.contains("values . finish () ?"),
            "a value that doesn't decode is its field's error: {expanded}"
        );
        assert!(
            expanded.contains("< Beat > :: lead_editor . name ()"),
            "the boot check refuses a field of a column that the body doesn't name: {expanded}"
        );
        assert!(
            expanded.contains("join_row_form : :: halogen :: macro_support :: FormSpec"),
            "{expanded}"
        );
        assert!(expanded.contains("type Owner = User ;"), "{expanded}");
        assert!(expanded.contains("type JoinRow = Beat ;"), "{expanded}");
        assert!(
            expanded.contains("& toolbar_actions , & [:: halogen :: schema :: BuiltinActionName :: Attach]"),
            "the boot check refuses an action whose write isn't compiled: {expanded}"
        );
    }

    #[test]
    fn a_join_row_form_needs_an_attach() {
        let manager = quote!(
            impl halogen::RelationManagerHooks for BeatsRelationManager {
                fn form(form: Form<Category>) -> Form<Category> {
                    form
                }

                fn table(table: Table<Category>) -> Table<Category> {
                    table
                }

                fn join_row_form(form: Form<Beat>) -> Form<Beat> {
                    form
                }
            }
        );
        let error = expand(quote!(relationship = User::categories), manager)
            .unwrap_err()
            .to_string();
        assert!(
            error.starts_with("`join_row_form` fills the join rows that `AttachAction` writes"),
            "{error}"
        );
    }

    fn issues_manager(actions: TokenStream) -> TokenStream {
        quote!(
            impl halogen::RelationManagerHooks for IssuesRelationManager {
                fn form(form: Form<Issue>) -> Form<Issue> {
                    form
                }

                fn table(table: Table<Issue>) -> Table<Issue> {
                    table
                }

                #actions
            }
        )
    }

    #[test]
    fn a_morph_many_manager_points_the_records_morph_to_relation_at_the_owner() {
        let manager = issues_manager(quote!(
            fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
                actions.add::<AssociateAction>()
            }

            fn record_actions(actions: Actions<Self>) -> Actions<Self> {
                actions.add::<DissociateAction>()
            }
        ));
        let expanded = expand(
            quote!(
                relationship = Post::issues,
                morph_to = Issue::lead,
                record_title_attribute = Issue::subject
            ),
            manager,
        )
        .unwrap()
        .to_string();
        assert!(
            expanded.contains("record . update () . lead (owner) . await ?"),
            "{expanded}"
        );
        assert!(
            expanded.contains(
                ". lead_type (cleared (ResourceModel :: lead_type) ?) . lead_id (cleared (ResourceModel :: lead_id) ?)"
            ),
            "a dissociate clears the type and the key together: {expanded}"
        );
        assert!(
            expanded.contains("impl < N > Linked for :: laravel :: model :: MorphMany < N >"),
            "the relation's field is checked to be a `#[morph_many]`: {expanded}"
        );
    }

    #[test]
    fn a_manager_names_one_link() {
        let error = expand(
            quote!(
                relationship = Post::issues,
                foreign_key = Issue::lead_id,
                morph_to = Issue::lead
            ),
            issues_manager(TokenStream::new()),
        )
        .unwrap_err()
        .to_string();
        assert!(
            error.starts_with("`foreign_key` and `morph_to` both name what relates a record to the owner"),
            "{error}"
        );
    }

    #[test]
    fn a_morph_to_names_a_relation_of_the_related_model() {
        let error = expand(
            quote!(relationship = Post::issues, morph_to = Post::lead),
            issues_manager(TokenStream::new()),
        )
        .unwrap_err()
        .to_string();
        assert!(
            error.starts_with("`morph_to` is the `#[morph_to]` relation of `Issue`"),
            "{error}"
        );
    }

    #[test]
    fn an_associate_asks_for_the_link_of_either_kind() {
        let manager = issues_manager(quote!(
            fn header_actions(actions: HeaderActions<Self>) -> HeaderActions<Self> {
                actions.add::<AssociateAction>()
            }
        ));
        let error = expand(
            quote!(relationship = Post::issues, record_title_attribute = Issue::subject),
            manager,
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("`morph_to = Issue::commentable`"), "{error}");
    }

    #[test]
    fn a_through_manager_creates_nothing_by_default() {
        let expanded = expand(
            quote!(relationship = Category::comments),
            issues_manager(TokenStream::new()),
        )
        .unwrap()
        .to_string();
        assert!(
            expanded.contains("impl < N > ReachesThrough for Loaded < :: laravel :: model :: HasManyThrough < N >>"),
            "{expanded}"
        );
        assert!(
            expanded.contains(
                "if is_through () { actions } else { actions . add :: < :: halogen :: action :: CreateAction > () }"
            ),
            "{expanded}"
        );
    }
}
