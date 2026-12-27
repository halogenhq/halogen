use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::visit::{self, Visit};
use syn::{Expr, ExprCall, ExprMethodCall, Ident, ItemFn, LitStr};

use crate::columns::{RelatedKind, chain_root, constructs, is_has_many, related_layout, writes_related};

// A has-many repeater, or a layout over the one record of a relation, whose fields are written the same way.
pub(super) struct HasManyRepeater {
    pub(super) layout: Option<RelatedKind>,
    pub(super) relation: Ident,
    pub(super) parent: Option<syn::Path>,
    pub(super) related: Option<syn::Path>,
    pub(super) columns: Vec<Ident>,
    pub(super) order_column: Option<Ident>,
    pub(super) nested: Vec<HasManyRepeater>,
}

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
    pub(super) model: Option<&'a Ident>,
    pub(super) nested: bool,
    pub(super) found: Vec<HasManyRepeater>,
}

impl HasManyFinder<'_> {
    // Only the form's own layouts edit a related record: the form fails the boot with one in its items.
    fn repeats(&self, call: &ExprCall) -> bool {
        is_has_many(call) || (!self.nested && related_layout(call).is_some())
    }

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
                layout: related_layout(root),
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
            Some(root) if self.repeats(root) => self.add(root, Some(call)),
            _ => visit::visit_expr_method_call(self, call),
        }
    }

    fn visit_expr_call(&mut self, call: &'ast ExprCall) {
        if self.repeats(call) {
            self.add(call, None);
        } else {
            visit::visit_expr_call(self, call);
        }
    }

    fn visit_item_fn(&mut self, _: &'ast ItemFn) {}
}

#[derive(Default)]
pub(super) struct ItemColumns {
    pub(super) found: Vec<(syn::Path, Ident, bool)>,
}

impl<'ast> Visit<'ast> for ItemColumns {
    fn visit_expr_call(&mut self, call: &'ast ExprCall) {
        if writes_related(call) {
            return;
        }
        if let Some((model, column)) = split_path(call.args.first()) {
            let is_constructor = matches!(&*call.func, Expr::Path(function) if function.path.segments.len() > 1);
            self.found.push((model, column, is_constructor));
        }
        // A polymorphic relation's select writes its key to the column of its second argument.
        if constructs(call, &["MorphToSelect"])
            && let Some((model, column)) = split_path(call.args.iter().nth(1))
        {
            self.found.push((model, column, false));
        }
        visit::visit_expr_call(self, call);
    }

    fn visit_expr_method_call(&mut self, call: &'ast ExprMethodCall) {
        if !chain_root(call).is_some_and(writes_related) {
            visit::visit_expr_method_call(self, call);
        }
    }

    fn visit_item_fn(&mut self, _: &'ast ItemFn) {}
}

pub(super) fn split_path(argument: Option<&Expr>) -> Option<(syn::Path, Ident)> {
    let Some(Expr::Path(argument)) = argument else {
        return None;
    };
    let mut model = argument.path.clone();
    let column = model.segments.pop()?.ident;
    model.segments.pop_punct();
    (!model.segments.is_empty()).then_some((model, column))
}

pub(super) fn same_path(a: &syn::Path, b: &syn::Path) -> bool {
    quote!(#a).to_string() == quote!(#b).to_string()
}

pub(super) struct HasManyCode {
    pub(super) names: Vec<LitStr>,
    pub(super) facts: Vec<TokenStream>,
    pub(super) items: TokenStream,
    pub(super) boot_checks: TokenStream,
    pub(super) types: Vec<TokenStream>,
}

struct Node<'a> {
    repeater: &'a HasManyRepeater,
    path: LitStr,
    name: LitStr,
    parent: TokenStream,
    nested: Vec<Node<'a>>,
}

impl<'a> Node<'a> {
    fn of(repeater: &'a HasManyRepeater, path: Option<&str>) -> Self {
        let relation = repeater.relation.unraw().to_string();
        let path_text = path.map_or_else(|| relation.clone(), |path| format!("{path}.{relation}"));
        let parent = repeater
            .parent
            .as_ref()
            .map_or_else(|| quote!(ResourceModel), |parent| quote!(#parent));
        let nested = repeater
            .nested
            .iter()
            .map(|nested| Node::of(nested, Some(&path_text)))
            .collect();
        Node {
            repeater,
            path: LitStr::new(&path_text, repeater.relation.span()),
            name: LitStr::new(&relation, repeater.relation.span()),
            parent,
            nested,
        }
    }

    fn all(&self) -> Vec<&Node<'a>> {
        std::iter::once(self)
            .chain(self.nested.iter().flat_map(Node::all))
            .collect()
    }

    // Every relation's method returns the same query, so the model's field tells which one it is.
    fn relates(&self) -> TokenStream {
        let (parent, relation) = (&self.parent, &self.repeater.relation);
        let kind = match self.repeater.layout {
            None => quote!(HasMany),
            Some(RelatedKind::BelongsTo) => quote!(BelongsTo),
            Some(RelatedKind::HasOne) => quote!(HasOne),
        };
        quote_spanned!(relation.span()=>
            const _: fn(&#parent) = |model| {
                let _: &::laravel::model::#kind<_> = &model.#relation;
            };
        )
    }

    fn related_type(&self) -> TokenStream {
        let (parent, relation, path) = (&self.parent, &self.repeater.relation, &self.path);
        quote_spanned!(relation.span()=> (#path, related_type(#parent::#relation)))
    }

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
        let holder = match repeater.layout {
            None => format!("the `{}` repeater's items", path.value()),
            Some(_) => format!("the `{}` relation's record", path.value()),
        };
        quote! {
            if let ::core::option::Option::Some(field) = form.has_many(#path) {
                let columns: &[&str] = &[#columns];
                for item in field.fields().iter().filter(|item| !columns.contains(*item)) {
                    problems.push(::std::format!(
                        "{} can't save the `{item}` field of {}: write its column as `{}::{item}` in its `schema`",
                        ::core::stringify!(#resource),
                        #holder,
                        #related,
                    ));
                }
            }
        }
    }

    // The repeater's related records, which the engine writes through the related model's setters.
    fn fact(&self) -> TokenStream {
        let repeater = self.repeater;
        let (parent, relation, path, name) = (&self.parent, &repeater.relation, &self.path, &self.name);
        let setters = |builder: TokenStream| {
            let related = repeater.related.as_ref();
            let columns = repeater.columns.iter().map(|column| {
                quote_spanned!(column.span()=>
                    if let ::core::option::Option::Some(value) = take_child(item, #related::#column) {
                        #builder = through(&#related::#column, #builder).#column(value);
                    }
                )
            });
            let order = repeater.order_column.as_ref().map(|column| {
                quote_spanned!(column.span()=>
                    #builder = through(&#related::#column, #builder).#column(position(#related::#column, item)?);
                )
            });
            quote!(#(#columns)* #order)
        };
        let builder_mut = (!repeater.columns.is_empty() || repeater.order_column.is_some()).then(|| quote!(mut));
        let (create_setters, update_setters) = (setters(quote!(create)), setters(quote!(update)));
        let relation = quote_spanned!(relation.span()=> {
            let relation: fn(&#parent) -> ::laravel::db::Builder<_> = #parent::#relation;
            relation
        });
        let nested = self.nested.iter().map(Node::fact);
        let writes = quote! {
            |query, item| ::std::boxed::Box::pin(async move {
                let #builder_mut create = ::halogen::macro_support::tenant_create(query)?;
                #create_setters
                item.finish()?;
                create.await
            }),
            |child, item| ::std::boxed::Box::pin(async move {
                let #builder_mut update = child.update();
                #update_setters
                item.finish()?;
                update.await?;
                ::core::result::Result::<(), ::laravel::Error>::Ok(())
            }),
            |child| ::std::boxed::Box::pin(child.delete())
        };
        let unique = self.unique_rules();
        let fact = match (repeater.layout, &repeater.related) {
            (Some(RelatedKind::BelongsTo), Some(related)) => quote! {
                ::halogen::macro_support::ChildFact::belongs_to(
                    #name,
                    #relation,
                    || #related::query(),
                    #writes,
                    #unique,
                )
            },
            (Some(_), _) => quote! {
                ::halogen::macro_support::ChildFact::new(#path, #name, #relation, #writes).has_one(#unique)
            },
            (None, _) => quote!(::halogen::macro_support::ChildFact::new(#path, #name, #relation, #writes)),
        };
        quote!(#fact.nested(::std::vec![#(#nested),*]))
    }

    fn unique_rules(&self) -> TokenStream {
        let columns = self.repeater.related.iter().flat_map(|related| {
            self.repeater.columns.iter().map(move |column| {
                quote_spanned!(column.span()=>
                    if column == ::laravel::model::Column::name(&#related::#column) {
                        return (&Lookup(#related::#column)).rule();
                    }
                )
            })
        });
        quote! {
            |column| {
                let _ = column;
                #(#columns)*
                ::core::option::Option::None
            }
        }
    }
}

// The `#[belongs_to]` relations whose records the form's layouts edit, which a save writes before the form's record.
pub(super) fn preceding(repeaters: &[HasManyRepeater]) -> Vec<Ident> {
    repeaters
        .iter()
        .filter(|repeater| repeater.layout == Some(RelatedKind::BelongsTo) && repeater.related.is_some())
        .map(|repeater| repeater.relation.clone())
        .collect()
}

pub(super) fn has_many_code(resource: &Ident, user: &syn::Path, repeaters: &[HasManyRepeater]) -> HasManyCode {
    let roots: Vec<Node> = repeaters.iter().map(|repeater| Node::of(repeater, None)).collect();
    let names = roots.iter().map(|root| root.name.clone()).collect();
    if roots.is_empty() {
        return HasManyCode {
            names,
            facts: Vec::new(),
            items: TokenStream::new(),
            boot_checks: TokenStream::new(),
            types: Vec::new(),
        };
    }
    let all: Vec<&Node> = roots.iter().flat_map(Node::all).collect();
    let relates = all.iter().map(|node| node.relates());
    let column_checks = all.iter().map(|node| node.column_check(resource));
    let hook_checks = roots.iter().map(|root| {
        let name = &root.name;
        quote! {
            if let ::core::option::Option::Some(field) = form.has_many(#name) {
                problems.extend(field.hook_problems::<#user>(#name));
            }
        }
    });
    let items = quote! {
        #(#relates)*

        fn related_type<P, N: 'static>(_: fn(&P) -> ::laravel::db::Builder<N>) -> ::halogen::macro_support::ModelType {
            ::halogen::macro_support::ModelType::of::<N>()
        }

        /// Decodes an item's value of a column into the column's type, as `take` does a field's.
        fn take_child<N, T: ::halogen::form::FormValue>(
            item: &mut ::halogen::form::Child,
            column: ::laravel::model::Column<N, T>,
        ) -> ::core::option::Option<T::Input> {
            item.take::<T>(column.name())
        }

        /// The record that the save created for the form's layout over a `#[belongs_to]` relation.
        #[allow(dead_code)]
        fn take_related<N: ::core::marker::Send + ::core::marker::Sync + 'static>(
            form: &mut ::halogen::macro_support::FormInput,
            name: &str,
            _: fn(&ResourceModel) -> ::laravel::db::Builder<N>,
        ) -> ::laravel::Result<::core::option::Option<N>> {
            form.take_related::<N>(name)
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
        facts: roots.iter().map(Node::fact).collect(),
        items,
        boot_checks: quote!(#(#column_checks)* #(#hook_checks)*),
        types: all.iter().map(|node| node.related_type()).collect(),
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
    fn a_layout_over_a_related_record_is_the_forms_own_and_binds_the_records_columns() {
        let form: syn::ImplItemFn = syn::parse_quote! {
            fn form(form: Form<Order>) -> Form<Order> {
                form.components((
                    Group::belongs_to(Order::customer)
                        .label("Buyer")
                        .schema(|customer: Form<Customer>| {
                            customer.components((
                                TextInput::new(Customer::email).unique(),
                                Repeater::has_many(Customer::addresses)
                                    .schema(|address: Form<Address>| address.components((TextInput::new(Address::city),))),
                            ))
                        })
                        .visible_when(field(Order::status).eq("open"))
                        .columns(2),
                    layouts::Fieldset::has_one(Order::invoice)
                        .schema(|invoice| invoice.components((TextInput::new(Invoice::number),))),
                ))
            }
        };
        let found = has_many_repeaters(&syn::parse_quote!(Order), &form);
        let [customer, invoice] = &found[..] else {
            panic!("found {} layouts", found.len());
        };
        assert_eq!(customer.layout, Some(RelatedKind::BelongsTo));
        assert_eq!(customer.columns, ["email"]);
        assert_eq!(customer.nested.len(), 1);
        assert!(
            customer
                .related
                .as_ref()
                .is_some_and(|related| related.is_ident("Customer"))
        );
        assert_eq!(invoice.layout, Some(RelatedKind::HasOne));
        assert_eq!(invoice.columns, ["number"]);
        assert_eq!(preceding(&found), ["customer"]);
        let own = crate::columns::bound_columns(&syn::parse_quote!(Order), &form);
        assert!(own.columns.is_empty(), "the order's columns are {:?}", own.columns);
    }

    #[test]
    fn an_items_polymorphic_relation_binds_its_type_and_its_key() {
        let form: syn::ImplItemFn = syn::parse_quote! {
            fn form(form: Form<Publication>) -> Form<Publication> {
                form.components((Repeater::has_many(Publication::issues).schema(|issue: Form<Issue>| {
                    issue.components((MorphToSelect::new(
                        Issue::lead_type,
                        Issue::lead_id,
                        (MorphToSelectType::new(Post::title),),
                    ),))
                }),))
            }
        };
        let found = has_many_repeaters(&syn::parse_quote!(Publication), &form);
        assert_eq!(found[0].columns, ["lead_type", "lead_id"]);
    }

    #[test]
    fn a_layout_over_a_related_record_in_the_items_is_left_to_the_boot() {
        let form: syn::ImplItemFn = syn::parse_quote! {
            fn form(form: Form<Meetup>) -> Form<Meetup> {
                form.components((Repeater::has_many(Meetup::agenda_items).schema(|item| {
                    item.components((
                        TextInput::new(AgendaItem::title),
                        Group::belongs_to(AgendaItem::speaker)
                            .schema(|speaker| speaker.components((TextInput::new(Speaker::name),))),
                    ))
                }),))
            }
        };
        let agenda = &repeaters(form)[0];
        assert!(agenda.nested.is_empty());
        assert_eq!(agenda.columns, ["title"]);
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
}
