use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::visit::{self, Visit};
use syn::{Expr, Ident};

use super::projection::column_name;
use crate::args::{Args, GlobalColumn};
use crate::columns::list_items;

pub(crate) fn title_name(title: Option<&Ident>) -> TokenStream {
    match title {
        Some(title) => {
            let name = column_name(title);
            quote_spanned!(title.span()=> ::core::option::Option::Some(#name))
        }
        None => quote!(::core::option::Option::None),
    }
}

pub(super) fn record_title_attribute(title: Option<&Ident>) -> TokenStream {
    match title {
        Some(title) => {
            let name = column_name(title);
            quote_spanned!(title.span()=> ::core::option::Option::Some(::std::string::String::from(#name)))
        }
        None => quote!(::core::option::Option::None),
    }
}

// The relation and the related column of a `relationship(..)` call or a pair aren't columns of the model.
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
                // A pair in a list of columns, as `(Post::user, User::email)`, is a related record's
                // column.
                for item in list_items(first) {
                    if !matches!(item, Expr::Tuple(_)) {
                        Columns(self).visit_expr(item);
                    }
                }
            }
            visit::visit_expr_method_call(self, call);
        }

        fn visit_item_fn(&mut self, _: &'ast syn::ItemFn) {}
    }

    impl<'ast> Visit<'ast> for Columns<'_, '_> {
        fn visit_expr_call(&mut self, call: &'ast syn::ExprCall) {
            let is_relationship = matches!(
                &*call.func,
                Expr::Path(function) if function.path.segments.last().is_some_and(|name| name.ident == "relationship")
            );
            if !is_relationship {
                visit::visit_expr_call(self, call);
            }
        }

        fn visit_expr_path(&mut self, path: &'ast syn::ExprPath) {
            if let [.., model, column] = &path.path.segments.iter().collect::<Vec<_>>()[..]
                && model.ident == *self.0.model
                && !self.0.columns.contains(&column.ident)
            {
                self.0.columns.push(column.ident.clone());
            }
        }

        // What a closure names is for its own query, such as a relation that it counts.
        fn visit_expr_closure(&mut self, _: &'ast syn::ExprClosure) {}
    }

    let mut calls = Calls {
        model: &model.segments.last().expect("a path has a segment").ident,
        method,
        columns: Vec::new(),
    };
    calls.visit_block(&table.block);
    calls.columns
}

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

pub(super) fn search_columns(args: &Args, table: &syn::ImplItemFn, table_columns: &[Ident]) -> Vec<Ident> {
    let global_columns = args.global_search.iter().flat_map(|global| &global.columns);
    let global_model_columns = global_columns.filter_map(|column| match column {
        GlobalColumn::Model(column) => Some(column.clone()),
        GlobalColumn::Relation { .. } => None,
    });
    let named = ["searchable", "searchable_by"]
        .into_iter()
        .flat_map(|method| named_columns(&args.model, table, method))
        .chain(global_model_columns);
    with_columns(table_columns, named)
}

pub(super) fn sort_columns(model: &syn::Path, table: &syn::ImplItemFn, table_columns: &[Ident]) -> Vec<Ident> {
    let named = [
        "sortable_by",
        "default_sort",
        "default_sort_by",
        "groups",
        "default_group",
    ]
    .into_iter()
    .flat_map(|method| named_columns(model, table, method));
    with_columns(table_columns, named)
}

pub(super) fn with_columns(columns: &[Ident], more: impl Iterator<Item = Ident>) -> Vec<Ident> {
    let mut columns = columns.to_vec();
    for column in more {
        if !columns.contains(&column) {
            columns.push(column);
        }
    }
    columns
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_search_and_a_sort_take_the_columns_that_only_their_calls_name() {
        let table: syn::ImplItemFn = syn::parse_quote!(
            fn table(table: Table<Post>) -> Table<Post> {
                table
                    .searchable((Post::id, Post::slug, (Post::user, User::email)))
                    .sortable_by([Post::title])
                    .default_sort(Post::published_at, SortDirection::Desc)
                    .groups((
                        Group::new(Post::stage),
                        Group::relationship(Post::category, Category::name),
                    ))
            }
        );
        let args = Args::parse(quote!(
            model = Post,
            policy = PostPolicy,
            globally_searchable_attributes = [Post::body]
        ))
        .unwrap();
        let names = |columns: Vec<Ident>| columns.iter().map(Ident::to_string).collect::<Vec<_>>();
        let title = [quote::format_ident!("title")];
        assert_eq!(
            names(search_columns(&args, &table, &title)),
            ["title", "id", "slug", "body"]
        );
        assert_eq!(
            names(sort_columns(&args.model, &table, &title)),
            ["title", "published_at", "stage"]
        );
    }

    #[test]
    fn a_sort_leaves_what_its_closure_names_to_the_closure() {
        let table: syn::ImplItemFn = syn::parse_quote!(
            fn table(table: Table<Post>) -> Table<Post> {
                table.default_sort_by([
                    Sort::named("busiest", SortDirection::Desc).order_with(|query: Builder<Post>, direction| {
                        query.order_by(expr(Post::comments.count()).order(direction))
                    }),
                    Sort::new(Post::title, SortDirection::Asc),
                ])
            }
        );
        let columns = sort_columns(&syn::parse_quote!(Post), &table, &[]);
        assert_eq!(columns.iter().map(Ident::to_string).collect::<Vec<_>>(), ["title"]);
    }
}
