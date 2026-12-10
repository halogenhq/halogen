//! The has-many repeaters of a form, which write the related records with the record.

use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Expr, ExprCall, ExprMethodCall, Ident, ItemFn, LitStr};

use crate::columns::{chain_root, is_has_many};

/// A has-many repeater of `form()`, as in
/// `Repeater::has_many(Post::comments).schema(|item| ..).order_column(Comment::position)`.
pub(super) struct HasManyRepeater {
    /// The relation, which names the field: `comments`.
    pub(super) relation: Ident,
    /// The related model, from the paths of the item form's columns or of the order column:
    /// `Comment`. None when neither names one.
    pub(super) related: Option<syn::Path>,
    /// The related model's columns that the item form binds, in order and without repeats.
    pub(super) columns: Vec<Ident>,
    /// The order column: `position`.
    pub(super) order_column: Option<Ident>,
}

/// The has-many repeaters of `form()`, in order.
pub(super) fn has_many_repeaters(model: &syn::Path, form: &syn::ImplItemFn) -> Vec<HasManyRepeater> {
    let mut finder = HasManyFinder {
        model: &model.segments.last().expect("a path has a segment").ident,
        found: Vec::new(),
    };
    finder.visit_block(&form.block);
    finder.found
}

pub(super) struct HasManyFinder<'a> {
    pub(super) model: &'a Ident,
    pub(super) found: Vec<HasManyRepeater>,
}

impl HasManyFinder<'_> {
    /// Adds the repeater that `root`, a `has_many` call, builds, with the modifiers of `chain`, the
    /// outermost method call of its chain, when its relation is one of the model's.
    fn add(&mut self, root: &ExprCall, chain: Option<&ExprMethodCall>) {
        let Some(relation) = split_path(root.args.first())
            .filter(|(model, _)| model.segments.last().is_some_and(|model| model.ident == *self.model))
            .map(|(_, relation)| relation)
        else {
            return;
        };
        let mut schema = None;
        let mut order_column = None;
        let mut call = chain;
        while let Some(method) = call {
            match method.method.to_string().as_str() {
                "schema" => schema = method.args.first(),
                "order_column" => order_column = split_path(method.args.first()),
                _ => {}
            }
            call = match &*method.receiver {
                Expr::MethodCall(receiver) => Some(receiver),
                _ => None,
            };
        }
        let mut columns = ItemColumns::default();
        if let Some(schema) = schema {
            columns.visit_expr(schema);
        }
        let related = columns
            .found
            .iter()
            .find(|(_, _, is_constructor)| *is_constructor)
            .map(|(model, _, _)| model.clone())
            .or_else(|| order_column.as_ref().map(|(model, _)| model.clone()));
        let mut bound = Vec::new();
        if let Some(related) = &related {
            for (model, column, _) in columns.found {
                if same_path(&model, related) && !bound.contains(&column) {
                    bound.push(column);
                }
            }
        }
        if !self.found.iter().any(|known| known.relation == relation) {
            self.found.push(HasManyRepeater {
                relation,
                related,
                columns: bound,
                order_column: order_column.map(|(_, column)| column),
            });
        }
    }
}

impl<'ast> Visit<'ast> for HasManyFinder<'_> {
    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        match chain_root(call) {
            Some(root) if is_has_many(root) => self.add(root, Some(call)),
            _ => visit::visit_expr_method_call(self, call),
        }
    }

    fn visit_expr_call(&mut self, call: &'ast ExprCall) {
        if is_has_many(call) {
            self.add(call, None);
        } else {
            visit::visit_expr_call(self, call);
        }
    }

    fn visit_item_fn(&mut self, _: &'ast ItemFn) {}
}

/// The columns that the calls of an item form take first, as `Comment` and `body` in
/// `TextInput::new(Comment::body)`, in order, each with whether a component's constructor, such as
/// `TextInput::new`, takes it.
#[derive(Default)]
pub(super) struct ItemColumns {
    pub(super) found: Vec<(syn::Path, Ident, bool)>,
}

impl<'ast> Visit<'ast> for ItemColumns {
    fn visit_expr_call(&mut self, call: &'ast ExprCall) {
        if let Some((model, column)) = split_path(call.args.first()) {
            let is_constructor = matches!(&*call.func, Expr::Path(function) if function.path.segments.len() > 1);
            self.found.push((model, column, is_constructor));
        }
        visit::visit_expr_call(self, call);
    }

    fn visit_item_fn(&mut self, _: &'ast ItemFn) {}
}

/// The model and its column or relation that `argument` names, as `Post` and `comments` in
/// `Post::comments`.
pub(super) fn split_path(argument: Option<&Expr>) -> Option<(syn::Path, Ident)> {
    let Some(Expr::Path(argument)) = argument else {
        return None;
    };
    let mut model = argument.path.clone();
    let column = model.segments.pop()?.into_value().ident;
    model.segments.pop_punct();
    (!model.segments.is_empty()).then_some((model, column))
}

pub(super) fn same_path(a: &syn::Path, b: &syn::Path) -> bool {
    quote!(#a).to_string() == quote!(#b).to_string()
}

/// The code of the form's has-many repeaters, which write the related records after the record.
pub(super) struct HasManyCode {
    /// The fields' names, which are the relations'.
    pub(super) names: Vec<LitStr>,
    /// The helpers, `stored_keys`, `take_children`, `write_children` and `add_children`, and the check
    /// that each relation is a `#[has_many]` one.
    pub(super) fns: TokenStream,
    /// The checks that `new` runs on the built form: that the macro read each item field's column.
    pub(super) boot_checks: TokenStream,
    /// `relationships`' `(field, TypeId)` pairs.
    pub(super) types: Vec<TokenStream>,
    /// The statement of a save that reads the items' keys from the input, before validation drops
    /// them.
    pub(super) keys: TokenStream,
    /// The statements of a save that take the items from the input, then write them on a create or
    /// an update, and add what they changed to the event's `changes`.
    pub(super) take: TokenStream,
    pub(super) write_create: TokenStream,
    pub(super) write_update: TokenStream,
    pub(super) add_changes: TokenStream,
    /// The statements of `form_record` and of a version check that add the related records to its
    /// JSON. The check's lock the records, and keep their keys in `checked_children`.
    pub(super) record: TokenStream,
    pub(super) theirs: TokenStream,
}

pub(super) fn has_many_code(resource: &Ident, user: &syn::Path, repeaters: &[HasManyRepeater]) -> HasManyCode {
    let names: Vec<LitStr> = repeaters
        .iter()
        .map(|repeater| LitStr::new(&repeater.relation.unraw().to_string(), repeater.relation.span()))
        .collect();
    if repeaters.is_empty() {
        return HasManyCode {
            names,
            fns: TokenStream::new(),
            boot_checks: TokenStream::new(),
            types: Vec::new(),
            keys: TokenStream::new(),
            take: TokenStream::new(),
            write_create: TokenStream::new(),
            write_update: TokenStream::new(),
            add_changes: TokenStream::new(),
            record: TokenStream::new(),
            theirs: TokenStream::new(),
        };
    }
    let relations: Vec<&Ident> = repeaters.iter().map(|repeater| &repeater.relation).collect();
    // The relation's method, as a function that returns a query of its related model: a
    // `#[belongs_to_many]` relation's returns a `ManyToMany`, which is one type error, at the
    // relation. Its field must be a `HasMany`, which tells it from a `#[belongs_to]` or a
    // `#[has_one]` relation.
    let relation_fn = |relation: &Ident| {
        quote_spanned!(relation.span()=>
            let relation: fn(&ResourceModel) -> ::laravel::db::Builder<_> = ResourceModel::#relation;
        )
    };
    let is_has_many = relations.iter().map(|relation| {
        quote_spanned!(relation.span()=>
            const _: fn(&ResourceModel) = |model| {
                let _: &::laravel::model::HasMany<_> = &model.#relation;
            };
        )
    });
    let boot_checks = repeaters.iter().zip(&names).map(|(repeater, name)| {
        let columns = repeater.related.as_ref().map(|related| {
            let columns = &repeater.columns;
            quote_spanned!(related.span()=> #(::laravel::model::Column::name(&#related::#columns)),*)
        });
        let related = repeater
            .related
            .as_ref()
            .map_or_else(|| "Model".to_owned(), |related| quote!(#related).to_string().replace(' ', ""));
        quote! {
            if let ::core::option::Option::Some(field) = form.has_many(#name) {
                let columns: &[&str] = &[#columns];
                for item in field.fields().iter().filter(|item| !columns.contains(*item)) {
                    problems.push(::std::format!(
                        "{} can't save the `{item}` field of the `{}` repeater's items: write its column as `{}::{item}` \
                         in the repeater's `schema`",
                        ::core::stringify!(#resource),
                        #name,
                        #related,
                    ));
                }
            }
        }
    });
    let types = repeaters
        .iter()
        .zip(&names)
        .map(|(repeater, name)| {
            let relation = &repeater.relation;
            quote_spanned!(relation.span()=> (#name, related_type(ResourceModel::#relation)))
        })
        .collect();
    let adds = repeaters.iter().zip(&names).map(|(repeater, name)| {
        let relation_fn = relation_fn(&repeater.relation);
        quote! {
            if let ::core::option::Option::Some(field) = resource.form.has_many(#name) {
                #relation_fn
                let records = related_records(relation(model), field, lock).await?;
                children.insert(::std::string::String::from(#name), items_of(&records, field, key_name(relation)));
            }
        }
    });
    let writes = repeaters.iter().zip(&names).map(|(repeater, name)| {
        let relation_fn = relation_fn(&repeater.relation);
        let setters = |builder: TokenStream| {
            let related = repeater.related.as_ref();
            let columns = repeater.columns.iter().map(|column| {
                quote_spanned!(column.span()=>
                    if let ::core::option::Option::Some(value) = take_child(&mut item, #related::#column) {
                        #builder = through(&#related::#column, #builder).#column(value);
                    }
                )
            });
            let order = repeater.order_column.as_ref().map(|column| {
                quote_spanned!(column.span()=>
                    #builder = through(&#related::#column, #builder).#column(position(#related::#column, &item)?);
                )
            });
            quote!(#(#columns)* #order)
        };
        let item_mut = (!repeater.columns.is_empty()).then(|| quote!(mut));
        let builder_mut = (!repeater.columns.is_empty() || repeater.order_column.is_some()).then(|| quote!(mut));
        let update_setters = setters(quote!(update));
        let create_setters = setters(quote!(create));
        quote! {
            if let (::core::option::Option::Some(::core::option::Option::Some(items)), ::core::option::Option::Some(field)) =
                (children.next(), resource.form.has_many(#name))
            {
                #relation_fn
                let key = key_name(relation);
                let mut policy = ::halogen::form::ChildPolicy::new(related, #name, user)?;
                let mut stored = if created {
                    ::std::vec::Vec::new()
                } else {
                    related_records(relation(record), field, false).await?
                };
                if let ::core::option::Option::Some(keys) = checked.as_mut().map(|keys| keys.next().unwrap_or_default()) {
                    ::halogen::form::Children::retain_checked(&mut stored, key, &keys);
                }
                let old = if created { Value::Null } else { items_of(&stored, field, key) };
                let ::halogen::form::ChildWrites { writes, left_out } = items.pair(stored, key, field.order_column());
                let deletes = if field.is_deletable() { left_out } else { ::std::vec::Vec::new() };
                let wrote = !writes.is_empty() || !deletes.is_empty();
                for write in writes {
                    match write {
                        ::halogen::form::ChildWrite::Update(#item_mut item, mut child) => {
                            policy.authorize(&child, ::halogen::RecordAbility::Update).await?;
                            let #builder_mut update = child.update();
                            #update_setters
                            item.finish()?;
                            update.await?;
                        }
                        ::halogen::form::ChildWrite::Create(#item_mut item) => {
                            policy.authorize_create().await?;
                            let #builder_mut create = relation(record).create();
                            #create_setters
                            item.finish()?;
                            create.await?;
                        }
                    }
                }
                for child in deletes {
                    policy.authorize(&child, ::halogen::RecordAbility::Delete).await?;
                    child.delete().await?;
                }
                if wrote {
                    let new = items_of(&related_records(relation(record), field, false).await?, field, key);
                    changes.push(::halogen::events::FieldChange {
                        field: ::std::string::String::from(#name),
                        old,
                        new,
                    });
                }
            }
        }
    });
    let fns = quote! {
        #(#is_has_many)*

        /// The keys that the items of each has-many repeater carry in `input`, a save's input or an
        /// edit record, in `form()`'s order.
        fn stored_keys(input: &Map<::std::string::String, Value>) -> ::std::vec::Vec<::std::vec::Vec<::core::option::Option<::std::string::String>>> {
            ::std::vec![#(::halogen::form::Children::keys(input, #names, key_name(ResourceModel::#relations))),*]
        }

        /// The items that the input writes through each has-many repeater, in `form()`'s order,
        /// with the keys that `stored_keys` read: `None` for a repeater that it doesn't write.
        fn take_children(
            form: &mut ::halogen::macro_support::FormInput,
            keys: ::std::vec::Vec<::std::vec::Vec<::core::option::Option<::std::string::String>>>,
        ) -> ::std::vec::Vec<::core::option::Option<::halogen::form::Children>> {
            let mut keys = keys.into_iter();
            ::std::vec![#(::halogen::form::Children::take(form, #names, keys.next().unwrap_or_default())),*]
        }

        /// Writes the items that `take_children` took as the related records of `record`, which the
        /// save `created` or updated, inside the save's transaction, each authorized by the policy
        /// of its model's resource in `related` (see `Repeater::has_many`). An update whose version
        /// check locked the related records passes their keys, as `stored_keys` read them, as
        /// `checked`: the items pair with those records only, so that one that another save added
        /// since stays as it is. Returns the changes of the repeaters whose records changed, for the
        /// write's event: their items before, `null` on a create, and after.
        async fn write_children(
            resource: &#resource,
            user: &#user,
            record: &ResourceModel,
            children: ::std::vec::Vec<::core::option::Option<::halogen::form::Children>>,
            related: &[(&str, &dyn ::halogen::Resource<#user>)],
            created: bool,
            checked: ::core::option::Option<::std::vec::Vec<::std::vec::Vec<::core::option::Option<::std::string::String>>>>,
        ) -> ::laravel::Result<::std::vec::Vec<::halogen::events::FieldChange>> {
            let mut children = children.into_iter();
            let mut checked = checked.map(::core::iter::IntoIterator::into_iter);
            let mut changes = ::std::vec::Vec::new();
            #(#writes)*
            ::core::result::Result::Ok(changes)
        }

        /// Adds the related records of each of the form's has-many repeaters to `record`, the JSON
        /// of `model`, as their items. A version check `lock`s them until the save's transaction
        /// ends, so that no other save changes or deletes them before it writes its items.
        async fn add_children(
            resource: &#resource,
            model: &ResourceModel,
            record: &mut Value,
            lock: bool,
        ) -> ::laravel::Result<()> {
            let mut children = Map::new();
            #(#adds)*
            if let (Value::Object(record), Value::Object(children)) =
                (record, resource.form.format_states(Value::Object(children))?)
            {
                record.extend(children);
            }
            ::core::result::Result::Ok(())
        }

        /// The name of the key column of a relation's related model.
        fn key_name<N: ::laravel::model::Model>(_: fn(&ResourceModel) -> ::laravel::db::Builder<N>) -> &'static str {
            N::META.key.name()
        }

        fn related_type<N: 'static>(_: fn(&ResourceModel) -> ::laravel::db::Builder<N>) -> ::core::any::TypeId {
            ::core::any::TypeId::of::<N>()
        }

        /// The related records that `query` finds, with their JSON, in the order of the repeater's
        /// order column, else of their keys, as many as the repeater reads, locked for the update
        /// when `lock`.
        async fn related_records<N: ::laravel::model::Model + ::halogen::json::Serialize>(
            query: ::laravel::db::Builder<N>,
            field: &::halogen::form::HasMany,
            lock: bool,
        ) -> ::laravel::Result<::std::vec::Vec<(N, Value)>> {
            let mut query = query;
            if lock {
                query = query.lock_for_update();
            }
            if let ::core::option::Option::Some(order) = field.order_column() {
                query = query.order_by(
                    ::laravel::db::col(::std::format!("{}.{order}", N::META.table)).order(::laravel::db::Direction::Asc),
                );
            }
            query = query.order_by(N::META.key);
            if let ::core::option::Option::Some(limit) = field.limit() {
                query = query.limit(limit);
            }
            query
                .get()
                .await?
                .into_iter()
                .map(|record| {
                    let json = ::halogen::macro_support::to_wire(::halogen::json::to_value(&record)?);
                    ::core::result::Result::Ok((record, json))
                })
                .collect()
        }

        /// The related records as the repeater's items.
        fn items_of<N>(records: &[(N, Value)], field: &::halogen::form::HasMany, key: &str) -> Value {
            Value::Array(records.iter().map(|(_, json)| field.project(json.clone(), key)).collect())
        }

        /// Decodes an item's value of a column into the column's type, as `take` does a field's.
        fn take_child<N, T: ::halogen::form::FormValue>(
            item: &mut ::halogen::form::Child,
            column: ::laravel::model::Column<N, T>,
        ) -> ::core::option::Option<T::Input> {
            item.take::<T>(column.name())
        }

        /// An item's position, as the type of the order column.
        fn position<N, T: ::halogen::form::Position>(
            _: ::laravel::model::Column<N, T>,
            item: &::halogen::form::Child,
        ) -> ::laravel::Result<T> {
            item.position::<T>()
        }
    };
    HasManyCode {
        fns,
        boot_checks: quote!(#(#boot_checks)*),
        types,
        keys: quote!(let item_keys = stored_keys(&input);),
        take: quote!(let children = take_children(&mut form, item_keys);),
        write_create: quote!(
            let child_changes = write_children(self, user, &record, children, related, true, ::core::option::Option::None).await?;
        ),
        write_update: quote!(
            let child_changes = write_children(self, user, &record, children, related, false, checked_children).await?;
        ),
        add_changes: quote!(changes.extend(child_changes);),
        record: quote!(add_children(resource, model, &mut record, false).await?;),
        theirs: quote! {
            add_children(self, &record, &mut theirs, true).await?;
            if let Value::Object(theirs) = &theirs {
                checked_children = ::core::option::Option::Some(stored_keys(theirs));
            }
        },
        names,
    }
}
