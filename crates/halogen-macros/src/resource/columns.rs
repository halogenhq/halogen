//! The model's columns that a resource's methods name, read from their bodies.

use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::visit::{self, Visit};
use syn::{Expr, Ident};

use super::projection::column_name;

/// The name of the column that titles the records, `title`, as an `Option<&str>` expression.
pub(crate) fn title_name(title: Option<&Ident>) -> TokenStream {
    match title {
        Some(title) => {
            let name = column_name(title);
            quote_spanned!(title.span()=> ::core::option::Option::Some(#name))
        }
        None => quote!(::core::option::Option::None),
    }
}

/// The model's columns that `table()` names in the first argument of its calls of `method`: as `id`
/// and `slug` in `.searchable((Post::id, Post::slug))`, which adds them to the search,
/// `last_name` in `.sortable_by([Subscriber::last_name])`, or `published_at` in
/// `.default_sort(Post::published_at, SortDirection::Desc)`. A column's own `searchable()` takes no
/// argument.
pub(super) fn named_columns(model: &syn::Path, table: &syn::ImplItemFn, method: &str) -> Vec<Ident> {
    struct Calls<'a> {
        model: &'a Ident,
        method: &'a str,
        columns: Vec<Ident>,
    }

    struct Columns<'a, 'b>(&'b mut Calls<'a>);

    impl<'ast> Visit<'ast> for Calls<'_> {
        fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
            if call.method == self.method
                && let Some(first) = call.args.first()
            {
                Columns(self).visit_expr(first);
            }
            visit::visit_expr_method_call(self, call);
        }

        fn visit_item_fn(&mut self, _: &'ast syn::ItemFn) {}
    }

    impl<'ast> Visit<'ast> for Columns<'_, '_> {
        fn visit_expr_path(&mut self, path: &'ast syn::ExprPath) {
            if let [.., model, column] = &path.path.segments.iter().collect::<Vec<_>>()[..]
                && model.ident == *self.0.model
                && !self.0.columns.contains(&column.ident)
            {
                self.0.columns.push(column.ident.clone());
            }
        }
    }

    let mut calls = Calls {
        model: &model.segments.last().expect("a path has a segment").ident,
        method,
        columns: Vec::new(),
    };
    calls.visit_block(&table.block);
    calls.columns
}

/// The model's columns that `rules()` puts rules on, as `user_id` in
/// `Rules::new().field(Post::user_id, [..])`.
pub(super) fn ruled_columns(model: &syn::Path, rules: &syn::ImplItemFn) -> Vec<Ident> {
    struct Calls<'a> {
        model: &'a Ident,
        columns: Vec<Ident>,
    }

    impl<'ast> Visit<'ast> for Calls<'_> {
        fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
            if call.method == "field"
                && let Some(Expr::Path(path)) = call.args.first()
                && let [.., model, column] = &path.path.segments.iter().collect::<Vec<_>>()[..]
                && model.ident == *self.model
                && !self.columns.contains(&column.ident)
            {
                self.columns.push(column.ident.clone());
            }
            visit::visit_expr_method_call(self, call);
        }

        fn visit_item_fn(&mut self, _: &'ast syn::ItemFn) {}
    }

    let mut calls = Calls {
        model: &model.segments.last().expect("a path has a segment").ident,
        columns: Vec::new(),
    };
    calls.visit_block(&rules.block);
    calls.columns
}
