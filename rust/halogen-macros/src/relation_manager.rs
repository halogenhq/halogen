use halogen_schema::names;
use proc_macro2::{Span, TokenStream};
use quote::{quote, quote_spanned};
use syn::ext::IdentExt;
use syn::meta::ParseNestedMeta;
use syn::parse::Parser;
use syn::visit::{self, Visit};
use syn::{Expr, ExprLit, GenericArgument, Ident, ImplItem, ItemImpl, Lit, LitBool, LitStr, Path, PathArguments, Type};

use crate::args::Args;
use crate::resource::mode::Mode;
use crate::resource::{self, Context};

/// What a relation manager adds to a resource of its related model: the relation it manages, and
/// the built-in actions whose code depends on the relation's kind.
pub(crate) struct Manager {
    /// The model that owns the related records: `User` in `User::posts`.
    pub owner: Path,
    /// The relation: `posts`.
    pub relation: Ident,
    /// The related model's column that holds the owner's key, which associating and dissociating
    /// write: `user_id` in `foreign_key = Post::user_id`.
    pub foreign_key: Option<Ident>,
    /// Where `header_actions`, `record_actions` and `toolbar_actions` name `AttachAction`,
    /// `DetachAction`, `AssociateAction` and `DissociateAction`, or their bulk variants, whose code
    /// only a relation of their kind compiles.
    pub uses: Uses,
    /// The tab's `badge` function, and whether it is `async`.
    pub badge: Option<(Ident, bool)>,
    /// The `is_visible` function, which shows the tab for some owners only.
    pub is_visible: Option<Ident>,
    /// The `join_row_form` function, whose fields `AttachAction`'s modal adds to fill each join row.
    pub join_row: Option<JoinRowForm>,
}

/// A manager's `fn join_row_form(form: Form<Beat>) -> Form<Beat>`: the join row, its model's name and
/// the columns that its body names, whose setters write the attached rows.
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

const USAGE: &str = "expected `#[halogen::relation_manager(relationship = User::posts)]`";

pub(crate) fn expand(args: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    let block: ItemImpl = syn::parse2(item)?;
    let (manager, _) = resource::generic_self_type(&block, "#[halogen::relation_manager]", "PostsRelationManager")?;
    let model = table_model(&block, manager)?;
    let (args, manager) = parse(args, model, &block)?;
    resource::generate(args, block, Some(manager))
}

/// The related model, which `table(table: Table<Post>)` names.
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

fn parse(tokens: TokenStream, model: Path, block: &ItemImpl) -> syn::Result<(Args, Manager)> {
    let (mut relationship, mut user, mut version, mut foreign_key): (Option<Path>, _, Option<Path>, Option<Path>) =
        (None, None, None, None);
    let mut input: Option<Path> = None;
    let (mut without_projection, mut without_version_check) = (false, false);
    let (mut icon, mut database_transactions) = (None, None);
    let mut labels: [(&str, Option<Expr>); 3] = [("label", None), ("model_label", None), ("plural_model_label", None)];
    let mut record_title_attribute: Option<Expr> = None;
    let parser = syn::meta::parser(|meta: ParseNestedMeta| {
        let set = |slot: &mut Option<Path>, meta: &ParseNestedMeta| -> syn::Result<()> {
            if slot.is_some() {
                return Err(meta.error("duplicate argument"));
            }
            *slot = Some(meta.value()?.parse()?);
            Ok(())
        };
        for (name, slot) in [
            ("relationship", &mut relationship),
            ("user", &mut user),
            ("version", &mut version),
            ("foreign_key", &mut foreign_key),
            ("input", &mut input),
        ] {
            if meta.path.is_ident(name) {
                return set(slot, &meta);
            }
        }
        if meta.path.is_ident("icon") {
            if icon.is_some() {
                return Err(meta.error("duplicate argument"));
            }
            let value: Expr = meta.value()?.parse()?;
            if let Expr::Lit(ExprLit { lit: Lit::Str(_), .. }) = value {
                return Err(syn::Error::new_spanned(
                    value,
                    "`icon` takes an `Icon`, such as `icon = Icon::Newspaper`",
                ));
            }
            icon = Some(value);
            return Ok(());
        }
        if meta.path.is_ident("record_title_attribute") {
            if record_title_attribute.is_some() {
                return Err(meta.error("duplicate argument"));
            }
            record_title_attribute = Some(meta.value()?.parse()?);
            return Ok(());
        }
        if meta.path.is_ident("database_transactions") {
            let value: LitBool = meta
                .value()?
                .parse()
                .map_err(|_| meta.error("`database_transactions` takes `true` or `false`"))?;
            database_transactions = Some(value.value);
            return Ok(());
        }
        for (name, flag) in [
            ("without_projection", &mut without_projection),
            ("without_version_check", &mut without_version_check),
        ] {
            if meta.path.is_ident(name) {
                if !meta.input.is_empty() && !meta.input.peek(syn::Token![,]) {
                    return Err(meta.error(format!("`{name}` takes no value")));
                }
                *flag = true;
                return Ok(());
            }
        }
        for (name, slot) in &mut labels {
            if meta.path.is_ident(name) {
                if slot.is_some() {
                    return Err(meta.error("duplicate argument"));
                }
                *slot = Some(meta.value()?.parse()?);
                return Ok(());
            }
        }
        Err(meta.error(
            "unknown argument; expected `relationship`, `user`, `label`, `icon`, `model_label`, `plural_model_label`, \
             `record_title_attribute`, `foreign_key`, `without_projection`, `database_transactions`, `version`, \
             `without_version_check` or `input`",
        ))
    });
    parser.parse2(tokens)?;

    let relationship =
        relationship.ok_or_else(|| syn::Error::new(Span::call_site(), format!("missing `relationship`: {USAGE}")))?;
    let mut owner = relationship.clone();
    let relation = match owner.segments.pop().map(|pair| pair.into_value()) {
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
    let foreign_key = match foreign_key {
        Some(column) => match &column.segments.iter().collect::<Vec<_>>()[..] {
            [.., model, column] if model.ident == *model_ident => Some(column.ident.clone()),
            _ => {
                return Err(syn::Error::new_spanned(
                    column,
                    format!(
                        "`foreign_key` is the column of `{model_ident}` that holds the owner's key, such as `{model_ident}::user_id`"
                    ),
                ));
            }
        },
        None => None,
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
    let badge = function("badge").map(|badge| (badge.sig.ident.clone(), badge.sig.asyncness.is_some()));
    let is_visible = match function("is_visible") {
        Some(visible) if visible.sig.asyncness.is_some() => {
            return Err(syn::Error::new_spanned(
                visible.sig.asyncness,
                "`is_visible` decides from the owner record alone, as its tab is listed, so it isn't `async`: \
                 `fn is_visible(owner: &User) -> bool`",
            ));
        }
        Some(visible) => Some(visible.sig.ident.clone()),
        None => None,
    };
    let join_row = function("join_row_form").map(join_row_form).transpose()?;
    if let (Some(join_row), None) = (&join_row, uses.attach) {
        return Err(syn::Error::new_spanned(
            &join_row.row,
            "`join_row_form` fills the join rows that `AttachAction` writes: add it to `header_actions`",
        ));
    }
    let [label, model_label, plural_model_label] = labels.map(|(_, value)| value);
    crate::args::check_labels(&model_label, &plural_model_label, None)?;
    let record_title_attribute = record_title_attribute
        .map(|column| crate::args::title_column(column, &model))
        .transpose()?;
    for (span, name) in [
        (uses.associate, "AssociateAction"),
        (uses.dissociate, "DissociateAction"),
    ] {
        if let (Some(span), None) = (span, &foreign_key) {
            return Err(syn::Error::new(
                span,
                format!(
                    "`{name}` writes the related records' foreign key: name it, as in \
                     `#[halogen::relation_manager(relationship = .., foreign_key = {model_ident}::user_id)]`"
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
        model_label,
        plural_model_label,
        navigation_label: Some(label.unwrap_or_else(|| {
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
        view: false,
        database_transactions,
        version,
        without_version_check,
        without_activity_log: false,
        discussions: false,
        max_content_width: None,
        without_sticky_form_actions: false,
        autosave: None,
        input,
        parent: None,
        parent_relationship: None,
        soft_deletes: None,
        simple: false,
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
            foreign_key,
            uses,
            badge,
            is_visible,
            join_row,
        },
    ))
}

/// Reads `fn join_row_form(form: Form<Beat>) -> Form<Beat>`: its join row, and the columns of the
/// join row that its body names as `Beat::since`.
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

/// Where `header_actions`, `record_actions` and `toolbar_actions` name the actions that depend on the
/// relation's kind.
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

/// A relation manager reaches the owner's related records that its related resource gives the user,
/// under that resource's policy, which the panel finds by the related model.
pub(crate) fn mode(args: &Args, context: &Context, manager: &Manager) -> syn::Result<Mode> {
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
        foreign_key,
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
                        form: &::halogen::form::Form<#row>,
                        user: &#user,
                        input: &::halogen::json::Map<::std::string::String, Value>,
                    ) -> ::laravel::Result<::laravel::model::JoinValues<#row>> {
                        fn take<T: ::halogen::form::FormValue>(
                            values: &mut ::halogen::macro_support::FormInput,
                            column: ::laravel::model::Column<#row, T>,
                        ) -> ::core::option::Option<T::Input> {
                            values.take::<T>(column.name())
                        }
                        let #mutable values = ::halogen::relation_manager::validate_join_row(form, user, input).await?;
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
    let foreign_key_fns = foreign_key.as_ref().map(|column| {
        quote_spanned!(column.span()=>
            /// Sets `record`'s foreign key to `value`, the owner's key, or `null`, as the column's type
            /// decodes it.
            async fn set_foreign_key(record: &mut ResourceModel, value: Value) -> ::laravel::Result<()> {
                fn decode<T: ::halogen::form::FormValue>(
                    _: ::laravel::model::Column<ResourceModel, T>,
                    value: Value,
                ) -> ::core::option::Option<T::Input> {
                    T::decode(value)
                }
                let value = decode(ResourceModel::#column, value).ok_or_else(|| ::laravel::abort(500))?;
                through(&ResourceModel::#column, record.update()).#column(value).await?;
                ::core::result::Result::Ok(())
            }

            /// Whether the foreign key's column holds `null`, which dissociating writes.
            fn is_nullable_foreign_key() -> bool {
                fn nullable<T: ::halogen::form::FormValue>(_: ::laravel::model::Column<ResourceModel, T>) -> bool {
                    T::NULLABLE
                }
                nullable(ResourceModel::#column)
            }
        )
    });
    let dissociate_check = uses.dissociate.map(|_| {
        quote! {
            if !is_nullable_foreign_key() {
                problems.push(::std::format!(
                    "{} can't dissociate a record: its foreign key holds no NULL. Make the column an `Option`, or \
                     remove `DissociateAction` and `DissociateBulkAction`",
                    ::core::stringify!(#resource),
                ));
            }
        }
    });
    let has_links = uses.attach.is_some() || uses.associate.is_some();
    let linkable_fn = has_links.then(|| {
        quote! {
            /// The records of the related resource's scope for `user` that the header's `action`, its
            /// `AttachAction` or `AssociateAction`, may link: those that the owner isn't related to
            /// yet, unless the action allows duplicates, as its `query_with` narrows them.
            fn linkable(
                user: &#user,
                scope: Scope<'_>,
                action: &::halogen::relation_manager::HeaderAction,
                options: &::halogen::macro_support::RecordOptions,
            ) -> ::laravel::Result<::laravel::db::Builder<ResourceModel>> {
                let meta = <ResourceModel as ::laravel::model::Model>::META;
                let key = ::std::format!("{}.{}", meta.table, meta.key.name());
                let mut related: ::laravel::db::Builder<ResourceModel> = scope
                    .related
                    .authorization()
                    .scope(::core::option::Option::Some(user), ::halogen::relation_manager::ModelQuery::new(ResourceModel::query()))
                    .downcast();
                if !action.allows_duplicates() {
                    related = related
                        .filter(!::laravel::db::col(&key).is_in(related_query(scope.owner).select_column(key)));
                }
                options.modify_query(related, user)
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
                        ::core::option::Option::Some(join_values(&self.join_row_form, user, input).await?)
                    }
                    _ => ::core::option::Option::None,
                };
            },
            quote!(, ::core::clone::Clone::clone(join_values.as_ref().ok_or_else(|| ::laravel::abort(500))?)),
        ),
        None => (quote!(let _ = input;), TokenStream::new()),
    };
    // An attach's modal holds the join-row form's fields below its select.
    let join_row_schema = join_row.as_ref().map(|_| {
        quote! {
            if entry.action() == ::halogen::relation_manager::ManagerAction::Attach {
                let (form, _) = self.join_row_form.schema_for(user).await?;
                schema.schema.get_or_insert_with(::std::vec::Vec::new).extend(form.components);
            }
        }
    });
    let (join_row_field, join_row_construct) = match join_row {
        Some(JoinRowForm { row, name, columns }) => (
            quote!(join_row_form: ::halogen::form::Form<#row>,),
            quote! {
                join_row_form: {
                    let form = Self::join_row_form(::halogen::form::Form::new());
                    problems.extend(::halogen::relation_manager::join_row_problems(
                        ::core::stringify!(#resource),
                        ::core::stringify!(#name),
                        &form,
                        &[#(<#row>::#columns.name()),*],
                    ));
                    form
                },
            },
        ),
        None => (TokenStream::new(), TokenStream::new()),
    };
    let link_arms = {
        let attach = uses.attach.map(|_| {
            quote! {
                ::halogen::relation_manager::ManagerAction::Attach => {
                    allows(scope, user, &record, ::halogen::RecordAbility::Update).await?.authorize()?;
                    #attach_call(scope.owner, &record #join_values).await?;
                }
            }
        });
        let associate = uses.associate.map(|_| {
            quote! {
                ::halogen::relation_manager::ManagerAction::Associate => {
                    allows(scope, user, &record, ::halogen::RecordAbility::Update).await?.authorize()?;
                    let key = ::halogen::json::to_value(scope.owner)?
                        [<OwnerModel as ::laravel::model::Model>::META.key.name()]
                        .clone();
                    set_foreign_key(&mut record, key).await?;
                }
            }
        });
        quote!(#attach #associate)
    };
    // The writes of the built-in actions that unlink a record from the owner, on the locked `record`
    // that the action authorized, by the action's name: each arm is `true` once it has unlinked it.
    let unlink_arms = {
        let detach = uses.detach.map(|_| {
            quote! {
                name if name == ::halogen::schema::BuiltinActionName::Detach.as_str() => {
                    detach(scope.owner, &record).await?;
                    true
                }
            }
        });
        let dissociate = uses.dissociate.map(|_| {
            quote! {
                name if name == ::halogen::schema::BuiltinActionName::Dissociate.as_str() => {
                    set_foreign_key(&mut record, Value::Null).await?;
                    true
                }
            }
        });
        quote!(#detach #dissociate)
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
        self.header_actions.iter().find(|candidate| {
            candidate.action().name() == action
                && candidate.action() != ::halogen::relation_manager::ManagerAction::Create
        })
    };
    let check_foreign_key = foreign_key.as_ref().map(|column| {
        quote! {
            let (_, access) = scope.related.schema().form_for(user).await?;
            if access.is_locked(::laravel::model::Column::name(&ResourceModel::#column)) {
                return ::core::result::Result::Err(::laravel::abort(403));
            }
        }
    });
    let link = if has_links {
        quote! {
            ::std::boxed::Box::pin(async move {
                let scope = self.current_scope();
                let entry = #find_link.ok_or_else(|| ::laravel::abort(404))?;
                let action = entry.action();
                if !scope.related.authorization().can_view_any(::core::option::Option::Some(user)).await? {
                    return ::core::result::Result::Err(::laravel::abort(403));
                }
                let options = entry.record_options(#title, ::core::option::Option::None);
                let meta = <ResourceModel as ::laravel::model::Model>::META;
                #join_values_let
                // A Precognition request is authorized as the run is, and stops before it links.
                if ::halogen::macro_support::is_precognitive() {
                    if action == ::halogen::relation_manager::ManagerAction::Associate {
                        #check_foreign_key
                    }
                    for key in keys {
                        let record = match ::halogen::macro_support::parse_key::<<ResourceModel as ::laravel::model::Model>::Key>(key) {
                            ::core::result::Result::Ok(key) => {
                                first(linkable(user, scope, entry, &options)?.filter(column(meta.key.name()).eq(key))).await?
                            }
                            ::core::result::Result::Err(_) => ::core::option::Option::None,
                        };
                        let ::core::option::Option::Some(record) = record else {
                            return ::core::result::Result::Err(
                                ::laravel::validation::InvalidInput::new()
                                    .with(::halogen::relation_manager::LINKED, "The selected record is invalid.")
                                    .into(),
                            );
                        };
                        allows(scope, user, &record, ::halogen::RecordAbility::Update).await?.authorize()?;
                    }
                    ::halogen::macro_support::stop_precognition()?;
                }
                transaction(#database_transactions, async || {
                    for key in keys {
                        let record = match ::halogen::macro_support::parse_key::<<ResourceModel as ::laravel::model::Model>::Key>(key) {
                            ::core::result::Result::Ok(key) => {
                                first(linkable(user, scope, entry, &options)?.filter(column(meta.key.name()).eq(key)).lock_for_update()).await?
                            }
                            ::core::result::Result::Err(_) => ::core::option::Option::None,
                        };
                        let ::core::option::Option::Some(mut record) = record else {
                            return ::core::result::Result::Err(
                                ::laravel::validation::InvalidInput::new()
                                    .with(::halogen::relation_manager::LINKED, "The selected record is invalid.")
                                    .into(),
                            );
                        };
                        let before = ::core::clone::Clone::clone(&record);
                        match action {
                            #link_arms
                            _ => {
                                let _ = &mut record;
                            }
                        }
                        ran(scope, user, action.name(), &before, &record).await?;
                    }
                    ::core::result::Result::Ok(())
                })
                .await
            })
        }
    } else {
        quote! {
            let _ = (user, action, keys, input, database_transactions);
            ::std::boxed::Box::pin(async { ::core::result::Result::Err(::laravel::abort(404)) })
        }
    };
    let linkable = if has_links {
        quote! {
            ::std::boxed::Box::pin(async move {
                let scope = self.current_scope();
                let entry = #find_link.ok_or_else(|| ::laravel::abort(404))?;
                if !scope.related.authorization().can_view_any(::core::option::Option::Some(user)).await? {
                    return ::core::result::Result::Err(::laravel::abort(403));
                }
                let options = entry.record_options(#title, search);
                let mut builder = linkable(user, scope, entry, &options)?;
                if let ::core::option::Option::Some(term) = options.search() {
                    let conditions = options
                        .search_columns()
                        .iter()
                        .map(|name| text_matches(&qualified(name), term, true, ::halogen::table::SearchMode::Contains))
                        .collect::<::laravel::Result<::std::vec::Vec<_>>>()?;
                    builder = builder.filter(::laravel::db::any(conditions));
                }
                let records = builder
                    .order_by(column(options.title()).order(::laravel::db::Direction::Asc))
                    .limit(options.limit())
                    .get()
                    .await?;
                record_options(&records, &options)
            })
        }
    } else {
        quote! {
            let _ = (user, action, search);
            ::std::boxed::Box::pin(async { ::core::result::Result::Err(::laravel::abort(404)) })
        }
    };

    let has_badge = manager.badge.is_some();
    let badge_call = match &manager.badge {
        Some((name, true)) => quote!(::std::boxed::Box::pin(#resource::#name(&self.owner))),
        Some((name, false)) => quote!(::std::boxed::Box::pin(async move { #resource::#name(&self.owner) })),
        None => quote!(::std::boxed::Box::pin(async {
            ::core::result::Result::Ok(::core::option::Option::None)
        })),
    };
    let has_visibility = manager.is_visible.is_some();
    let visible_call = match &manager.is_visible {
        Some(name) => quote!(#resource::#name(&self.owner)),
        None => quote!(true),
    };
    let owner_checks = quote_spanned!(relation.span()=>
        const _: fn() = || {
            fn is_model<T: ::laravel::model::Model>() {}
            is_model::<#owner>();
            fn related<M: ::laravel::model::Model, N, R: ::laravel::model::Relation<M, Related = N>>(_: R) {}
            related::<OwnerModel, ResourceModel, _>(OwnerModel::#relation);
        };
    );
    // An action in the rows or the toolbar that changes a record needs the related policy's `update`
    // on it, beside its own `authorize`.
    let bulk_allows = quote! {
        (!::halogen::relation_manager::needs_update(run.name())
            || allows(scope, user, &record, ::halogen::RecordAbility::Update).await?.allowed())
    };
    let bulk_items = resource::bulk::bulk_items(
        context,
        bulk_allows.clone(),
        quote! {
            let unlinked = match run.name() {
                #unlink_arms
                _ => false,
            };
            if !unlinked {
                trace.write(run.run(user, &mut record)).await?;
            }
        },
        title_option.clone(),
        resource::bulk::RunReport {
            version: quote!(
                scope
                    .related
                    .reads()
                    .record_version(&::halogen::ErasedRecord::new(scope.related.identity().slug(), record))
            ),
            changes: quote!(related_changes(scope, before, record)?),
        },
    );
    // The panel's resource of the related model, typed by the user, which nothing else in its calls
    // would infer for a manager generic over the user.
    let related_resource = quote! {
        ::halogen::relation_manager::related_resource::<#user>(::core::any::TypeId::of::<ResourceModel>()).await?
    };
    let items = quote! {
        type OwnerModel = #owner;

        /// What `user` may see of an infolist on `model`. A relation manager has none, since its
        /// modals show the related resource's.
        async fn infolist_access(
            _: &#resource,
            user: &#user,
            model: &ResourceModel,
            infolist: &::halogen::entries::Infolist<ResourceModel>,
        ) -> ::laravel::Result<::halogen::entries::InfolistAccess> {
            infolist.access_to(::core::option::Option::Some(user), model).await
        }

        #owner_checks

        impl ::halogen::relation_manager::OwnedBy<OwnerModel> for #resource {
            type Related = #model;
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
                delete_record(related.identity().slug(), user, ::core::clone::Clone::clone(record), ::core::option::Option::None).await
            }
        }

        impl ::halogen::relation_manager::ManagesRelation<#user> for #resource {
            fn relationship(&self) -> &'static str {
                #relation_name
            }

            fn owner_model(&self) -> ::core::any::TypeId {
                ::core::any::TypeId::of::<OwnerModel>()
            }

            fn related_model(&self) -> ::core::any::TypeId {
                ::core::any::TypeId::of::<ResourceModel>()
            }

            fn problems(&self) -> &[::std::string::String] {
                &self.problems
            }

            fn label(&self) -> ::std::string::String {
                self.labels.navigation_label.text()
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

            fn queued_actions(&self) -> ::std::vec::Vec<::std::string::String> {
                ::halogen::macro_support::queued_actions(&[
                    self.record_actions.to_schema(),
                    self.toolbar_actions.to_schema(),
                ])
            }

            fn importer(&self) -> ::core::option::Option<&::halogen::import::Importer> {
                self.import.as_ref().map(::halogen::import::ImportAction::importer)
            }

            fn has_imported_rows_table(&self) -> ::halogen::macro_support::BoxFuture<'_, bool> {
                ::std::boxed::Box::pin(async move {
                    connection()?.schema().has_table(::halogen::import::IMPORTED_ROWS_TABLE).await
                })
            }

            fn imported_rows_connection(&self) -> ::core::option::Option<&'static str> {
                <ResourceModel as ::laravel::model::Model>::META.connection
            }

            fn prune_imported_rows<'a>(&'a self, before: &'a str) -> ::halogen::macro_support::BoxFuture<'a, ()> {
                ::std::boxed::Box::pin(async move {
                    connection()?
                        .table(::halogen::import::IMPORTED_ROWS_TABLE)
                        .filter(::laravel::db::col("import_id").lt(before))
                        .delete()
                        .await?;
                    ::core::result::Result::Ok(())
                })
            }

            fn export_file_disk(&self) -> ::core::option::Option<&str> {
                self.export.as_ref().and_then(::halogen::export::ExportAction::file_disk_name)
            }

            fn has_queued_export(&self) -> bool {
                self.export.as_ref().is_some_and(::halogen::export::ExportAction::can_queue)
            }

            fn bind<'a>(
                &'a self,
                owner: ::halogen::ErasedRecord<'static>,
                related: &'a dyn ::halogen::Resource<#user>,
            ) -> ::laravel::Result<::std::boxed::Box<dyn ::halogen::relation_manager::BoundRelation<#user> + 'a>> {
                ::core::result::Result::Ok(::std::boxed::Box::new(Bound {
                    manager: self,
                    owner: owner.downcast()?,
                    related,
                }))
            }
        }

        /// The manager bound to its owner record, a resource of the owner's related records.
        struct Bound<'a> {
            manager: &'a #resource,
            owner: OwnerModel,
            related: &'a dyn ::halogen::Resource<#user>,
        }

        impl ::core::ops::Deref for Bound<'_> {
            type Target = #resource;

            fn deref(&self) -> &#resource {
                self.manager
            }
        }

        impl Bound<'_> {
            fn current_scope(&self) -> Scope<'_> {
                Scope {
                    owner: &self.owner,
                    related: self.related,
                }
            }
        }

        /// The owner record and the related model's resource, through which a manager reaches its
        /// records. It is `Copy` by hand rather than by derive, which would bound a manager's user
        /// parameter by `Copy` too.
        struct Scope<'a> {
            owner: &'a OwnerModel,
            related: &'a dyn ::halogen::Resource<#user>,
        }

        impl ::core::clone::Clone for Scope<'_> {
            fn clone(&self) -> Self {
                *self
            }
        }

        impl ::core::marker::Copy for Scope<'_> {}

        /// What the related resource's policy says of exporting or importing its records through the
        /// manager.
        async fn exchange_access(
            user: &#user,
            scope: Scope<'_>,
            ability: ::halogen::ResourceAbility,
            is_update_only: bool,
        ) -> ::laravel::Result<::laravel::auth::Access> {
            let allowed = scope.related.authorization().policy_allows(user, ability, is_update_only).await?;
            ::core::result::Result::Ok(::laravel::auth::Access::from(allowed))
        }

        // The relation's query: a model query for a relation through a foreign key, and the query
        // that a `ManyToMany` derefs to for a `#[belongs_to_many]` relation, told apart as `Lookup` is.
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
                    let route_key_name = <ResourceModel as ::laravel::model::Model>::META.route_key;
                    let rows = joined.query(|query| query.filter(column(route_key_name).is_in(keys))).get().await?;
                    let mut join_rows = ::std::collections::BTreeMap::new();
                    for row in &rows {
                        let join_row = ::halogen::macro_support::to_wire(::halogen::json::to_value(&row.join)?);
                        join_rows.insert(route_key(&to_json(&row.model)?)?, join_row);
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
            scope
                .related
                .authorization()
                .scope(user.into(), ::halogen::relation_manager::ModelQuery::new(related_query(scope.owner)))
                .downcast()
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
        #foreign_key_fns
        #linkable_fn

        /// What a run changed in `record` since `before`, as the related resource's write events
        /// carry it (D25): the columns of its form, so that a run in the manager reports, and undoes,
        /// what the same run on the resource's own rows does.
        fn related_changes(
            scope: Scope<'_>,
            before: &ResourceModel,
            record: &ResourceModel,
        ) -> ::laravel::Result<::std::vec::Vec<::halogen::events::FieldChange>> {
            match scope.related.writes() {
                ::core::option::Option::Some(writes) => {
                    let slug = scope.related.identity().slug();
                    writes.changes(&::halogen::ErasedRecord::new(slug, before), &::halogen::ErasedRecord::new(slug, record))
                }
                ::core::option::Option::None => changes(::core::option::Option::Some(before), ::core::option::Option::Some(record)),
            }
        }

        /// Dispatches `ActionRan` for the run of the action named `action` on `record`, with what it
        /// changed since `before`, and keeps the version that the run left `record` at, by the related
        /// resource's rule, inside its transaction, for an undoable run's undo: linking and unlinking
        /// a record is a run of an action too.
        async fn ran(
            scope: Scope<'_>,
            user: &#user,
            action: &str,
            before: &ResourceModel,
            record: &ResourceModel,
        ) -> ::laravel::Result<()> {
            let (panel, actor, origin) = ::halogen::macro_support::written_by(user)?;
            let slug = scope.related.identity().slug();
            let key = key_value(record)?;
            ::halogen::macro_support::keep_undo_version(slug, &key, || {
                scope.related.reads().record_version(&::halogen::ErasedRecord::new(slug, record))
            })?;
            ::laravel::event::dispatch(::halogen::events::ActionRan {
                panel,
                resource: ::std::string::String::from(slug),
                key,
                actor,
                origin,
                action: ::std::string::String::from(action),
                changes: related_changes(scope, before, record)?,
            })
            .await
        }

        /// Runs the host's `action` on `record`, which the user may run it on, and dispatches
        /// `ActionRan` with what the action changed in the form's columns.
        async fn run_record_action(
            scope: Scope<'_>,
            user: &#user,
            action: &::halogen::action::RecordAction<#resource>,
            record: &mut ResourceModel,
            input: Map<String, Value>,
            relationships: &::halogen::action::Relationships<'_, #user>,
        ) -> ::laravel::Result<::halogen::ActionResult> {
            let before = ::core::clone::Clone::clone(&*record);
            // A relation manager's modal uploads nothing, so its run stores no files.
            let (result, _) = action.run(user, record, input, relationships).await?;
            if result.is_pending_download() {
                return ::core::result::Result::Ok(result);
            }
            ran(scope, user, action.name(), &before, record).await?;
            ::core::result::Result::Ok(result)
        }

        #bulk_items

        impl ::halogen::relation_manager::BoundRelation<#user> for Bound<'_> {
            fn badge(&self) -> ::halogen::macro_support::BoxFuture<'_, ::core::option::Option<::halogen::Badge>> {
                #badge_call
            }

            fn is_visible(&self) -> bool {
                #visible_call
            }

            fn header_actions_for<'a>(
                &'a self,
                user: &'a #user,
            ) -> ::halogen::macro_support::BoxFuture<'a, ::std::vec::Vec<::halogen::schema::ActionItem>> {
                ::std::boxed::Box::pin(async move {
                    let mut items = ::std::vec::Vec::new();
                    for entry in self.header_actions.iter() {
                        let allowed = match entry.action() {
                            ::halogen::relation_manager::ManagerAction::Create => self.related.authorization().can_create(user).await?,
                            _ => self.related.authorization().can_view_any(::core::option::Option::Some(user)).await?,
                        };
                        if allowed {
                            let mut schema = entry.to_schema(
                                &self.labels.model_label.text(),
                                &self.labels.plural_model_label.text(),
                                #title_option,
                            );
                            #join_row_schema
                            items.push(::halogen::schema::ActionItem::from(schema));
                        }
                    }
                    let can = |ability| ::halogen::ResourceAuthorization::<#user>::can(self, user, ability);
                    items.extend(::halogen::relation_manager::exchange_actions(
                        can(::halogen::ResourceAbility::Export).await?,
                        can(::halogen::ResourceAbility::Import).await?,
                    ));
                    ::core::result::Result::Ok(items)
                })
            }

            fn link<'a>(
                &'a self,
                user: &'a #user,
                action: &'a str,
                keys: &'a [::std::string::String],
                input: &'a ::halogen::json::Map<::std::string::String, Value>,
                database_transactions: bool,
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

            fn add_join_rows<'a>(
                &'a self,
                user: &'a #user,
                records: &'a mut Value,
            ) -> ::halogen::macro_support::BoxFuture<'a, ()> {
                ::std::boxed::Box::pin(async move {
                    // The table as the user sees it, which a join-row column's `visible_for` decides.
                    let table = self.table.for_user(::core::option::Option::Some(user)).await?;
                    if !table.iter_columns().any(|column| column.join_row_type().is_some()) {
                        return ::core::result::Result::Ok(());
                    }
                    let route_key_name = <ResourceModel as ::laravel::model::Model>::META.route_key;
                    let keys: ::std::vec::Vec<RouteKey> = ::halogen::relation_manager::page_keys(records, route_key_name)
                        .iter()
                        .filter_map(|key| ::halogen::macro_support::parse_key(key).ok())
                        .collect();
                    let join_rows = (&Managed(OwnerModel::#relation(&self.owner))).join_rows(keys).await?;
                    ::halogen::relation_manager::add_join_rows(records, route_key_name, &table, &join_rows);
                    ::core::result::Result::Ok(())
                })
            }
        }
    };

    Ok(Mode {
        items,
        resource_items: TokenStream::new(),
        action_fields: quote! {
            record_actions: ::halogen::action::Actions<#resource>,
            toolbar_actions: ::halogen::action::BulkActions<#resource>,
            header_actions: ::halogen::relation_manager::HeaderActions<#resource>,
            #join_row_field
        },
        construct_fields: quote!(record_actions, toolbar_actions, header_actions, #join_row_construct),
        table_actions_schema: quote! {
            record_actions: resource.record_actions.to_schema(),
            toolbar_actions: resource.toolbar_actions.to_schema(),
        },
        row_states: quote! {
            let mut actions = resource.record_actions.states(user, model).await?;
            let mut allowed = resource.toolbar_actions.allowed(user, model).await?;
            if !allows(scope, user, model, ::halogen::RecordAbility::Update).await?.allowed() {
                actions.retain(|name, _| !::halogen::relation_manager::needs_update(name));
                allowed.retain(|name| !::halogen::relation_manager::needs_update(name));
            }
            if resource.record_actions.requires_version() {
                if let ::core::option::Option::Some(version) = &current_version(resource, model)? {
                    resource.record_actions.with_version(&mut actions, version);
                }
            }
            states.insert(key.clone(), actions);
            if !allowed.is_empty() {
                bulk.insert(key.clone(), allowed);
            }
        },
        form_record_actions: quote! {
            let _ = user;
            ::core::result::Result::Ok(::halogen::macro_support::FormRecord {
                key,
                record,
                entry_urls,
                header_actions: ::std::vec::Vec::new(),
                action_states: ::std::collections::BTreeMap::new(),
                can_view,
                locked_form,
                infolist,
            })
        },
        can_view: quote!(
            allows(scope, user, record, ::halogen::RecordAbility::View)
                .await?
                .allowed()
        ),
        target: quote!(Bound<'_>),
        slug: quote!(self.related.identity().slug()),
        schema: quote!({
            let mut schema = resource_schema(self);
            schema.slug = ::std::string::String::from(self.related.identity().slug());
            schema
        }),
        table_actions_for: quote! {
            ::std::boxed::Box::pin(async move {
                ::core::result::Result::Ok(::halogen::macro_support::TableActions {
                    record_actions: self.record_actions.to_schema_for(user).await?,
                    toolbar_actions: self.toolbar_actions.to_schema_for(user).await?,
                })
            })
        },
        can_view_any: quote!(
            scope
                .related
                .authorization()
                .can_view_any(::core::convert::Into::into(user))
                .await
        ),
        can_create: quote!(scope.related.authorization().can_create(user).await),
        authorize_view_any: quote! {
            if !trace.authorize(scope.related.authorization().can_view_any(::core::convert::Into::into(user))).await? {
                return ::core::result::Result::Err(::laravel::abort(403));
            }
        },
        authorize_create: quote! {
            if !trace.authorize(scope.related.authorization().can_create(user)).await? {
                return ::core::result::Result::Err(::laravel::abort(403));
            }
        },
        run_bulk_action: resource::bulk::bulk_run(database_transactions, user, &bulk_allows),
        // Edit and View open the manager's modals; Delete and the actions that unlink a record run on
        // the record read again and locked inside the run's transaction, under their own abilities;
        // the host's actions also need the related policy's `update`.
        run_action: quote! {
            let action = self.record_actions.find(action)?;
            let name = action.name();
            let trace = ::halogen::macro_support::Trace::new(scope.related.identity().slug(), name);
            let builtin = |builtin: ::halogen::schema::BuiltinActionName| name == builtin.as_str();
            if builtin(::halogen::schema::BuiltinActionName::Edit) || builtin(::halogen::schema::BuiltinActionName::View) {
                return ::core::result::Result::Err(::laravel::abort(404));
            }
            if builtin(::halogen::schema::BuiltinActionName::Delete)
                || builtin(::halogen::schema::BuiltinActionName::Detach)
                || builtin(::halogen::schema::BuiltinActionName::Dissociate)
            {
                let _ = (input, related);
                // A Precognition request is authorized as the run is, and stops before it writes.
                if ::halogen::macro_support::is_precognitive() {
                    let record = trace.query(find(user, key, scope)).await?;
                    trace.authorize(action.authorize(user, &record)).await?;
                    if builtin(::halogen::schema::BuiltinActionName::Dissociate) {
                        #check_foreign_key
                    }
                    ::halogen::macro_support::stop_precognition()?;
                }
                return transaction(#database_transactions, async || {
                    let mut record = find_locked(user, key, scope).await?.ok_or_else(|| ::laravel::abort(404))?;
                    trace.authorize(action.authorize(user, &record)).await?;
                    if builtin(::halogen::schema::BuiltinActionName::Delete) {
                        delete_record(scope.related.identity().slug(), user, record, action.replaced_delete()).await?;
                        return ::core::result::Result::Ok(::halogen::ActionResult::none());
                    }
                    let before = ::core::clone::Clone::clone(&record);
                    let unlinked = match name {
                        #unlink_arms
                        _ => false,
                    };
                    if !unlinked {
                        let _ = &mut record;
                        return ::core::result::Result::Err(::laravel::abort(404));
                    }
                    ran(scope, user, name, &before, &record).await?;
                    ::core::result::Result::Ok(::halogen::ActionResult::none())
                })
                .await;
            }
            let record = trace.query(find(user, key, scope)).await?;
            trace.authorize(action.authorize(user, &record)).await?;
            allows(scope, user, &record, ::halogen::RecordAbility::Update).await?.authorize()?;
            action.throttle(user, scope.related.identity().slug(), key).await?;
            let relationships = ::halogen::action::Relationships::new(self, related);
            let mut input = input;
            // The selected records' keys reach the action only for the records in the scope.
            if let ::core::option::Option::Some(field) = action.selected_records_field() {
                let wanted: ::std::vec::Vec<RouteKey> =
                    ::halogen::macro_support::selected_keys(input.remove(field), self.table.selection_limit())?;
                let route_key_name = <ResourceModel as ::laravel::model::Model>::META.route_key;
                let records: ::std::vec::Vec<ResourceModel> =
                    trace.query(scoped(user, scope).filter(column(route_key_name).is_in(wanted)).get()).await?;
                let mut keys = ::std::vec::Vec::with_capacity(records.len());
                for selected in &records {
                    keys.push(to_json(selected)?[route_key_name].clone());
                }
                input.insert(field.to_owned(), Value::Array(keys));
            }
            transaction(#database_transactions, async || {
                // The locked row is authorized again, as a resource's action's is.
                let mut record = find_locked(user, key, scope).await?.ok_or_else(|| ::laravel::abort(404))?;
                trace.authorize(action.authorize(user, &record)).await?;
                allows(scope, user, &record, ::halogen::RecordAbility::Update).await?.authorize()?;
                if action.requires_version() || version.is_some() {
                    let current = current_version(self, &record)?;
                    action.check_version(version, current.as_ref(), &self.labels.model_label.text()).await?;
                }
                trace.write(run_record_action(scope, user, action, &mut record, input, &relationships)).await
            })
            .await
        },
        relation_managers: quote!(&[]),
        owner: quote! {
            let _ = (scope, user, page);
            ::core::result::Result::Err(::laravel::abort(404))
        },
        record: quote! {
            let _ = (scope, user, key);
            ::core::result::Result::Err(::laravel::abort(404))
        },
        locked_record: quote! {
            let _ = (scope, user, key);
            ::core::result::Result::Err(::laravel::abort(404))
        },
        scope: quote! {
            let meta = <ResourceModel as ::laravel::model::Model>::META;
            let key = ::std::format!("{}.{}", meta.table, meta.key.name());
            let query: ::laravel::db::Builder<ResourceModel> = query.downcast();
            ::halogen::relation_manager::ModelQuery::new(
                query.filter(::laravel::db::col(&key).is_in(scoped(user, scope).select_column(key))),
            )
        },
        access: quote!(scope.related.authorization().access(user, record, ability).await),
        boot_checks: quote! {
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
        doctor: quote!(::core::option::Option::None),
        resource_methods: TokenStream::new(),
        nested: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_manager_queues_a_run_of_its_queued_actions_as_its_own_jobs() {
        let manager = quote!(
            impl PostsRelationManager {
                fn form(form: Form<Post>) -> Form<Post> {
                    form
                }

                fn table(table: Table<Post>) -> Table<Post> {
                    table
                }
            }
        );
        let expanded = expand(quote!(relationship = User::posts), manager).unwrap().to_string();
        assert!(
            expanded.contains("pub struct PostsRelationManagerQueuedRun"),
            "{expanded}"
        );
        assert!(
            expanded.contains("pub struct PostsRelationManagerQueuedRunFinished"),
            "{expanded}"
        );
        assert!(expanded.contains("fn queue_run"), "{expanded}");
        assert!(
            expanded.contains("impl :: halogen :: action :: QueuedActions for PostsRelationManager"),
            "`halogen::testing` finds the manager's jobs through it: {expanded}"
        );
        assert!(
            expanded.contains("fn queued_actions (& self)"),
            "the boot asks the manager for its queued actions: {expanded}"
        );
    }

    #[test]
    fn an_attach_writes_the_join_row_that_its_form_fills() {
        let manager = quote!(
            impl BeatsRelationManager {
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
            expanded.contains("join_row_form : :: halogen :: form :: Form < Beat >"),
            "{expanded}"
        );
    }

    #[test]
    fn a_join_row_form_needs_an_attach() {
        let manager = quote!(
            impl BeatsRelationManager {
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
}
