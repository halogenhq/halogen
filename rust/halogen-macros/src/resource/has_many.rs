//! The has-many repeaters of a form, which write the related records with the record, and those in
//! their items, which write each item's own related records after it, depth first.

use proc_macro2::TokenStream;
use quote::{format_ident, quote, quote_spanned};
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Expr, ExprCall, ExprMethodCall, Ident, ItemFn, LitStr};

use crate::columns::{chain_root, is_has_many};

/// A has-many repeater of `form()`, as in
/// `Repeater::has_many(Post::comments).schema(|item| ..).order_column(Comment::position)`, or of the
/// items of another.
pub(super) struct HasManyRepeater {
    /// The relation, which names the field: `comments`.
    pub(super) relation: Ident,
    /// The model whose relation it is, as the code names it, for a repeater in another's items:
    /// `Comment` in `Repeater::has_many(Comment::replies)`. None for one of the form's own, whose
    /// relation is the resource's model's.
    pub(super) parent: Option<syn::Path>,
    /// The related model, from the paths of the item form's columns, of the order column or of the
    /// repeaters in its items: `Comment`. None when none names one.
    pub(super) related: Option<syn::Path>,
    /// The related model's columns that the item form binds, in order and without repeats.
    pub(super) columns: Vec<Ident>,
    /// The order column: `position`.
    pub(super) order_column: Option<Ident>,
    /// The has-many repeaters of the item form.
    pub(super) nested: Vec<HasManyRepeater>,
}

/// The has-many repeaters of `form()`, in order.
pub(super) fn has_many_repeaters(model: &syn::Path, form: &syn::ImplItemFn) -> Vec<HasManyRepeater> {
    let mut finder = HasManyFinder {
        model: Some(&model.segments.last().expect("a path has a segment").ident),
        nested: false,
        found: Vec::new(),
    };
    finder.visit_block(&form.block);
    finder.found
}

pub(super) struct HasManyFinder<'a> {
    /// The name of the model whose relations the repeaters repeat: the resource's model, or the
    /// related model of the repeater whose items are searched. None when that repeater's items
    /// name no column of it, which takes the model that the first relation names.
    pub(super) model: Option<&'a Ident>,
    /// Whether the repeaters are in another's items.
    pub(super) nested: bool,
    pub(super) found: Vec<HasManyRepeater>,
}

impl HasManyFinder<'_> {
    /// Adds the repeater that `root`, a `has_many` call, builds, with the modifiers of `chain`, the
    /// outermost method call of its chain, when its relation is one of the model's.
    fn add(&mut self, root: &ExprCall, chain: Option<&ExprMethodCall>) {
        let Some((parent, relation)) = split_path(root.args.first()).filter(|(parent, _)| {
            self.model
                .is_none_or(|model| parent.segments.last().is_some_and(|last| last.ident == *model))
        }) else {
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
        let mut related = columns
            .found
            .iter()
            .find(|(_, _, is_constructor)| *is_constructor)
            .map(|(model, _, _)| model.clone())
            .or_else(|| order_column.as_ref().map(|(model, _)| model.clone()));
        let related_name = related
            .as_ref()
            .and_then(|related| related.segments.last())
            .map(|last| last.ident.clone());
        let mut nested = HasManyFinder {
            model: related_name.as_ref(),
            nested: true,
            found: Vec::new(),
        };
        if let Some(schema) = schema {
            nested.visit_expr(schema);
        }
        if related.is_none() {
            related = nested.found.first().and_then(|first| first.parent.clone());
        }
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
                parent: self.nested.then_some(parent),
                related,
                columns: bound,
                order_column: order_column.map(|(_, column)| column),
                nested: nested.found,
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
/// `TextInput::new`, takes it. A has-many repeater in the items binds no column of theirs: its
/// relation and its own item form's columns are another model's.
#[derive(Default)]
pub(super) struct ItemColumns {
    pub(super) found: Vec<(syn::Path, Ident, bool)>,
}

impl<'ast> Visit<'ast> for ItemColumns {
    fn visit_expr_call(&mut self, call: &'ast ExprCall) {
        if is_has_many(call) {
            return;
        }
        if let Some((model, column)) = split_path(call.args.first()) {
            let is_constructor = matches!(&*call.func, Expr::Path(function) if function.path.segments.len() > 1);
            self.found.push((model, column, is_constructor));
        }
        visit::visit_expr_call(self, call);
    }

    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        if !chain_root(call).is_some_and(is_has_many) {
            visit::visit_expr_method_call(self, call);
        }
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
    /// The helpers, `take_children`, `write_children` and `add_children`, with the loads, writes and
    /// deletes of each repeater, those in items included, and the check that each relation is a
    /// `#[has_many]` one.
    pub(super) fns: TokenStream,
    /// The checks that `new` runs on the built form: that the macro read each item field's column,
    /// and that each hook takes the panel's user.
    pub(super) boot_checks: TokenStream,
    /// `relationships`' `(field, TypeId)` pairs, by the path of each repeater, as
    /// `agenda_items.talks` for one in another's items.
    pub(super) types: Vec<TokenStream>,
    /// The statement of a save that reads the items' keys from the input, before validation drops
    /// them, and the reference to them that the save's files take.
    pub(super) keys: TokenStream,
    pub(super) keys_ref: TokenStream,
    /// The statements of a save that take the items from the input, then write them on a create or
    /// an update, and add what they changed to the event's `changes`.
    pub(super) take: TokenStream,
    pub(super) write_create: TokenStream,
    pub(super) write_update: TokenStream,
    pub(super) add_changes: TokenStream,
    /// The statements of `form_record` and of a version check that add the related records to its
    /// JSON. The check's statements lock the records and keep their keys in `checked_children`.
    pub(super) record: TokenStream,
    pub(super) theirs: TokenStream,
    /// The statement of an update that adds the related records, as stored, to `stored`, the JSON
    /// whose files the save's file fields may keep.
    pub(super) stored: TokenStream,
}

/// A has-many repeater of the code, with the names of its generated functions and its path.
struct Node<'a> {
    repeater: &'a HasManyRepeater,
    /// The suffix of its functions' names: `0`, or `0_1` for the second in the first's items.
    id: String,
    /// The field's path in the form, as `agenda_items.talks`.
    path: LitStr,
    /// The field's name in its form, the relation's.
    name: LitStr,
    /// The type of the model whose relation it is.
    parent: TokenStream,
    nested: Vec<Node<'a>>,
}

impl<'a> Node<'a> {
    fn of(repeater: &'a HasManyRepeater, id: String, path: Option<&str>) -> Self {
        let relation = repeater.relation.unraw().to_string();
        let path_text = path.map_or_else(|| relation.clone(), |path| format!("{path}.{relation}"));
        let parent = repeater
            .parent
            .as_ref()
            .map_or_else(|| quote!(ResourceModel), |parent| quote!(#parent));
        let nested = repeater
            .nested
            .iter()
            .enumerate()
            .map(|(index, nested)| Node::of(nested, format!("{id}_{index}"), Some(&path_text)))
            .collect();
        Node {
            repeater,
            path: LitStr::new(&path_text, repeater.relation.span()),
            name: LitStr::new(&relation, repeater.relation.span()),
            id,
            parent,
            nested,
        }
    }

    fn all(&self) -> Vec<&Node<'a>> {
        std::iter::once(self)
            .chain(self.nested.iter().flat_map(Node::all))
            .collect()
    }

    fn function(&self, verb: &str) -> Ident {
        format_ident!("{verb}_children_{}", self.id)
    }

    /// The relation's method, as a function that returns a query of its related model: a
    /// `#[belongs_to_many]` relation's returns a `ManyToMany`, which is one type error, at the
    /// relation.
    fn relation_fn(&self) -> TokenStream {
        let (parent, relation) = (&self.parent, &self.repeater.relation);
        quote_spanned!(relation.span()=>
            let relation: fn(&#parent) -> ::laravel::db::Builder<_> = #parent::#relation;
        )
    }

    /// The check that the relation is a `#[has_many]` one: its field must be a `HasMany`, which tells
    /// it from a `#[belongs_to]` or a `#[has_one]` relation, whose methods return the same query.
    fn is_has_many(&self) -> TokenStream {
        let (parent, relation) = (&self.parent, &self.repeater.relation);
        quote_spanned!(relation.span()=>
            const _: fn(&#parent) = |model| {
                let _: &::laravel::model::HasMany<_> = &model.#relation;
            };
        )
    }

    /// The `relationships` pair of the repeater's related model.
    fn related_type(&self) -> TokenStream {
        let (parent, relation, path) = (&self.parent, &self.repeater.relation, &self.path);
        quote_spanned!(relation.span()=> (#path, related_type(#parent::#relation)))
    }

    /// The check that the macro read each item field's column.
    fn column_check(&self, resource: &Ident) -> TokenStream {
        let repeater = self.repeater;
        let columns = repeater.related.as_ref().map(|related| {
            let columns = &repeater.columns;
            quote_spanned!(related.span()=> #(::laravel::model::Column::name(&#related::#columns)),*)
        });
        let related = repeater.related.as_ref().map_or_else(
            || "Model".to_owned(),
            |related| quote!(#related).to_string().replace(' ', ""),
        );
        let path = &self.path;
        quote! {
            if let ::core::option::Option::Some(field) = form.has_many(#path) {
                let columns: &[&str] = &[#columns];
                for item in field.fields().iter().filter(|item| !columns.contains(*item)) {
                    problems.push(::std::format!(
                        "{} can't save the `{item}` field of the `{}` repeater's items: write its column as `{}::{item}` \
                         in the repeater's `schema`",
                        ::core::stringify!(#resource),
                        #path,
                        #related,
                    ));
                }
            }
        }
    }

    /// `load_children_{id}`: the repeater's related records of a record, as its items, each with
    /// the items of the repeaters inside it.
    fn load(&self) -> TokenStream {
        let (load, parent, relation_fn) = (self.function("load"), &self.parent, self.relation_fn());
        let record = if self.nested.is_empty() {
            quote!(_)
        } else {
            quote!(record)
        };
        let nested = self.nested.iter().map(|nested| {
            let (load, name) = (nested.function("load"), &nested.name);
            quote! {
                if let (Value::Object(values), ::core::option::Option::Some(nested)) = (&mut item, field.has_many(#name)) {
                    values.insert(::std::string::String::from(#name), #load(&record, nested, lock).await?);
                }
            }
        });
        let item_mut = (!self.nested.is_empty()).then(|| quote!(mut));
        quote! {
            /// The related records of the repeater that `field` describes, which `model` has, as its
            /// items, each with those of the repeaters in its items, locked for the update when
            /// `lock`.
            async fn #load(model: &#parent, field: &::halogen::form::HasMany, lock: bool) -> ::laravel::Result<Value> {
                #relation_fn
                let mut items = ::std::vec::Vec::new();
                for (#record, json) in related_records(relation(model), field, lock).await? {
                    let #item_mut item = field.project(json);
                    #(#nested)*
                    items.push(item);
                }
                ::core::result::Result::Ok(Value::Array(items))
            }
        }
    }

    /// The statements that delete `child`, one of the repeater's related records, under `policy`:
    /// the policy's `delete`, the hooks, and the related records of the repeaters in its items
    /// first.
    fn delete_one(&self) -> TokenStream {
        let nested = self.nested.iter().map(|nested| {
            let (delete, name) = (nested.function("delete"), &nested.name);
            quote! {
                if let ::core::option::Option::Some(nested) = field.has_many(#name) {
                    #delete(user, &child, nested, related).await?;
                }
            }
        });
        quote! {
            policy.authorize(&child, ::halogen::RecordAbility::Delete).await?;
            field.run_hook(::halogen::form::ChildMoment::BeforeDelete, &child, user).await?;
            #(#nested)*
            let deleted = ::core::clone::Clone::clone(&child);
            child.delete().await?;
            field.run_hook(::halogen::form::ChildMoment::AfterDelete, &deleted, user).await?;
        }
    }

    /// `delete_children_{id}`, for a repeater in another's items: deletes every related record of
    /// the repeater that a record has, which the save deletes.
    fn delete_all(&self, user: &syn::Path) -> TokenStream {
        let (delete, parent, path, relation_fn) =
            (self.function("delete"), &self.parent, &self.path, self.relation_fn());
        let delete_one = self.delete_one();
        quote! {
            /// Deletes the related records of the repeater that `field` describes, which `parent`
            /// has, as the save deletes `parent`: a `403` when the repeater keeps its records.
            async fn #delete(
                user: &#user,
                parent: &#parent,
                field: &::halogen::form::HasMany,
                related: &[(&str, &dyn ::halogen::Resource<#user>)],
            ) -> ::laravel::Result<()> {
                #relation_fn
                let children = relation(parent).get().await?;
                if !children.is_empty() && !field.is_deletable() {
                    return ::core::result::Result::Err(::halogen::form::kept_children_error(#path));
                }
                let policy = ::halogen::form::ChildPolicy::new(related, #path, user)?;
                for child in children {
                    #delete_one
                }
                ::core::result::Result::Ok(())
            }
        }
    }

    /// `write_children_{id}`: writes a record's items of the repeater, then those of the repeaters
    /// in each item, right after the item's own record, and deletes the related records that the
    /// save leaves out last.
    fn write(&self, user: &syn::Path) -> TokenStream {
        let repeater = self.repeater;
        let (write, parent, path, relation_fn) = (self.function("write"), &self.parent, &self.path, self.relation_fn());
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
        let has_nested = !self.nested.is_empty();
        let item_mut = (!repeater.columns.is_empty() || has_nested).then(|| quote!(mut));
        let keep_mut = has_nested.then(|| quote!(mut));
        let builder_mut = (!repeater.columns.is_empty() || repeater.order_column.is_some()).then(|| quote!(mut));
        let update_setters = setters(quote!(update));
        let create_setters = setters(quote!(create));
        let take_nested: Vec<TokenStream> = self
            .nested
            .iter()
            .enumerate()
            .map(|(index, nested)| {
                let (items, name) = (format_ident!("nested_{index}"), &nested.name);
                quote! {
                    let #items = field.has_many(#name).and_then(|nested| {
                        let checked = checked.map(|checked| item.checked(checked, #name));
                        item.children(#name, nested).map(|items| (nested, items, checked))
                    });
                }
            })
            .collect();
        let write_nested = |created: bool| {
            let writes = self.nested.iter().enumerate().map(|(index, nested)| {
                let (items, write) = (format_ident!("nested_{index}"), nested.function("write"));
                quote! {
                    if let ::core::option::Option::Some((nested, items, checked)) = #items {
                        wrote |= #write(user, &child, items, nested, related, #created, checked).await?;
                    }
                }
            });
            quote!(#(#writes)*)
        };
        let (nested_after_update, nested_after_create) = (write_nested(false), write_nested(true));
        let keep = if has_nested {
            quote! {
                #(#take_nested)*
                #nested_after_update
            }
        } else {
            quote!(let _ = (item, child);)
        };
        let delete_one = self.delete_one();
        quote! {
            /// Writes `items`, the items of the repeater that `field` describes, as the related
            /// records of `parent`, which the save `created` or updated, each authorized by the
            /// policy of its model's resource in `related`, and those of the repeaters in each item
            /// right after it. An update whose version check locked the related records passes the
            /// keys it saw as `checked`: the items pair with those records only, so that one that
            /// another save added since stays as it is. Returns whether it wrote any record.
            async fn #write(
                user: &#user,
                parent: &#parent,
                items: ::halogen::form::Children,
                field: &::halogen::form::HasMany,
                related: &[(&str, &dyn ::halogen::Resource<#user>)],
                created: bool,
                checked: ::core::option::Option<&[::halogen::form::ItemKeys]>,
            ) -> ::laravel::Result<bool> {
                #relation_fn
                let key = field.key();
                let mut policy = ::halogen::form::ChildPolicy::new(related, #path, user)?;
                let mut stored = if created {
                    ::std::vec::Vec::new()
                } else {
                    related_records(relation(parent), field, false).await?
                };
                if let ::core::option::Option::Some(checked) = checked {
                    ::halogen::form::Children::retain_checked(&mut stored, key, checked);
                }
                let ::halogen::form::ChildWrites { writes, left_out } = items.pair(stored, key, field.order_column());
                let deletes = if field.is_deletable() { left_out } else { ::std::vec::Vec::new() };
                let mut wrote = !deletes.is_empty();
                for write in writes {
                    match write {
                        ::halogen::form::ChildWrite::Update(#item_mut item, mut child) => {
                            policy.authorize(&child, ::halogen::RecordAbility::Update).await?;
                            #(#take_nested)*
                            let #builder_mut update = child.update();
                            #update_setters
                            item.finish()?;
                            update.await?;
                            field.run_hook(::halogen::form::ChildMoment::AfterSave, &child, user).await?;
                            wrote = true;
                            #nested_after_update
                        }
                        ::halogen::form::ChildWrite::Create(#item_mut item) => {
                            policy.authorize_create().await?;
                            #(#take_nested)*
                            let #builder_mut create = relation(parent).create();
                            #create_setters
                            item.finish()?;
                            let child = create.await?;
                            field.run_hook(::halogen::form::ChildMoment::AfterCreate, &child, user).await?;
                            wrote = true;
                            #nested_after_create
                        }
                        ::halogen::form::ChildWrite::Keep(#keep_mut item, child) => {
                            #keep
                        }
                    }
                }
                for child in deletes {
                    #delete_one
                }
                ::core::result::Result::Ok(wrote)
            }
        }
    }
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
            keys_ref: quote!(&::halogen::form::ItemKeys::default()),
            take: TokenStream::new(),
            write_create: TokenStream::new(),
            write_update: TokenStream::new(),
            add_changes: TokenStream::new(),
            record: TokenStream::new(),
            theirs: TokenStream::new(),
            stored: TokenStream::new(),
        };
    }
    let roots: Vec<Node> = repeaters
        .iter()
        .enumerate()
        .map(|(index, repeater)| Node::of(repeater, index.to_string(), None))
        .collect();
    let all: Vec<&Node> = roots.iter().flat_map(Node::all).collect();
    let is_has_many = all.iter().map(|node| node.is_has_many());
    let column_checks = all.iter().map(|node| node.column_check(resource));
    let hook_checks = roots.iter().map(|root| {
        let name = &root.name;
        quote! {
            if let ::core::option::Option::Some(field) = form.has_many(#name) {
                problems.extend(field.hook_problems::<#user>(#name));
            }
        }
    });
    let types = all.iter().map(|node| node.related_type()).collect();
    let loads = all.iter().map(|node| node.load());
    let writes = all.iter().map(|node| node.write(user));
    let deletes = all
        .iter()
        .filter(|node| node.repeater.parent.is_some())
        .map(|node| node.delete_all(user));
    let takes = roots.iter().map(|root| {
        let name = &root.name;
        quote! {
            ::std::vec::Vec::push(
                &mut children,
                resource
                    .form
                    .has_many(#name)
                    .and_then(|field| ::halogen::form::Children::take(form, #name, field, keys)),
            );
        }
    });
    let adds = roots.iter().map(|root| {
        let (load, name) = (root.function("load"), &root.name);
        quote! {
            if let ::core::option::Option::Some(field) = resource.form.has_many(#name) {
                children.insert(::std::string::String::from(#name), #load(model, field, lock).await?);
            }
        }
    });
    let top_writes = roots.iter().map(|root| {
        let (load, write, name) = (root.function("load"), root.function("write"), &root.name);
        quote! {
            if let (::core::option::Option::Some(::core::option::Option::Some(items)), ::core::option::Option::Some(field)) =
                (children.next(), resource.form.has_many(#name))
            {
                let old = if created { Value::Null } else { #load(record, field, false).await? };
                let checked = checked.as_ref().map(|checked| checked.list(#name));
                if #write(user, record, items, field, related, created, checked).await? {
                    changes.push(::halogen::events::FieldChange {
                        field: ::std::string::String::from(#name),
                        old,
                        new: #load(record, field, false).await?,
                    });
                }
            }
        }
    });
    let fns = quote! {
        #(#is_has_many)*

        /// The items that the input writes through each has-many repeater, in `form()`'s order,
        /// with the keys that the save read from the input: `None` for a repeater that it doesn't
        /// write.
        fn take_children(
            resource: &#resource,
            form: &mut ::halogen::macro_support::FormInput,
            keys: &::halogen::form::ItemKeys,
        ) -> ::std::vec::Vec<::core::option::Option<::halogen::form::Children>> {
            let mut children = ::std::vec::Vec::new();
            #(#takes)*
            children
        }

        /// Writes the items that `take_children` took as the related records of `record`, which the
        /// save `created` or updated, inside the save's transaction (see `Repeater::has_many`). An
        /// update whose version check locked the related records passes the keys it saw, as
        /// `checked`. Returns the changes of the repeaters whose records changed, for the write's
        /// event: their items before, `null` on a create, and after.
        async fn write_children(
            resource: &#resource,
            user: &#user,
            record: &ResourceModel,
            children: ::std::vec::Vec<::core::option::Option<::halogen::form::Children>>,
            related: &[(&str, &dyn ::halogen::Resource<#user>)],
            created: bool,
            checked: ::core::option::Option<::halogen::form::ItemKeys>,
        ) -> ::laravel::Result<::std::vec::Vec<::halogen::events::FieldChange>> {
            let mut children = children.into_iter();
            let mut changes = ::std::vec::Vec::new();
            #(#top_writes)*
            ::core::result::Result::Ok(changes)
        }

        /// Adds the related records of each of the form's has-many repeaters to `record`, the JSON
        /// of `model`, as their items, as the edit page shows them when `format`, else as they are
        /// stored. A version check `lock`s them until the save's transaction ends, so that no other
        /// save changes or deletes them before it writes its items.
        async fn add_children(
            resource: &#resource,
            model: &ResourceModel,
            record: &mut Value,
            lock: bool,
            format: bool,
        ) -> ::laravel::Result<()> {
            let mut children = Map::new();
            #(#adds)*
            let children = if format {
                resource.form.format_states(Value::Object(children))?
            } else {
                Value::Object(children)
            };
            if let (Value::Object(record), Value::Object(children)) = (record, children) {
                record.extend(children);
            }
            ::core::result::Result::Ok(())
        }

        #(#loads)*

        #(#writes)*

        #(#deletes)*

        fn related_type<P, N: 'static>(_: fn(&P) -> ::laravel::db::Builder<N>) -> ::core::any::TypeId {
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

        /// Decodes an item's value of a column into the column's type, as `take` does a field's.
        fn take_child<N, T: ::halogen::form::FormValue>(
            item: &mut ::halogen::form::Child,
            column: ::laravel::model::Column<N, T>,
        ) -> ::core::option::Option<T::Input> {
            item.take::<T>(column.name())
        }

        /// An item's position, as the type of the order column.
        fn position<N, T: ::halogen::Position>(
            _: ::laravel::model::Column<N, T>,
            item: &::halogen::form::Child,
        ) -> ::laravel::Result<T> {
            item.position::<T>()
        }
    };
    HasManyCode {
        fns,
        boot_checks: quote!(#(#column_checks)* #(#hook_checks)*),
        types,
        keys: quote!(let item_keys = ::halogen::form::ItemKeys::of(&self.form, &input);),
        keys_ref: quote!(&item_keys),
        take: quote!(let children = take_children(self, &mut form, &item_keys);),
        write_create: quote!(
            let child_changes = write_children(self, user, &record, children, related, true, ::core::option::Option::None).await?;
        ),
        write_update: quote!(
            let child_changes = write_children(self, user, &record, children, related, false, checked_children).await?;
        ),
        add_changes: quote!(changes.extend(child_changes);),
        record: quote!(add_children(resource, model, &mut record, false, true).await?;),
        theirs: quote! {
            add_children(self, &record, &mut theirs, true, true).await?;
            if let Value::Object(theirs) = &theirs {
                checked_children = ::core::option::Option::Some(::halogen::form::ItemKeys::of(&self.form, theirs));
            }
        },
        stored: quote! {
            let mut stored = stored;
            add_children(self, &record, &mut stored, false, false).await?;
        },
        names,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repeaters(form: syn::ImplItemFn) -> Vec<HasManyRepeater> {
        has_many_repeaters(&syn::parse_quote!(Meetup), &form)
    }

    fn agenda() -> syn::ImplItemFn {
        syn::parse_quote! {
            fn form(form: Form<Meetup>) -> Form<Meetup> {
                form.components((
                    TextInput::new(Meetup::title),
                    Repeater::has_many(Meetup::agenda_items)
                        .schema(|item: Form<AgendaItem>| {
                            item.components((
                                TextInput::new(AgendaItem::title),
                                Repeater::has_many(AgendaItem::talks)
                                    .schema(|talk: Form<Talk>| {
                                        talk.components((TextInput::new(Talk::title), FileUpload::new(Talk::slides)))
                                    })
                                    .order_column(Talk::position),
                            ))
                        })
                        .after_create(async |item: &AgendaItem, user: &User| Ok(())),
                ))
            }
        }
    }

    #[test]
    fn a_repeater_in_the_items_is_the_items_own_and_binds_no_column_of_theirs() {
        let found = repeaters(agenda());
        assert_eq!(found.len(), 1);
        let agenda = &found[0];
        assert_eq!(agenda.relation, "agenda_items");
        assert!(agenda.parent.is_none());
        assert_eq!(agenda.columns, ["title"]);
        assert_eq!(agenda.nested.len(), 1);
        let talks = &agenda.nested[0];
        assert_eq!(talks.relation, "talks");
        assert!(
            talks
                .parent
                .as_ref()
                .is_some_and(|parent| parent.is_ident("AgendaItem"))
        );
        assert!(talks.related.as_ref().is_some_and(|related| related.is_ident("Talk")));
        assert_eq!(talks.columns, ["title", "slides"]);
        assert_eq!(
            talks.order_column.as_ref().map(ToString::to_string).as_deref(),
            Some("position")
        );
    }

    #[test]
    fn a_repeater_of_another_models_relation_in_the_items_is_none_of_theirs() {
        let form: syn::ImplItemFn = syn::parse_quote! {
            fn form(form: Form<Meetup>) -> Form<Meetup> {
                form.components((Repeater::has_many(Meetup::agenda_items).schema(|item| {
                    item.components((TextInput::new(AgendaItem::title), Repeater::has_many(Venue::rooms)))
                }),))
            }
        };
        assert!(repeaters(form)[0].nested.is_empty());
    }

    #[test]
    fn the_items_are_written_depth_first_and_their_records_deleted_after() {
        let found = repeaters(agenda());
        let code = has_many_code(&format_ident!("MeetupResource"), &syn::parse_quote!(User), &found);
        let fns = code.fns.to_string();
        for function in [
            "async fn write_children_0 (",
            "async fn write_children_0_0 (",
            "async fn load_children_0_0 (",
            "async fn delete_children_0_0 (",
        ] {
            assert!(fns.contains(function), "{function}");
        }
        assert!(
            !fns.contains("async fn delete_children_0 ("),
            "a form's own repeater deletes in its own write"
        );
        assert!(
            fns.contains(
                "let relation : fn (& AgendaItem) -> :: laravel :: db :: Builder < _ > = AgendaItem :: talks ;"
            ),
            "{fns}"
        );
        assert!(
            fns.contains("let child = create . await ? ;"),
            "a created record writes its items' records"
        );
        assert!(
            fns.contains("wrote |= write_children_0_0 (user , & child , items , nested , related , true , checked)"),
            "{fns}"
        );
        assert!(
            fns.contains("if ! children . is_empty () && ! field . is_deletable ()"),
            "a kept nested repeater refuses its parent's delete"
        );
        let types: Vec<String> = code.types.iter().map(ToString::to_string).collect();
        assert_eq!(
            types,
            [
                "(\"agenda_items\" , related_type (ResourceModel :: agenda_items))",
                "(\"agenda_items.talks\" , related_type (AgendaItem :: talks))",
            ]
        );
        let checks = code.boot_checks.to_string();
        assert!(checks.contains("form . has_many (\"agenda_items.talks\")"), "{checks}");
        assert!(
            checks.contains("field . hook_problems :: < User > (\"agenda_items\")"),
            "{checks}"
        );
        assert_eq!(code.keys_ref.to_string(), "& item_keys");
    }
}
