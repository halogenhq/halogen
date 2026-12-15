//! The resource's methods that a table's filters, searches, sorts, tabs and ternary filters call
//! by name, with the signatures that they take. They aren't hooks, so the attribute takes them out
//! of the hooks' `impl` into an inherent one.

use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::visit::{self, Visit};
use syn::{Expr, Ident, ImplItem, ImplItemFn, LitStr, Type};

use crate::columns::is_relationship_constraint;

/// Whether `function`'s second parameter, the user of a marked method, is an `Option`, as in
/// `user: Option<&User>`, so that a guest's list runs it with `None`. A method that takes `&User`
/// reaches no record for a guest, as a policy method that takes `&User` denies one.
fn takes_guests(function: &ImplItemFn) -> bool {
    let Some(syn::FnArg::Typed(user)) = function.sig.inputs.iter().nth(1) else {
        return false;
    };
    matches!(&*user.ty, Type::Path(path) if path.path.segments.last().is_some_and(|segment| segment.ident == "Option"))
}

/// `call`, a marked method's call with `user`, for a user or a guest: a method that `takes_guests`
/// runs with `user` as it is, and one that takes `&User` runs for a user, while a guest reaches no
/// record of `builder`.
fn guarded(takes_guests: bool, builder: TokenStream, call: TokenStream) -> TokenStream {
    match takes_guests {
        true => call,
        false => quote! {
            match user {
                ::core::option::Option::Some(user) => #call,
                ::core::option::Option::None => reaches_nothing(#builder),
            }
        },
    }
}

/// A method that applies a `QueryFilter` of the table, as in `#[filter("mine")] fn mine(..)`.
pub(super) struct FilterMethod {
    pub(super) name: LitStr,
    pub(super) method: Ident,
    /// Whether the method takes `Option<&User>`, which a guest's list runs it with.
    pub(super) takes_guests: bool,
}

/// The methods that `#[filter("name")]` marks (see [`named_methods`]).
pub(super) fn filter_methods(items: &mut [ImplItem], signature: &str) -> syn::Result<Vec<FilterMethod>> {
    named_methods(items, Marked::FILTER, signature)
}

/// An attribute that names a method that the resource's table applies by name, as `#[filter("mine")]`.
pub(super) struct Marked {
    /// The attribute: `filter`.
    pub(super) attribute: &'static str,
    /// What the method applies, in the errors: `filter`.
    pub(super) what: &'static str,
    /// A name for the errors' example: `mine`.
    pub(super) example: &'static str,
}

impl Marked {
    const FILTER: Self = Self::new("filter", "filter", "mine");
    pub(super) const SEARCH: Self = Self::new("search", "search", "full_text");
    pub(super) const SORT: Self = Self::new("sort", "sort", "next_occurrence");
    pub(super) const TAB: Self = Self::new("tab", "tab", "scheduled");
    pub(super) const TERNARY: Self = Self::new("ternary", "ternary filter", "has_comments");

    const fn new(attribute: &'static str, what: &'static str, example: &'static str) -> Self {
        Self {
            attribute,
            what,
            example,
        }
    }
}

/// The methods that `marked`'s attribute marks, as in `#[filter("mine")]`, whose attributes it takes
/// off, since the compiler knows no such attribute. `signature` is such a method's, after its name,
/// for the errors.
pub(super) fn named_methods(items: &mut [ImplItem], marked: Marked, signature: &str) -> syn::Result<Vec<FilterMethod>> {
    let Marked {
        attribute,
        what,
        example,
    } = marked;
    let mut methods: Vec<FilterMethod> = Vec::new();
    for item in items {
        let ImplItem::Fn(function) = item else {
            continue;
        };
        let (marks, attrs) = std::mem::take(&mut function.attrs)
            .into_iter()
            .partition::<Vec<_>, _>(|attr| attr.path().is_ident(attribute));
        function.attrs = attrs;
        let ident = &function.sig.ident;
        let mut marks = marks.into_iter();
        let Some(mark) = marks.next() else {
            continue;
        };
        if let Some(extra) = marks.next() {
            return Err(syn::Error::new_spanned(
                extra,
                format!("a method applies one {what}: remove this `#[{attribute}]`"),
            ));
        }
        let name: LitStr = mark.parse_args().map_err(|error| {
            syn::Error::new(
                error.span(),
                format!("expected the {what}'s name, as in `#[{attribute}(\"{example}\")] fn {ident}{signature}`"),
            )
        })?;
        if let Some(asyncness) = function.sig.asyncness {
            return Err(syn::Error::new_spanned(
                asyncness,
                format!(
                    "a {what} builds the query rather than running it, so it isn't `async`: `fn {ident}{signature}`"
                ),
            ));
        }
        if methods.iter().any(|method| method.name.value() == name.value()) {
            return Err(syn::Error::new_spanned(
                &name,
                format!("another method already applies the {what} {:?}", name.value()),
            ));
        }
        methods.push(FilterMethod {
            name,
            method: ident.clone(),
            takes_guests: takes_guests(function),
        });
    }
    Ok(methods)
}

/// The names of the `QueryFilter::new("name")` calls in `table()`.
pub(super) fn query_filter_names(table: &syn::ImplItemFn) -> Vec<LitStr> {
    struct Calls(Vec<LitStr>);

    impl<'ast> Visit<'ast> for Calls {
        fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
            if let syn::Expr::Path(path) = &*call.func
                && let [.., filter, new] = &path.path.segments.iter().collect::<Vec<_>>()[..]
                && filter.ident == "QueryFilter"
                && new.ident == "new"
                && let Some(syn::Expr::Lit(syn::ExprLit {
                    lit: syn::Lit::Str(name),
                    ..
                })) = call.args.first()
            {
                self.0.push(name.clone());
            }
            visit::visit_expr_call(self, call);
        }

        fn visit_item_fn(&mut self, _: &'ast syn::ItemFn) {}
    }

    let mut calls = Calls(Vec::new());
    calls.visit_block(&table.block);
    calls.0
}

/// The relations of the model `model` that `RelationshipConstraint::new(Model::relation)` calls in
/// `table()` constrain.
pub(super) fn constraint_relations(model: &syn::Path, table: &syn::ImplItemFn) -> Vec<Ident> {
    struct Calls<'a> {
        model: &'a Ident,
        relations: Vec<Ident>,
    }

    impl<'ast> Visit<'ast> for Calls<'_> {
        fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
            if is_relationship_constraint(call)
                && let Some(Expr::Path(argument)) = call.args.first()
                && let [.., model, relation] = &argument.path.segments.iter().collect::<Vec<_>>()[..]
                && model.ident == *self.model
                && !self.relations.contains(&relation.ident)
            {
                self.relations.push(relation.ident.clone());
            }
            visit::visit_expr_call(self, call);
        }

        fn visit_item_fn(&mut self, _: &'ast syn::ItemFn) {}
    }

    let mut calls = Calls {
        model: &model.segments.last().expect("a path has a segment").ident,
        relations: Vec::new(),
    };
    calls.visit_block(&table.block);
    calls.relations
}

/// A method name for the filter `name`, as `has_comments` for `has-comments`.
pub(super) fn filter_ident(name: &LitStr) -> String {
    name.value()
        .chars()
        .map(|character| if character.is_alphanumeric() { character } else { '_' })
        .collect()
}

/// The resource's methods that its table applies by name, which [`Marks::take`] takes from the
/// `impl` with their marks.
pub(super) struct Marks {
    pub(super) filter: Vec<FilterMethod>,
    pub(super) search: Vec<FilterMethod>,
    pub(super) sort: Vec<FilterMethod>,
    pub(super) tab: Vec<FilterMethod>,
    pub(super) ternary: Vec<FilterMethod>,
    /// The marked methods, which the expansion declares in an inherent `impl` of the resource.
    pub(super) methods: Vec<ImplItem>,
    /// A `#[filter]` method's signature after its name, for the errors.
    filter_signature: String,
}

/// The arms of the `match` that calls each marked method by its name.
pub(super) struct MarkedCalls {
    pub(super) filter: Vec<TokenStream>,
    pub(super) search: Vec<TokenStream>,
    pub(super) sort: Vec<TokenStream>,
    pub(super) tab: Vec<TokenStream>,
    pub(super) ternary: Vec<TokenStream>,
}

impl Marks {
    /// The marked methods of `items`, an `impl` of a resource of `model_name` for `user_name`, which
    /// it takes out of `items`.
    pub(super) fn take(items: &mut Vec<ImplItem>, model_name: &Ident, user_name: &Ident) -> syn::Result<Self> {
        let filter_signature = format!(
            "(query: Builder<{model_name}>, user: &{user_name}, value: &FilterValue) -> Builder<{model_name}>`, or with \
             a form, `input: &YourInput"
        );
        let filter_methods = filter_methods(items, &filter_signature)?;
        let search_signature =
            format!("(query: Builder<{model_name}>, user: &{user_name}, search: &str) -> Builder<{model_name}>");
        let search_methods = named_methods(items, Marked::SEARCH, &search_signature)?;
        let sort_signature = format!("(query: Builder<{model_name}>, direction: Direction) -> Builder<{model_name}>");
        let sort_methods = named_methods(items, Marked::SORT, &sort_signature)?;
        let tab_signature = format!("(query: Builder<{model_name}>, user: &{user_name}) -> Builder<{model_name}>");
        let tab_methods = named_methods(items, Marked::TAB, &tab_signature)?;
        let ternary_signature =
            format!("(query: Builder<{model_name}>, user: &{user_name}, value: Option<bool>) -> Builder<{model_name}>");
        let ternary_methods = named_methods(items, Marked::TERNARY, &ternary_signature)?;
        let marked: Vec<&Ident> = [
            &filter_methods,
            &search_methods,
            &sort_methods,
            &tab_methods,
            &ternary_methods,
        ]
        .into_iter()
        .flatten()
        .map(|method| &method.method)
        .collect();
        let (methods, hooks): (Vec<ImplItem>, Vec<ImplItem>) = std::mem::take(items)
            .into_iter()
            .partition(|item| matches!(item, ImplItem::Fn(function) if marked.contains(&&function.sig.ident)));
        *items = hooks;
        Ok(Self {
            filter: filter_methods,
            search: search_methods,
            sort: sort_methods,
            tab: tab_methods,
            ternary: ternary_methods,
            methods,
            filter_signature,
        })
    }

    /// The check that each `QueryFilter::new(name)` of `table` has a `#[filter(name)]` method.
    pub(super) fn check_query_filters(&self, table: &syn::ImplItemFn) -> syn::Result<()> {
        let (filter_methods, filter_signature) = (&self.filter, &self.filter_signature);
        for name in query_filter_names(table) {
            if !filter_methods.iter().any(|method| method.name.value() == name.value()) {
                return Err(syn::Error::new_spanned(
                    &name,
                    format!(
                        "`QueryFilter::new({name:?})` needs a method that applies it: \
                         `#[filter({name:?})] fn {ident}{filter_signature}` in this `impl`",
                        name = name.value(),
                        ident = filter_ident(&name),
                    ),
                ));
            }
        }
        Ok(())
    }

    /// The calls of the marked methods of `resource`.
    pub(super) fn calls(&self, resource: &Ident) -> MarkedCalls {
        let (filter_methods, search_methods, sort_methods, tab_methods, ternary_methods) =
            (&self.filter, &self.search, &self.sort, &self.tab, &self.ternary);
        let filter_calls = filter_methods.iter().map(
            |FilterMethod {
                 name,
                 method,
                 takes_guests,
             }| {
                let call = guarded(
                    *takes_guests,
                    quote!(builder),
                    quote_spanned!(method.span()=> #resource::#method(builder, user, &argument)),
                );
                quote_spanned!(method.span()=> #name => match ::halogen::macro_support::filter_argument(value) {
                ::core::option::Option::Some(argument) => #call,
                ::core::option::Option::None => builder,
            },)
            },
        );
        let search_calls = search_methods.iter().map(
            |FilterMethod {
                 name,
                 method,
                 takes_guests,
             }| {
                let call = guarded(
                    *takes_guests,
                    quote!(builder),
                    quote_spanned!(method.span()=> #resource::#method(builder, user, search)),
                );
                quote_spanned!(method.span()=> #name => #call,)
            },
        );
        let sort_calls = sort_methods.iter().map(|FilterMethod { name, method, .. }| {
            quote_spanned!(method.span()=> #name => #resource::#method(builder, direction),)
        });
        let tab_calls = tab_methods.iter().map(
            |FilterMethod {
                 name,
                 method,
                 takes_guests,
             }| {
                let call = guarded(
                    *takes_guests,
                    quote!(builder),
                    quote_spanned!(method.span()=> #resource::#method(builder, user)),
                );
                quote_spanned!(method.span()=> #name => #call,)
            },
        );
        let ternary_calls = ternary_methods.iter().map(
            |FilterMethod {
                 name,
                 method,
                 takes_guests,
             }| {
                let call = guarded(
                    *takes_guests,
                    quote!(builder),
                    quote_spanned!(method.span()=> #resource::#method(builder, user, value)),
                );
                quote_spanned!(method.span()=> #name => #call,)
            },
        );
        MarkedCalls {
            filter: filter_calls.collect(),
            search: search_calls.collect(),
            sort: sort_calls.collect(),
            tab: tab_calls.collect(),
            ternary: ternary_calls.collect(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_marked_method_runs_for_guests_when_its_user_is_an_option() {
        let method = |function: &str| takes_guests(&syn::parse_str::<ImplItemFn>(function).unwrap());
        assert!(method(
            "fn mine(query: Builder<Post>, user: Option<&User>, _: &FilterValue) -> Builder<Post> { query }"
        ));
        assert!(method(
            "fn mine(query: Builder<Post>, user: core::option::Option<&User>, _: &FilterValue) -> Builder<Post> { query }"
        ));
        assert!(!method(
            "fn mine(query: Builder<Post>, user: &User, _: &FilterValue) -> Builder<Post> { query }"
        ));
        assert!(!method("fn sort(query: Builder<Post>) -> Builder<Post> { query }"));
    }
}
