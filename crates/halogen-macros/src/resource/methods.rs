//! The resource's methods that a table's filters, searches, sorts, tabs and ternary filters call
//! by name, with the signatures that they take.

use syn::visit::{self, Visit};
use syn::{Expr, Ident, ImplItem, LitStr};

use super::hooks::takes_guests;
use crate::columns::is_relationship_constraint;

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
