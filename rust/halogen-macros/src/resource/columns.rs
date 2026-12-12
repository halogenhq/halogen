//! The model's columns that a resource's methods name, read from their bodies.

use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::visit::{self, Visit};
use syn::{Expr, Ident};

use super::projection::column_name;
use crate::args::{Args, GlobalColumn};
use crate::columns::list_items;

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

/// The attribute that holds the records' titles, `title`, as an `Option<String>` expression.
pub(super) fn record_title_attribute(title: Option<&Ident>) -> TokenStream {
    match title {
        Some(title) => {
            let name = column_name(title);
            quote_spanned!(title.span()=> ::core::option::Option::Some(::std::string::String::from(#name)))
        }
        None => quote!(::core::option::Option::None),
    }
}

/// The model's columns that `table()` names in the first argument of its calls of `method`: as `id`
/// and `slug` in `.searchable((Post::id, Post::slug))`, which adds them to the search,
/// `last_name` in `.sortable_by([Subscriber::last_name])`, or `published_at` in
/// `.default_sort(Post::published_at, SortDirection::Desc)`. A column's own `searchable()` takes no
/// argument, and neither the relation of a `relationship(..)` call, such as
/// `Group::relationship(Post::category, Category::name)`, nor a pair of a relation and a related
/// model's column in a list, such as `(Post::user, User::email)`, is a column.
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

/// The model's columns that a search looks in: `table_columns`, those of the table, and those that
/// `searchable` and `searchable_by` name, and the global search's model columns, which it looks in
/// through `search_condition` too.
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

/// The model's columns that a sort orders by: `table_columns`, and those that only `sortable_by`, a
/// default sort and a group may name, whose NULL order and collation `is_nullable` and `is_text` tell
/// too, as a cursor's boot check does.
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

/// `columns` with each of `more` that they don't hold.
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
    fn the_title_is_the_column_that_the_arguments_name() {
        let title = quote::format_ident!("headline");
        let attribute = record_title_attribute(Some(&title)).to_string();
        assert!(
            attribute.contains("String :: from (:: laravel :: model :: Column :: name (& ResourceModel :: headline))"),
            "{attribute}"
        );
        assert_eq!(title_name(None).to_string(), ":: core :: option :: Option :: None");
    }
}
